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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KanbanCard {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub status: KanbanStatus,
    #[serde(default)]
    pub due: String,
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
                KanbanCard { id: 1, title: "Plan milestone".into(), status: KanbanStatus::Todo, due: "2026-12-30".into() },
                KanbanCard { id: 2, title: "Build core workflow".into(), status: KanbanStatus::InProgress, due: "".into() },
                KanbanCard { id: 3, title: "Ship release".into(), status: KanbanStatus::Done, due: "".into() },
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
            due: String::new(),
        });
        id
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
        self.cards.iter().any(|c| c.title.to_lowercase().contains(q) || c.due.contains(q))
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        for status in KanbanStatus::ALL {
            out.push_str(&format!("## {}\n", status.label()));
            for c in self.cards.iter().filter(|c| c.status == *status) {
                let mark = if *status == KanbanStatus::Done { "x" } else { " " };
                out.push_str(&format!("- [{mark}] {}\n", c.title));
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
        board.move_card(id, true);
        assert_eq!(board.cards.iter().find(|c| c.id == id).unwrap().status, KanbanStatus::InProgress);
        board.delete_card(id);
        assert!(board.cards.iter().all(|c| c.id != id));
        assert!(board.to_markdown().contains("## To Do"));
    }
}
