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
        self.persist();
    }

    pub fn kanban_export_md(&mut self) {
        let Some(board) = self.workbook.active().kanban.as_ref() else { return };
        let md = format!("# {}\n\n{}", self.workbook.active().title, board.to_markdown());
        let fname = format!("{}.md", self.workbook.active().title.replace(' ', "-").to_lowercase());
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
        let fname = format!("{}.pdf", title.replace(' ', "-").to_lowercase());
        let Ok(Some(dir)) = crate::platform::pick_folder("Export PDF to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, pdf_bytes) {
            Ok(()) => self.status_toast = Some(format!("Exported PDF to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("PDF export failed: {e}")),
        }
    }
}
