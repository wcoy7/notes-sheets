//! Optional pure-Rust authenticated encryption for Cloud Sync & backups.
//!
//! Uses only std (zero unsafe, zero external deps):
//! - Key derivation: iterated HMAC-SHA256 (PBKDF2-HMAC-SHA256, 4096 rounds)
//! - Cipher: RFC 8439 ChaCha20 stream cipher
//! - Integrity: Encrypt-then-MAC with HMAC-SHA256 and constant-time comparison
//! - Envelope: `OMABINDER-ENC-V1:<salt_hex>:<nonce_hex>:<tag_hex>:<ct_hex>`

pub const ENVELOPE_PREFIX: &str = "OMABINDER-ENC-V1:";
const KDF_ROUNDS: u32 = 120_000;

pub fn is_encrypted(text: &str) -> bool {
    text.trim_start().starts_with(ENVELOPE_PREFIX)
}

pub fn encrypt_text(plaintext: &str, passphrase: &str) -> Result<String, String> {
    if passphrase.is_empty() {
        return Err("Passphrase cannot be empty.".into());
    }
    let salt = random_bytes::<16>()?;
    let nonce = random_bytes::<12>()?;
    let (enc_key, mac_key) = derive_keys(passphrase.as_bytes(), &salt);

    let mut ciphertext = plaintext.as_bytes().to_vec();
    chacha20_xor(&enc_key, &nonce, 1, &mut ciphertext);

    let mut mac_input = Vec::with_capacity(ENVELOPE_PREFIX.len() + salt.len() + nonce.len() + ciphertext.len());
    mac_input.extend_from_slice(ENVELOPE_PREFIX.as_bytes());
    mac_input.extend_from_slice(&salt);
    mac_input.extend_from_slice(&nonce);
    mac_input.extend_from_slice(&ciphertext);
    let tag = hmac_sha256(&mac_key, &mac_input);

    Ok(format!(
        "{ENVELOPE_PREFIX}{}:{}:{}:{}",
        to_hex(&salt),
        to_hex(&nonce),
        to_hex(&tag),
        to_hex(&ciphertext)
    ))
}

pub fn decrypt_text(envelope: &str, passphrase: &str) -> Result<String, String> {
    let trimmed = envelope.trim();
    let rest = trimmed
        .strip_prefix(ENVELOPE_PREFIX)
        .ok_or_else(|| "Not an encrypted Omabinder envelope.".to_string())?;
    let mut parts = rest.split(':');
    let salt_hex = parts.next().ok_or("Missing salt.")?;
    let nonce_hex = parts.next().ok_or("Missing nonce.")?;
    let tag_hex = parts.next().ok_or("Missing auth tag.")?;
    let ct_hex = parts.next().ok_or("Missing ciphertext.")?;
    if parts.next().is_some() {
        return Err("Malformed encrypted envelope.".into());
    }

    let salt = from_hex(salt_hex)?;
    let nonce_vec = from_hex(nonce_hex)?;
    let tag = from_hex(tag_hex)?;
    let mut ciphertext = from_hex(ct_hex)?;
    if salt.len() != 16 || nonce_vec.len() != 12 || tag.len() != 32 {
        return Err("Invalid envelope parameter length.".into());
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&nonce_vec);

    let (enc_key, mac_key) = derive_keys(passphrase.as_bytes(), &salt);
    let mut mac_input = Vec::with_capacity(ENVELOPE_PREFIX.len() + salt.len() + nonce.len() + ciphertext.len());
    mac_input.extend_from_slice(ENVELOPE_PREFIX.as_bytes());
    mac_input.extend_from_slice(&salt);
    mac_input.extend_from_slice(&nonce);
    mac_input.extend_from_slice(&ciphertext);
    let expected = hmac_sha256(&mac_key, &mac_input);

    if !ct_eq(&tag, &expected) {
        return Err("Wrong passphrase or corrupted encrypted data.".into());
    }

    chacha20_xor(&enc_key, &nonce, 1, &mut ciphertext);
    String::from_utf8(ciphertext).map_err(|_| "Decrypted data is not valid UTF-8.".into())
}

fn derive_keys(passphrase: &[u8], salt: &[u8]) -> ([u8; 32], [u8; 32]) {
    let mut u = hmac_sha256(passphrase, &[salt, &1u32.to_be_bytes()].concat());
    let mut dk1 = u;
    for _ in 1..KDF_ROUNDS {
        u = hmac_sha256(passphrase, &u);
        for i in 0..32 {
            dk1[i] ^= u[i];
        }
    }
    let mac_key = hmac_sha256(&dk1, b"omabinder-mac-v1");
    let enc_key = hmac_sha256(&dk1, b"omabinder-enc-v1");
    (enc_key, mac_key)
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn random_bytes<const N: usize>() -> Result<[u8; N], String> {
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut out = [0u8; N];
        let mut f = std::fs::File::open("/dev/urandom")
            .map_err(|e| format!("Could not open OS entropy source /dev/urandom: {e}"))?;
        f.read_exact(&mut out)
            .map_err(|e| format!("Could not read OS entropy: {e}"))?;
        Ok(out)
    }
    #[cfg(not(unix))]
    {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        let mut out = [0u8; N];
        let mut i = 0;
        while i < N {
            let h = RandomState::new().build_hasher().finish();
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
            let chunk = (h ^ nanos ^ (std::process::id() as u64).rotate_left((i * 5) as u32)).to_le_bytes();
            for b in chunk {
                if i < N {
                    out[i] = b;
                    i += 1;
                }
            }
        }
        Ok(out)
    }
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}

fn from_hex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("Invalid hex length.".into());
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err("Invalid hex character.".into()),
    }
}

// ---------------------------------------------------------------------------
// ChaCha20 (RFC 8439)
// ---------------------------------------------------------------------------

#[inline]
fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = s[d].rotate_left(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = s[b].rotate_left(12);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = s[d].rotate_left(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = s[b].rotate_left(7);
}

fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let mut state = [0u32; 16];
    state[0] = 0x6170_7865;
    state[1] = 0x3320_646e;
    state[2] = 0x7962_2d32;
    state[3] = 0x6b20_6574;
    for i in 0..8 {
        state[4 + i] = u32::from_le_bytes([
            key[4 * i],
            key[4 * i + 1],
            key[4 * i + 2],
            key[4 * i + 3],
        ]);
    }
    state[12] = counter;
    for i in 0..3 {
        state[13 + i] = u32::from_le_bytes([
            nonce[4 * i],
            nonce[4 * i + 1],
            nonce[4 * i + 2],
            nonce[4 * i + 3],
        ]);
    }
    let mut work = state;
    for _ in 0..10 {
        quarter_round(&mut work, 0, 4, 8, 12);
        quarter_round(&mut work, 1, 5, 9, 13);
        quarter_round(&mut work, 2, 6, 10, 14);
        quarter_round(&mut work, 3, 7, 11, 15);
        quarter_round(&mut work, 0, 5, 10, 15);
        quarter_round(&mut work, 1, 6, 11, 12);
        quarter_round(&mut work, 2, 7, 8, 13);
        quarter_round(&mut work, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        let b = work[i].wrapping_add(state[i]).to_le_bytes();
        out[4 * i..4 * i + 4].copy_from_slice(&b);
    }
    out
}

fn chacha20_xor(key: &[u8; 32], nonce: &[u8; 12], start_counter: u32, data: &mut [u8]) {
    for (idx, chunk) in data.chunks_mut(64).enumerate() {
        let block = chacha20_block(key, start_counter.wrapping_add(idx as u32), nonce);
        for (b, k) in chunk.iter_mut().zip(block.iter()) {
            *b ^= *k;
        }
    }
}

// ---------------------------------------------------------------------------
// SHA-256 & HMAC-SHA256 (FIPS 180-4 / RFC 2104)
// ---------------------------------------------------------------------------

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA256_K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k_pad = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha256(key);
        k_pad[..32].copy_from_slice(&hashed);
    } else {
        k_pad[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    for b in k_pad {
        inner.push(b ^ 0x36);
    }
    inner.extend_from_slice(msg);
    let inner_hash = sha256(&inner);

    let mut outer = [0u8; 96];
    for (i, b) in k_pad.iter().enumerate() {
        outer[i] = b ^ 0x5c;
    }
    outer[64..].copy_from_slice(&inner_hash);
    sha256(&outer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_and_decrypts_round_trip() {
        let pt = "Top secret binder backup with unicode 🚀";
        let env = encrypt_text(pt, "correct-horse-battery").unwrap();
        assert!(is_encrypted(&env));
        assert!(!env.contains("Top secret"));
        let back = decrypt_text(&env, "correct-horse-battery").unwrap();
        assert_eq!(back, pt);
        assert!(decrypt_text(&env, "wrong-password").is_err());
    }
}
