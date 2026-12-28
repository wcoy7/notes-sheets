//! End-to-end encrypted Live Share (real-time presence, colored cursors, and LWW edits).
//!
//! - Uses zero extra crate dependencies and zero `unsafe` (`#![forbid(unsafe_code)]`).
//! - Frames are encrypted with `crate::crypto` (ChaCha20 + HMAC-SHA256) using the room key.
//! - Supports direct LAN host/join via `std::net` background threads + `rune::Waker`,
//!   and uses the same frame format as the optional Cloudflare Durable Object relay
//!   in `relay/cloudflare/`.

use crate::crypto;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const MAX_FRAME_BYTES: usize = 64 * 1024;
pub const MAX_PEERS: usize = 32;
pub const MAX_SEEN_FRAMES: usize = 512;
pub const DEFAULT_LAN_PORT: u16 = 47890;

/// Reads at most `MAX_FRAME_BYTES + 1` bytes up to the next newline to prevent unbounded memory DoS.
fn read_bounded_line<R: BufRead>(reader: &mut R) -> std::io::Result<Option<String>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((MAX_FRAME_BYTES + 1) as u64);
    let n = limited.read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_FRAME_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Collab frame exceeded 64 KiB limit",
        ));
    }
    let s = String::from_utf8(buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    Ok(Some(s))
}

#[derive(Default)]
struct ReplayGuard {
    seen: HashSet<String>,
    order: VecDeque<String>,
}

impl ReplayGuard {
    /// Returns `true` if the frame is fresh (not seen recently).
    fn accept(&mut self, frame: &str) -> bool {
        let trimmed = frame.trim();
        // Key on the envelope header + salt + nonce + tag prefix (before ciphertext).
        let sig: String = trimmed.split(':').take(4).collect::<Vec<_>>().join(":");
        if self.seen.contains(&sig) {
            return false;
        }
        if self.order.len() >= MAX_SEEN_FRAMES {
            if let Some(old) = self.order.pop_front() {
                self.seen.remove(&old);
            }
        }
        self.seen.insert(sig.clone());
        self.order.push_back(sig);
        true
    }
}

pub const PEER_COLORS: &[u32] = &[
    0x10B981, // emerald
    0x3B82F6, // blue
    0xF59E0B, // amber
    0xEF4444, // rose/red
    0x8B5CF6, // violet
    0xEC4899, // pink
    0x06B6D4, // cyan
    0xF97316, // orange
];

pub fn color_for_user(user_id: &str) -> u32 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in user_id.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    PEER_COLORS[(hash as usize) % PEER_COLORS.len()]
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeerPresence {
    pub user_id: String,
    pub name: String,
    pub color: u32,
    pub sheet_id: u64,
    #[serde(default)]
    pub cell: Option<(usize, usize)>,
    #[serde(default)]
    pub text_cursor: Option<usize>,
    #[serde(default)]
    pub pointer: Option<(f32, f32)>,
    #[serde(default)]
    pub typing: bool,
    #[serde(default)]
    pub last_seen_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LwwCellEdit {
    pub sheet_id: u64,
    pub col: usize,
    pub row: usize,
    pub raw: String,
    pub ts: u64,
    pub user_id: String,
}

impl LwwCellEdit {
    /// Returns `true` if `incoming` wins over `(existing_ts, existing_user)` under LWW ordering.
    pub fn wins_over(&self, existing_ts: u64, existing_user: &str) -> bool {
        (self.ts, self.user_id.as_str()) > (existing_ts, existing_user)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CollabMsg {
    Presence(PeerPresence),
    CellEdit(LwwCellEdit),
    Leave { user_id: String },
}

pub fn format_invite_link(room_id: &str, key: &str) -> String {
    format!("omabinder://join/{room_id}#{key}")
}

pub fn parse_invite_link(link: &str) -> Option<(String, String)> {
    let rest = link.trim().strip_prefix("omabinder://join/")?;
    let (room, key) = rest.split_once('#')?;
    if room.is_empty() || key.is_empty() {
        return None;
    }
    Some((room.to_string(), key.to_string()))
}

/// Encrypts a `CollabMsg` into a single newline-safe envelope line.
pub fn encode_frame(msg: &CollabMsg, room_key: &str) -> Result<String, String> {
    let json = serde_json::to_string(msg).map_err(|e| format!("Serialize collab msg: {e}"))?;
    let env = crypto::encrypt_text(&json, room_key)?;
    if env.len() > MAX_FRAME_BYTES {
        return Err("Collab frame exceeds 64 KiB limit.".into());
    }
    Ok(env)
}

/// Decrypts and parses a newline-delimited encrypted frame.
pub fn decode_frame(line: &str, room_key: &str) -> Result<CollabMsg, String> {
    if line.len() > MAX_FRAME_BYTES {
        return Err("Incoming collab frame exceeds 64 KiB limit.".into());
    }
    let json = crypto::decrypt_text(line.trim(), room_key)?;
    serde_json::from_str(&json).map_err(|e| format!("Invalid collab JSON: {e}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollabStatus {
    Offline,
    Hosting(String),
    Connected(String),
    Error(String),
}

pub enum CollabEvent {
    Status(CollabStatus),
    Msg(CollabMsg),
}

pub struct CollabHandle {
    pub tx: Sender<CollabMsg>,
    pub rx: Receiver<CollabEvent>,
}

/// Starts a direct LAN TCP room host that broadcasts encrypted frames between peers.
pub fn start_lan_host(
    bind_addr: &str,
    room_key: String,
    waker: rune::Waker,
) -> Result<(CollabHandle, String), String> {
    let listener = TcpListener::bind(bind_addr)
        .map_err(|e| format!("Could not bind LAN host at {bind_addr}: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("Could not inspect host addr: {e}"))?
        .to_string();

    let (out_tx, out_rx) = channel::<CollabMsg>();
    let (ev_tx, ev_rx) = channel::<CollabEvent>();
    let peers: Arc<Mutex<Vec<TcpStream>>> = Arc::new(Mutex::new(Vec::new()));

    let _ = ev_tx.send(CollabEvent::Status(CollabStatus::Hosting(local_addr.clone())));
    waker();

    // Writer thread: encrypts local messages and fans out to all connected peers.
    {
        let peers_w = Arc::clone(&peers);
        let key_w = room_key.clone();
        std::thread::spawn(move || {
            while let Ok(msg) = out_rx.recv() {
                let Ok(frame) = encode_frame(&msg, &key_w) else { continue };
                let line = format!("{frame}\n");
                if let Ok(mut list) = peers_w.lock() {
                    list.retain_mut(|s| s.write_all(line.as_bytes()).is_ok());
                }
            }
        });
    }

    // Accept loop thread.
    {
        let peers_a = Arc::clone(&peers);
        let ev_tx_a = ev_tx.clone();
        let waker_a = waker.clone();
        std::thread::spawn(move || {
            for incoming in listener.incoming().flatten() {
                let _ = incoming.set_read_timeout(Some(Duration::from_secs(60)));
                let allowed = peers_a
                    .lock()
                    .map(|l| l.len() < MAX_PEERS)
                    .unwrap_or(false);
                if !allowed {
                    continue;
                }
                if let Ok(clone_for_write) = incoming.try_clone() {
                    if let Ok(mut list) = peers_a.lock() {
                        list.push(clone_for_write);
                    }
                }
                let ev_tx_r = ev_tx_a.clone();
                let waker_r = waker_a.clone();
                let key_r = room_key.clone();
                let peers_r = Arc::clone(&peers_a);
                std::thread::spawn(move || {
                    let mut reader = BufReader::new(incoming);
                    let mut guard = ReplayGuard::default();
                    while let Ok(Some(line)) = read_bounded_line(&mut reader) {
                        if !guard.accept(&line) {
                            continue;
                        }
                        if let Ok(msg) = decode_frame(&line, &key_r) {
                            let _ = ev_tx_r.send(CollabEvent::Msg(msg));
                            waker_r();
                            let relay = format!("{}\n", line.trim());
                            if let Ok(mut list) = peers_r.lock() {
                                list.retain_mut(|s| s.write_all(relay.as_bytes()).is_ok());
                            }
                        }
                    }
                });
            }
        });
    }

    Ok((CollabHandle { tx: out_tx, rx: ev_rx }, local_addr))
}

/// Connects to a LAN Live Share host as a peer.
pub fn connect_lan_peer(
    host_addr: &str,
    room_key: String,
    waker: rune::Waker,
) -> Result<CollabHandle, String> {
    let stream = TcpStream::connect(host_addr)
        .map_err(|e| format!("Could not connect to {host_addr}: {e}"))?;
    let mut writer = stream
        .try_clone()
        .map_err(|e| format!("Could not clone TCP stream: {e}"))?;

    let (out_tx, out_rx) = channel::<CollabMsg>();
    let (ev_tx, ev_rx) = channel::<CollabEvent>();
    let _ = ev_tx.send(CollabEvent::Status(CollabStatus::Connected(host_addr.to_string())));
    waker();

    let key_w = room_key.clone();
    std::thread::spawn(move || {
        while let Ok(msg) = out_rx.recv() {
            if let Ok(frame) = encode_frame(&msg, &key_w) {
                let line = format!("{frame}\n");
                if writer.write_all(line.as_bytes()).is_err() {
                    break;
                }
            }
        }
    });

    let ev_tx_r = ev_tx.clone();
    std::thread::spawn(move || {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
        let mut reader = BufReader::new(stream);
        let mut guard = ReplayGuard::default();
        while let Ok(Some(line)) = read_bounded_line(&mut reader) {
            if !guard.accept(&line) {
                continue;
            }
            if let Ok(msg) = decode_frame(&line, &room_key) {
                let _ = ev_tx_r.send(CollabEvent::Msg(msg));
                waker();
            }
        }
        let _ = ev_tx_r.send(CollabEvent::Status(CollabStatus::Error("Disconnected from host.".into())));
        waker();
    });

    Ok(CollabHandle { tx: out_tx, rx: ev_rx })
}

/// Runtime Live Share state held on `AppState`.
pub struct CollabSession {
    pub user_id: String,
    pub display_name: String,
    pub color: u32,
    pub status: CollabStatus,
    pub peers: HashMap<String, PeerPresence>,
    pub cell_clocks: HashMap<(u64, usize, usize), (u64, String)>,
    pub handle: Option<CollabHandle>,
    pub lamport: u64,
}

impl Default for CollabSession {
    fn default() -> Self {
        let uid = format!("u{}", now_ms() % 1_000_000);
        let color = color_for_user(&uid);
        Self {
            user_id: uid,
            display_name: "Me".into(),
            color,
            status: CollabStatus::Offline,
            peers: HashMap::new(),
            cell_clocks: HashMap::new(),
            handle: None,
            lamport: 1,
        }
    }
}

impl CollabSession {
    pub fn next_ts(&mut self) -> u64 {
        self.lamport += 1;
        self.lamport
    }

    pub fn prune_stale(&mut self, max_age_ms: u64) {
        let cutoff = now_ms().saturating_sub(max_age_ms);
        self.peers.retain(|_, p| p.last_seen_ms >= cutoff);
    }

    pub fn active_peers_on_sheet(&self, sheet_id: u64) -> Vec<&PeerPresence> {
        self.peers
            .values()
            .filter(|p| p.sheet_id == sheet_id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invite_links_and_colors_work() {
        let link = format_invite_link("room42", "secret-key");
        assert_eq!(parse_invite_link(&link), Some(("room42".into(), "secret-key".into())));
        assert_eq!(parse_invite_link("https://example.com"), None);
        assert_eq!(color_for_user("alice"), color_for_user("alice"));
    }

    #[test]
    fn lww_ordering_breaks_ties_deterministically() {
        let newer = LwwCellEdit { sheet_id: 1, col: 0, row: 0, raw: "B".into(), ts: 5, user_id: "a".into() };
        assert!(newer.wins_over(4, "z"));
        assert!(!newer.wins_over(6, "a"));
        assert!(newer.wins_over(5, "0"));
        assert!(!newer.wins_over(5, "z"));
    }

    #[test]
    fn encrypted_frame_round_trip_and_wrong_key_rejected() {
        let msg = CollabMsg::Presence(PeerPresence {
            user_id: "u1".into(),
            name: "Warren".into(),
            color: 0x10B981,
            sheet_id: 7,
            cell: Some((2, 3)),
            text_cursor: None,
            pointer: Some((120.0, 240.0)),
            typing: true,
            last_seen_ms: 1000,
        });
        let frame = encode_frame(&msg, "room-passphrase").unwrap();
        assert!(!frame.contains("Warren"));
        let decoded = decode_frame(&frame, "room-passphrase").unwrap();
        assert_eq!(decoded, msg);
        assert!(decode_frame(&frame, "wrong-key").is_err());
    }
}
