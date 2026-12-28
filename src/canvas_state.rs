//! `AppState` methods for Freeform Canvas / Whiteboard documents.

use crate::canvas::CanvasColor;
use crate::state::AppState;
use rune::TextEdit;

impl AppState {
    pub fn active_is_canvas(&self) -> bool {
        self.workbook.active().is_canvas()
    }

    pub fn canvas_add_node(&mut self, color: CanvasColor) {
        let text = self.canvas_new_note.text.trim().to_string();
        let final_text = if text.is_empty() {
            "New idea".to_string()
        } else {
            text
        };
        if let Some(board) = self.workbook.active_mut().canvas.as_mut() {
            board.add_node(final_text, color);
        }
        self.canvas_new_note = TextEdit::new("");
        self.persist();
    }

    pub fn canvas_move_node(&mut self, id: u64, dx: f32, dy: f32) {
        if let Some(board) = self.workbook.active_mut().canvas.as_mut() {
            board.move_node(id, dx, dy);
        }
        self.persist();
    }

    pub fn canvas_cycle_color(&mut self, id: u64) {
        if let Some(board) = self.workbook.active_mut().canvas.as_mut() {
            board.cycle_color(id);
        }
        self.persist();
    }

    pub fn canvas_delete_node(&mut self, id: u64) {
        if let Some(board) = self.workbook.active_mut().canvas.as_mut() {
            board.delete_node(id);
        }
        self.persist();
    }

    pub fn canvas_export_svg(&mut self) {
        let Some(board) = self.workbook.active().canvas.as_ref() else { return };
        let svg = board.to_svg();
        let fname = format!("{}.svg", crate::platform::sanitize_filename(&self.workbook.active().title));
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Canvas SVG to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, svg) {
            Ok(()) => self.status_toast = Some(format!("Exported SVG to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("SVG export failed: {e}")),
        }
    }
}
