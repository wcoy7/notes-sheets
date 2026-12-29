//! Kanban / Task Board document model stored on `Sheet::kanban`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum KanbanStatus {
    #[default]
    Todo,
    InProgress,
    Done,
}

impl KanbanStatus {
    pub const ALL: &'static [KanbanStatus] = &[
        KanbanStatus::Todo,
        KanbanStatus::InProgress,
        KanbanStatus::Done,
    ];

    pub fn label(self) -> &'static str {
        match self {
            KanbanStatus::Todo => "To Do",
            KanbanStatus::InProgress => "In Progress",
            KanbanStatus::Done => "Done",
        }
    }

    pub fn next(self) -> Self {
        match self {
            KanbanStatus::Todo => KanbanStatus::InProgress,
            KanbanStatus::InProgress => KanbanStatus::Done,
            KanbanStatus::Done => KanbanStatus::Done,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            KanbanStatus::Todo => KanbanStatus::Todo,
            KanbanStatus::InProgress => KanbanStatus::Todo,
            KanbanStatus::Done => KanbanStatus::InProgress,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum KanbanColor {
    #[default]
    None,
    Mint,
    Sky,
    Sun,
    Rose,
    Violet,
}

impl KanbanColor {
    pub fn label(self) -> &'static str {
        match self {
            KanbanColor::None => "Default",
            KanbanColor::Mint => "Mint",
            KanbanColor::Sky => "Sky",
            KanbanColor::Sun => "Sun",
            KanbanColor::Rose => "Rose",
            KanbanColor::Violet => "Violet",
        }
    }

    pub fn accent_rgb(self) -> Option<u32> {
        match self {
            KanbanColor::None => Option::None,
            KanbanColor::Mint => Some(0x10B981),
            KanbanColor::Sky => Some(0x3B82F6),
            KanbanColor::Sun => Some(0xF59E0B),
            KanbanColor::Rose => Some(0xEF4444),
            KanbanColor::Violet => Some(0x8B5CF6),
        }
    }

    pub fn next(self) -> Self {
        match self {
            KanbanColor::None => KanbanColor::Mint,
            KanbanColor::Mint => KanbanColor::Sky,
            KanbanColor::Sky => KanbanColor::Sun,
            KanbanColor::Sun => KanbanColor::Rose,
            KanbanColor::Rose => KanbanColor::Violet,
            KanbanColor::Violet => KanbanColor::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum KanbanFlag {
    #[default]
    None,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl KanbanFlag {
    pub fn label(self) -> &'static str {
        match self {
            KanbanFlag::None => "None",
            KanbanFlag::Red => "Urgent",
            KanbanFlag::Orange => "High",
            KanbanFlag::Yellow => "Follow Up",
            KanbanFlag::Green => "Ready",
            KanbanFlag::Blue => "Info",
            KanbanFlag::Purple => "Review",
        }
    }

    pub fn rgb(self) -> Option<u32> {
        match self {
            KanbanFlag::None => Option::None,
            KanbanFlag::Red => Some(0xDC2626),
            KanbanFlag::Orange => Some(0xEA580C),
            KanbanFlag::Yellow => Some(0xCA8A04),
            KanbanFlag::Green => Some(0x16A34A),
            KanbanFlag::Blue => Some(0x2563EB),
            KanbanFlag::Purple => Some(0x7C3AED),
        }
    }

    pub fn next(self) -> Self {
        match self {
            KanbanFlag::None => KanbanFlag::Red,
            KanbanFlag::Red => KanbanFlag::Orange,
            KanbanFlag::Orange => KanbanFlag::Yellow,
            KanbanFlag::Yellow => KanbanFlag::Green,
            KanbanFlag::Green => KanbanFlag::Blue,
            KanbanFlag::Blue => KanbanFlag::Purple,
            KanbanFlag::Purple => KanbanFlag::None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KanbanCard {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub status: KanbanStatus,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub due: String,
    #[serde(default)]
    pub follow_up: String,
    #[serde(default)]
    pub flag: KanbanFlag,
    #[serde(default)]
    pub color: KanbanColor,
    #[serde(default)]
    pub assignee: String,
    #[serde(default)]
    pub linked_doc_id: Option<u64>,
    #[serde(default)]
    pub linked_doc_title: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KanbanBoard {
    pub cards: Vec<KanbanCard>,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

fn default_next_id() -> u64 {
    1
}

impl Default for KanbanBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl KanbanBoard {
    pub fn new() -> Self {
        Self {
            cards: vec![
                KanbanCard {
                    id: 1,
                    title: "Plan milestone".into(),
                    status: KanbanStatus::Todo,
                    summary: "Outline key deliverables and timeline.".into(),
                    due: "2026-12-30".into(),
                    follow_up: "2026-12-29".into(),
                    flag: KanbanFlag::Yellow,
                    color: KanbanColor::Sky,
                    assignee: String::new(),
                    linked_doc_id: None,
                    linked_doc_title: String::new(),
                },
                KanbanCard {
                    id: 2,
                    title: "Build core workflow".into(),
                    status: KanbanStatus::InProgress,
                    summary: "".into(),
                    due: "".into(),
                    follow_up: "".into(),
                    flag: KanbanFlag::Blue,
                    color: KanbanColor::Mint,
                    assignee: String::new(),
                    linked_doc_id: None,
                    linked_doc_title: String::new(),
                },
                KanbanCard {
                    id: 3,
                    title: "Ship release".into(),
                    status: KanbanStatus::Done,
                    summary: "".into(),
                    due: "".into(),
                    follow_up: "".into(),
                    flag: KanbanFlag::Green,
                    color: KanbanColor::None,
                    assignee: String::new(),
                    linked_doc_id: None,
                    linked_doc_title: String::new(),
                },
            ],
            next_id: 4,
        }
    }

    pub fn add_card(&mut self, title: impl Into<String>, status: KanbanStatus) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        self.cards.push(KanbanCard {
            id,
            title: title.into(),
            status,
            summary: String::new(),
            due: String::new(),
            follow_up: String::new(),
            flag: KanbanFlag::None,
            color: KanbanColor::None,
            assignee: String::new(),
            linked_doc_id: None,
            linked_doc_title: String::new(),
        });
        id
    }

    pub fn update_card(&mut self, id: u64, title: impl Into<String>, due: impl Into<String>) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            let t = title.into();
            if !t.trim().is_empty() {
                c.title = t;
            }
            c.due = due.into();
        }
    }

    pub fn update_card_details(
        &mut self,
        id: u64,
        title: impl Into<String>,
        summary: impl Into<String>,
        due: impl Into<String>,
        follow_up: impl Into<String>,
    ) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            let t = title.into();
            if !t.trim().is_empty() {
                c.title = t;
            }
            c.summary = summary.into();
            c.due = due.into();
            c.follow_up = follow_up.into();
        }
    }

    pub fn cycle_color(&mut self, id: u64) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            c.color = c.color.next();
        }
    }

    pub fn cycle_flag(&mut self, id: u64) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            c.flag = c.flag.next();
        }
    }

    pub fn cycle_linked_doc(&mut self, id: u64, docs: &[(u64, String)]) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            let mut ring: Vec<(Option<u64>, String)> = vec![(None, String::new())];
            for (did, title) in docs {
                ring.push((Some(*did), title.clone()));
            }
            let pos = ring
                .iter()
                .position(|(did, _)| *did == c.linked_doc_id)
                .unwrap_or(0);
            let next = &ring[(pos + 1) % ring.len()];
            c.linked_doc_id = next.0;
            c.linked_doc_title = next.1.clone();
        }
    }

    pub fn cycle_assignee(&mut self, id: u64, candidates: &[String]) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            let mut ring = vec![String::new()];
            for name in candidates {
                let trimmed = name.trim();
                if !trimmed.is_empty() && !ring.iter().any(|r| r == trimmed) {
                    ring.push(trimmed.to_string());
                }
            }
            let pos = ring.iter().position(|r| r == &c.assignee).unwrap_or(0);
            c.assignee = ring[(pos + 1) % ring.len()].clone();
        }
    }

    pub fn move_card(&mut self, id: u64, forward: bool) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.id == id) {
            c.status = if forward { c.status.next() } else { c.status.prev() };
        }
    }

    pub fn delete_card(&mut self, id: u64) {
        self.cards.retain(|c| c.id != id);
    }

    pub fn preview_text(&self) -> String {
        let done = self.cards.iter().filter(|c| c.status == KanbanStatus::Done).count();
        format!("{} tasks · {} done", self.cards.len(), done)
    }

    pub fn matches_search(&self, q: &str) -> bool {
        self.cards.iter().any(|c| {
            c.title.to_lowercase().contains(q)
                || c.summary.to_lowercase().contains(q)
                || c.due.contains(q)
                || c.follow_up.contains(q)
                || c.assignee.to_lowercase().contains(q)
                || c.linked_doc_title.to_lowercase().contains(q)
        })
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        for status in KanbanStatus::ALL {
            out.push_str(&format!("## {}\n", status.label()));
            for c in self.cards.iter().filter(|c| c.status == *status) {
                let mark = if *status == KanbanStatus::Done { "x" } else { " " };
                let mut meta = Vec::new();
                if c.flag != KanbanFlag::None {
                    meta.push(format!("flag: {}", c.flag.label()));
                }
                if !c.assignee.trim().is_empty() {
                    meta.push(format!("@{}", c.assignee.trim()));
                }
                if !c.due.trim().is_empty() {
                    meta.push(format!("due {}", c.due.trim()));
                }
                if !c.follow_up.trim().is_empty() {
                    meta.push(format!("follow-up {}", c.follow_up.trim()));
                }
                if !c.linked_doc_title.trim().is_empty() {
                    meta.push(format!("[[{}]]", c.linked_doc_title.trim()));
                }
                if meta.is_empty() {
                    out.push_str(&format!("- [{mark}] {}\n", c.title));
                } else {
                    out.push_str(&format!("- [{mark}] {} ({})\n", c.title, meta.join(", ")));
                }
                if !c.summary.trim().is_empty() {
                    out.push_str(&format!("  > {}\n", c.summary.trim().replace('\n', " ")));
                }
            }
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_moves_and_deletes_kanban_cards() {
        let mut board = KanbanBoard::new();
        let id = board.add_card("Write docs", KanbanStatus::Todo);
        board.update_card_details(id, "Write user docs", "Include **screenshots**", "2027-01-05", "2027-01-02");
        board.cycle_color(id);
        board.cycle_flag(id);
        board.cycle_assignee(id, &["Alice".into(), "Bob".into()]);
        board.cycle_linked_doc(id, &[(42, "Release Notes".into())]);
        let card = board.cards.iter().find(|c| c.id == id).unwrap();
        assert_eq!(card.title, "Write user docs");
        assert_eq!(card.summary, "Include **screenshots**");
        assert_eq!(card.due, "2027-01-05");
        assert_eq!(card.follow_up, "2027-01-02");
        assert_eq!(card.color, KanbanColor::Mint);
        assert_eq!(card.flag, KanbanFlag::Red);
        assert_eq!(card.assignee, "Alice");
        assert_eq!(card.linked_doc_id, Some(42));
        board.move_card(id, true);
        assert_eq!(board.cards.iter().find(|c| c.id == id).unwrap().status, KanbanStatus::InProgress);
        let md = board.to_markdown();
        assert!(md.contains("@Alice"));
        assert!(md.contains("[[Release Notes]]"));
        assert!(md.contains("flag: Urgent"));
        board.delete_card(id);
        assert!(board.cards.iter().all(|c| c.id != id));
        assert!(board.to_markdown().contains("## To Do"));
    }
}
