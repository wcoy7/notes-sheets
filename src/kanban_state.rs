//! `AppState` methods for Kanban / Task Boards and universal PDF export.

use crate::kanban::KanbanStatus;
use crate::state::AppState;
use rune::TextEdit;

impl AppState {
    pub fn active_is_kanban(&self) -> bool {
        self.workbook.active().is_kanban()
    }

    pub fn kanban_add_card(&mut self, status: KanbanStatus) {
        let title = self.kanban_new_card.text.trim().to_string();
        let final_title = if title.is_empty() {
            "New task".to_string()
        } else {
            title
        };
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.add_card(final_title, status);
        }
        self.kanban_new_card = TextEdit::new("");
        self.persist();
    }

    pub fn kanban_move_card(&mut self, id: u64, forward: bool) {
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.move_card(id, forward);
        }
        self.persist();
    }

    pub fn kanban_delete_card(&mut self, id: u64) {
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.delete_card(id);
        }
        if self.kanban_selected_id == Some(id) {
            self.kanban_selected_id = None;
            self.kanban_edit_title = TextEdit::new("");
            self.kanban_edit_summary = TextEdit::new("");
            self.kanban_edit_due = TextEdit::new("");
            self.kanban_edit_follow_up = TextEdit::new("");
        }
        self.persist();
    }

    pub fn kanban_select_card(&mut self, id: u64) {
        let info = self
            .workbook
            .active()
            .kanban
            .as_ref()
            .and_then(|b| b.cards.iter().find(|c| c.id == id))
            .map(|c| (c.title.clone(), c.summary.clone(), c.due.clone(), c.follow_up.clone()));
        if let Some((title, summary, due, follow_up)) = info {
            self.kanban_selected_id = Some(id);
            self.kanban_edit_title = TextEdit::new(&title);
            self.kanban_edit_summary = TextEdit::new(&summary);
            self.kanban_edit_due = TextEdit::new(&due);
            self.kanban_edit_follow_up = TextEdit::new(&follow_up);
        }
    }

    pub fn kanban_save_selected(&mut self) {
        let Some(id) = self.kanban_selected_id else { return };
        let title = self.kanban_edit_title.text.trim().to_string();
        let summary = self.kanban_edit_summary.text.clone();
        let due = self.kanban_edit_due.text.trim().to_string();
        let follow_up = self.kanban_edit_follow_up.text.trim().to_string();
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.update_card_details(id, title, summary, due, follow_up);
        }
        self.status_toast = Some("Saved task card.".into());
        self.persist();
    }

    pub fn kanban_cycle_color(&mut self, id: u64) {
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.cycle_color(id);
        }
        self.persist();
    }

    pub fn kanban_cycle_flag(&mut self, id: u64) {
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.cycle_flag(id);
            if let Some(c) = board.cards.iter().find(|c| c.id == id) {
                self.status_toast = Some(format!("Flag: {}", c.flag.label()));
            }
        }
        self.persist();
    }

    /// Cycles a card's linked document across all other binder items (Notes, Sheets, Decks, etc.).
    pub fn kanban_cycle_linked_doc(&mut self, id: u64) {
        let current_id = self.workbook.active().id;
        let docs: Vec<(u64, String)> = self
            .workbook
            .sheets
            .iter()
            .filter(|s| s.id != current_id)
            .map(|s| (s.id, s.title.clone()))
            .collect();
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.cycle_linked_doc(id, &docs);
            if let Some(c) = board.cards.iter().find(|c| c.id == id) {
                let msg = if c.linked_doc_title.is_empty() {
                    "Unlinked document.".to_string()
                } else {
                    format!("Linked to: {}", c.linked_doc_title)
                };
                self.status_toast = Some(msg);
            }
        }
        self.persist();
    }

    /// Opens the binder document linked from a Kanban card.
    pub fn kanban_open_linked_doc(&mut self, doc_id: u64) {
        if self.workbook.sheets.iter().any(|s| s.id == doc_id) {
            self.workbook.active_id = doc_id;
            self.sync_editors_from_active();
        } else {
            self.status_toast = Some("Linked document no longer exists.".into());
        }
    }

    /// Cycles a card's assignee through `Unassigned → Me → active Live Share peers`.
    pub fn kanban_cycle_assignee(&mut self, id: u64) {
        let mut people = Vec::new();
        let my_name = self.collab.display_name.trim().to_string();
        if !my_name.is_empty() {
            people.push(my_name);
        }
        let mut peer_names: Vec<String> = self
            .collab
            .peers
            .values()
            .map(|p| p.name.trim().to_string())
            .filter(|n| !n.is_empty())
            .collect();
        peer_names.sort();
        people.extend(peer_names);
        if let Some(board) = self.workbook.active_mut().kanban.as_mut() {
            board.cycle_assignee(id, &people);
            if let Some(c) = board.cards.iter().find(|c| c.id == id) {
                let label = if c.assignee.is_empty() {
                    "Unassigned".to_string()
                } else {
                    c.assignee.clone()
                };
                self.status_toast = Some(format!("Assigned to: {label}"));
            }
        }
        self.persist();
    }

    pub fn kanban_export_md(&mut self) {
        let Some(board) = self.workbook.active().kanban.as_ref() else { return };
        let md = format!("# {}\n\n{}", self.workbook.active().title, board.to_markdown());
        let fname = format!("{}.md", crate::platform::sanitize_filename(&self.workbook.active().title));
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Kanban Markdown to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, md) {
            Ok(()) => self.status_toast = Some(format!("Exported board to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }

    /// Exports the active binder item (Note, Slide Deck, Flash Cards, Kanban, UDM, or Sheet) to PDF 1.4.
    pub fn export_active_pdf(&mut self) {
        self.note_commit();
        self.deck_commit();
        self.cards_commit();
        let sheet = self.workbook.active();
        let title = sheet.title.clone();
        let mut lines: Vec<String> = Vec::new();
        if let Some(note) = &sheet.note {
            lines.extend(note.plain_text().lines().map(str::to_string));
        } else if let Some(deck) = &sheet.deck {
            for (i, sl) in deck.slides.iter().enumerate() {
                lines.push(format!("Slide {}: {}", i + 1, sl.title));
                lines.extend(sl.body.lines().map(|l| format!("  {l}")));
                lines.push(String::new());
            }
        } else if let Some(cards) = &sheet.cards {
            for (i, c) in cards.cards.iter().enumerate() {
                lines.push(format!("{}. Q: {}", i + 1, c.front));
                lines.push(format!("   A: {}", c.back));
            }
        } else if let Some(kb) = &sheet.kanban {
            lines.extend(kb.to_markdown().lines().map(str::to_string));
        } else if let Some(cal) = &sheet.calendar {
            lines.extend(cal.to_markdown().lines().map(str::to_string));
        } else if let Some(cv) = &sheet.canvas {
            for n in &cv.nodes {
                lines.push(format!("- [{}] {}", n.color.label(), n.text));
            }
        } else if let Some(udm) = &sheet.udm {
            for t in &udm.tables {
                lines.push(format!("TABLE {}", t.name));
                for c in &t.columns {
                    let pk = if c.is_pk { " [PK]" } else if c.is_fk { " [FK]" } else { "" };
                    lines.push(format!("  - {}: {}{pk}", c.name, c.data_type));
                }
            }
        } else {
            for r in 0..sheet.row_count.min(40) {
                let mut row_vals = Vec::new();
                for c in 0..sheet.col_count.min(8) {
                    let v = sheet.display_text(crate::CellPos::new(c, r));
                    if !v.is_empty() {
                        row_vals.push(v);
                    }
                }
                if !row_vals.is_empty() {
                    lines.push(row_vals.join(" | "));
                }
            }
        }
        let pdf_bytes = crate::pdf::render_text_pdf(&title, &lines);
        let fname = format!("{}.pdf", crate::platform::sanitize_filename(&title));
        let Ok(Some(dir)) = crate::platform::pick_folder("Export PDF to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, pdf_bytes) {
            Ok(()) => self.status_toast = Some(format!("Exported PDF to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("PDF export failed: {e}")),
        }
    }

    pub fn add_active_subsheet(&mut self) {
        let count = self.workbook.active().subsheets.len() + 2;
        self.workbook.active_mut().add_subsheet(format!("Sheet {count}"));
        self.active = crate::CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn switch_active_subsheet(&mut self, index: usize) {
        self.workbook.active_mut().switch_subsheet(index);
        self.active = crate::CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
    }

    /// Generates a Pivot Summary sub-sheet aggregating row counts and numeric sums grouped by column A.
    pub fn create_pivot_subsheet(&mut self) {
        use std::collections::BTreeMap;
        let (rows, cols, data): (usize, usize, Vec<(String, f64, bool)>) = {
            let sheet = self.workbook.active();
            let mut entries = Vec::new();
            for r in 1..sheet.row_count {
                let key = sheet.display_text(crate::CellPos::new(0, r)).trim().to_string();
                if key.is_empty() {
                    continue;
                }
                let mut sum_val = 0.0;
                let mut has_num = false;
                for c in 1..sheet.col_count.min(20) {
                    let raw = sheet.display_text(crate::CellPos::new(c, r));
                    let cleaned = raw.replace([',', '$'], "");
                    if let Ok(v) = cleaned.trim().parse::<f64>() {
                        sum_val += v;
                        has_num = true;
                    }
                }
                entries.push((key, sum_val, has_num));
            }
            (sheet.row_count, sheet.col_count, entries)
        };
        if data.is_empty() {
            self.status_toast = Some("No rows to pivot in column A.".into());
            return;
        }
        let mut grouped: BTreeMap<String, (usize, f64)> = BTreeMap::new();
        for (k, v, has_num) in data {
            let slot = grouped.entry(k).or_insert((0, 0.0));
            slot.0 += 1;
            if has_num {
                slot.1 += v;
            }
        }
        let sheet = self.workbook.active_mut();
        let tab_num = sheet.subsheets.len() + 1;
        sheet.add_subsheet(format!("Pivot {tab_num}"));
        sheet.row_count = rows.max(grouped.len() + 5);
        sheet.col_count = cols.max(6);
        sheet.set_raw(crate::CellPos::new(0, 0), "Group (Col A)".to_string());
        sheet.set_raw(crate::CellPos::new(1, 0), "Count".to_string());
        sheet.set_raw(crate::CellPos::new(2, 0), "Numeric Sum".to_string());
        for (i, (k, (cnt, sum))) in grouped.into_iter().enumerate() {
            let r = i + 1;
            sheet.set_raw(crate::CellPos::new(0, r), k);
            sheet.set_raw(crate::CellPos::new(1, r), cnt.to_string());
            sheet.set_raw(crate::CellPos::new(2, r), format!("{sum:.2}"));
        }
        sheet.recalc();
        self.active = crate::CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some("Created Pivot Summary tab.".into());
    }
}
