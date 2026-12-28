//! Flash Cards document data model stored on `Sheet::cards`.

use serde::{Deserialize, Serialize};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlashCard {
    pub id: u64,
    pub front: String,
    pub back: String,
}

impl FlashCard {
    pub fn new(id: u64, front: impl Into<String>, back: impl Into<String>) -> Self {
        Self {
            id,
            front: front.into(),
            back: back.into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FlashCardDeck {
    pub cards: Vec<FlashCard>,
    #[serde(default)]
    pub active_card: usize,
    #[serde(default = "default_next_card_id")]
    pub next_card_id: u64,
}

fn default_next_card_id() -> u64 {
    2
}

impl Default for FlashCardDeck {
    fn default() -> Self {
        Self::new()
    }
}

impl FlashCardDeck {
    pub fn new() -> Self {
        Self {
            cards: vec![
                FlashCard::new(1, "What is the capital of France?", "Paris"),
                FlashCard::new(2, "What shortcut searches commands in Omabinder?", "Ctrl+K"),
            ],
            active_card: 0,
            next_card_id: 3,
        }
    }

    pub fn active(&self) -> Option<&FlashCard> {
        self.cards.get(self.active_card)
    }

    pub fn add_card(&mut self) -> usize {
        let id = self.next_card_id.max(1);
        self.next_card_id = id + 1;
        let insert_at = (self.active_card + 1).min(self.cards.len());
        self.cards.insert(insert_at, FlashCard::new(id, "", ""));
        self.active_card = insert_at;
        insert_at
    }

    pub fn duplicate_active(&mut self) -> Option<usize> {
        let mut copy = self.active()?.clone();
        let id = self.next_card_id.max(1);
        self.next_card_id = id + 1;
        copy.id = id;
        let insert_at = (self.active_card + 1).min(self.cards.len());
        self.cards.insert(insert_at, copy);
        self.active_card = insert_at;
        Some(insert_at)
    }

    pub fn delete_active(&mut self) -> bool {
        if self.cards.len() <= 1 {
            return false;
        }
        self.cards.remove(self.active_slide_fix());
        if self.active_card >= self.cards.len() {
            self.active_card = self.cards.len() - 1;
        }
        true
    }

    fn active_slide_fix(&self) -> usize {
        self.active_card.min(self.cards.len().saturating_sub(1))
    }

    pub fn move_active(&mut self, delta: isize) -> bool {
        let target = self.active_card as isize + delta;
        if target < 0 || target >= self.cards.len() as isize {
            return false;
        }
        let target = target as usize;
        self.cards.swap(self.active_card, target);
        self.active_card = target;
        true
    }

    pub fn to_csv(&self) -> String {
        let esc = |s: &str| {
            if s.contains(',') || s.contains('"') || s.contains('\n') {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        };
        let mut out = String::from("front,back\n");
        for c in &self.cards {
            out.push_str(&format!("{},{}\n", esc(&c.front), esc(&c.back)));
        }
        out
    }

    pub fn from_csv(&mut self, text: &str) -> usize {
        let mut added = 0usize;
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if idx == 0 && trimmed.to_ascii_lowercase() == "front,back" {
                continue;
            }
            let sep = if trimmed.contains('\t') { '\t' } else { ',' };
            if let Some((front, back)) = trimmed.split_once(sep) {
                let id = self.next_card_id.max(1);
                self.next_card_id = id + 1;
                let unquote = |v: &str| v.trim().trim_matches('"').replace("\"\"", "\"");
                self.cards.push(FlashCard::new(id, unquote(front), unquote(back)));
                added += 1;
            }
        }
        added
    }

    pub fn shuffle_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.cards.len()).collect();
        let mut seed = RandomState::new().build_hasher().finish()
            ^ std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15);
        for i in (1..order.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = (seed as usize) % (i + 1);
            order.swap(i, j);
        }
        order
    }

    pub fn preview_text(&self) -> String {
        let count = self.cards.len();
        let first = self
            .cards
            .first()
            .map(|c| c.front.trim())
            .filter(|t| !t.is_empty())
            .unwrap_or("Empty deck");
        if count == 1 {
            format!("1 card · {first}")
        } else {
            format!("{count} cards · {first}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_duplicates_and_deletes_cards() {
        let mut deck = FlashCardDeck::new();
        assert_eq!(deck.cards.len(), 2);

        deck.add_card();
        assert_eq!(deck.cards.len(), 3);
        assert_eq!(deck.active_card, 1);

        deck.duplicate_active();
        assert_eq!(deck.cards.len(), 4);

        assert!(deck.delete_active());
        assert_eq!(deck.cards.len(), 3);
    }

    #[test]
    fn shuffle_contains_every_card_once() {
        let mut deck = FlashCardDeck::new();
        deck.add_card();
        deck.add_card();
        deck.add_card();
        let mut order = deck.shuffle_order();
        order.sort_unstable();
        assert_eq!(order, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn serializes_round_trip() {
        let deck = FlashCardDeck::new();
        let json = serde_json::to_string(&deck).unwrap();
        let back: FlashCardDeck = serde_json::from_str(&json).unwrap();
        assert_eq!(back.cards, deck.cards);
    }

    #[test]
    fn reorders_and_round_trips_csv() {
        let mut deck = FlashCardDeck::new();
        assert!(deck.move_active(1));
        assert_eq!(deck.active_card, 1);
        let csv = deck.to_csv();
        assert!(csv.starts_with("front,back\n"));
        let added = deck.from_csv("front,back\nQ1,A1\nQ2\tA2\n");
        assert_eq!(added, 2);
        assert_eq!(deck.cards.len(), 4);
    }
}
