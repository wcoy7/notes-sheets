//! Editing and study session state for Flash Cards documents.

use crate::state::AppState;
use rune::TextEdit;
use std::time::{Duration, Instant};

const AUTOSAVE_DELAY: Duration = Duration::from_millis(600);

pub struct CardsSession {
    pub loaded_sheet_id: Option<u64>,
    pub loaded_card_idx: usize,
    pub front_edit: TextEdit,
    pub back_edit: TextEdit,
    pub studying: bool,
    pub showing_back: bool,
    pub study_order: Vec<usize>,
    pub study_pos: usize,
    pub got_it: u32,
    pub again: u32,
    pub dirty_since: Option<Instant>,
}

impl Default for CardsSession {
    fn default() -> Self {
        Self {
            loaded_sheet_id: None,
            loaded_card_idx: 0,
            front_edit: TextEdit::new(""),
            back_edit: TextEdit::new(""),
            studying: false,
            showing_back: false,
            study_order: Vec::new(),
            study_pos: 0,
            got_it: 0,
            again: 0,
            dirty_since: None,
        }
    }
}

impl AppState {
    pub fn active_is_cards(&self) -> bool {
        self.workbook.active().is_cards()
    }

    pub fn cards_reload(&mut self) {
        let sheet_id = self.workbook.active().id;
        let Some(deck) = self.workbook.active().cards.as_ref() else {
            self.cards.loaded_sheet_id = None;
            self.cards.studying = false;
            self.cards.showing_back = false;
            return;
        };
        let idx = deck.active_card.min(deck.cards.len().saturating_sub(1));
        if let Some(card) = deck.cards.get(idx) {
            self.cards.front_edit = TextEdit::new(&card.front);
            self.cards.back_edit = TextEdit::new(&card.back);
        }
        self.cards.loaded_sheet_id = Some(sheet_id);
        self.cards.loaded_card_idx = idx;
        self.cards.dirty_since = None;
        if self.cards.study_order.len() != deck.cards.len() {
            self.cards.study_order = (0..deck.cards.len()).collect();
            self.cards.study_pos = idx;
        }
    }

    pub fn cards_commit(&mut self) {
        let (Some(loaded_id), idx) = (self.cards.loaded_sheet_id, self.cards.loaded_card_idx) else {
            return;
        };
        let front = self.cards.front_edit.text.clone();
        let back = self.cards.back_edit.text.clone();
        if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == loaded_id) {
            if let Some(deck) = sheet.cards.as_mut() {
                if let Some(card) = deck.cards.get_mut(idx) {
                    if card.front != front || card.back != back {
                        card.front = front;
                        card.back = back;
                        sheet.time_label = "Just now".into();
                    }
                }
            }
        }
        self.cards.dirty_since = None;
    }

    pub fn cards_mark_dirty(&mut self) {
        self.cards.dirty_since.get_or_insert_with(Instant::now);
    }

    pub fn cards_poll(&mut self) -> bool {
        if let Some(since) = self.cards.dirty_since {
            if since.elapsed() >= AUTOSAVE_DELAY {
                self.cards_commit();
                self.persist();
                return true;
            }
        }
        false
    }

    pub fn cards_select(&mut self, idx: usize) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active_mut().cards.as_mut() {
            if idx < deck.cards.len() {
                deck.active_card = idx;
            }
        }
        self.cards.showing_back = false;
        self.cards_reload();
    }

    pub fn cards_add(&mut self) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active_mut().cards.as_mut() {
            deck.add_card();
            self.cards.study_order = (0..deck.cards.len()).collect();
            self.cards.study_pos = deck.active_card;
        }
        self.cards.studying = false;
        self.cards.showing_back = false;
        self.cards_reload();
        self.persist();
    }

    pub fn cards_duplicate(&mut self) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active_mut().cards.as_mut() {
            deck.duplicate_active();
            self.cards.study_order = (0..deck.cards.len()).collect();
            self.cards.study_pos = deck.active_card;
        }
        self.cards.studying = false;
        self.cards.showing_back = false;
        self.cards_reload();
        self.persist();
    }

    pub fn cards_delete(&mut self) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active_mut().cards.as_mut() {
            deck.delete_active();
            self.cards.study_order = (0..deck.cards.len()).collect();
            self.cards.study_pos = deck.active_card;
        }
        self.cards.showing_back = false;
        self.cards_reload();
        self.persist();
    }

    pub fn cards_shuffle(&mut self) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active().cards.as_ref() {
            self.cards.study_order = deck.shuffle_order();
            self.cards.study_pos = 0;
            self.cards.studying = true;
            self.cards.showing_back = false;
        }
        self.status_toast = Some("Cards shuffled — click or press Space to flip".into());
    }

    pub fn cards_start_study(&mut self) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active().cards.as_ref() {
            if self.cards.study_order.len() != deck.cards.len() {
                self.cards.study_order = (0..deck.cards.len()).collect();
            }
            self.cards.study_pos = 0;
            self.cards.got_it = 0;
            self.cards.again = 0;
            self.cards.studying = true;
            self.cards.showing_back = false;
        }
    }

    pub fn cards_move(&mut self, delta: isize) {
        self.cards_commit();
        if let Some(deck) = self.workbook.active_mut().cards.as_mut() {
            deck.move_active(delta);
        }
        self.cards_reload();
        self.persist();
    }

    pub fn cards_mark_result(&mut self, got_it: bool) {
        if got_it {
            self.cards.got_it += 1;
        } else {
            self.cards.again += 1;
        }
        self.cards_next();
    }

    pub fn cards_export_csv(&mut self) {
        self.cards_commit();
        let Some(deck) = self.workbook.active().cards.as_ref() else { return };
        let csv = deck.to_csv();
        let title = self.workbook.active().title.replace(' ', "-").to_lowercase();
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Flash Cards CSV to folder") else {
            return;
        };
        let path = dir.join(format!("{title}.csv"));
        match std::fs::write(&path, csv) {
            Ok(()) => self.status_toast = Some(format!("Exported cards to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }

    pub fn cards_import_csv(&mut self) {
        let Ok(Some(path)) = crate::platform::pick_file("Import Flash Cards CSV / TSV", &[("CSV / TSV", &["csv", "tsv", "txt"])]) else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.status_toast = Some("Could not read CSV file".into());
            return;
        };
        if let Some(deck) = self.workbook.active_mut().cards.as_mut() {
            let added = deck.from_csv(&text);
            self.cards.study_order = (0..deck.cards.len()).collect();
            self.cards_reload();
            self.persist();
            self.status_toast = Some(format!("Imported {added} cards"));
        }
    }

    pub fn cards_stop_study(&mut self) {
        self.cards.studying = false;
        self.cards.showing_back = false;
        self.cards_reload();
    }

    pub fn cards_flip(&mut self) {
        self.cards.showing_back = !self.cards.showing_back;
    }

    pub fn cards_next(&mut self) {
        let len = self.cards.study_order.len();
        if len > 0 && self.cards.study_pos + 1 < len {
            self.cards.study_pos += 1;
            self.cards.showing_back = false;
        }
    }

    pub fn cards_prev(&mut self) {
        if self.cards.study_pos > 0 {
            self.cards.study_pos -= 1;
            self.cards.showing_back = false;
        }
    }
}
