//! `AppState` methods for Calendar / Planner documents.

use crate::state::AppState;
use rune::TextEdit;

impl AppState {
    pub fn active_is_calendar(&self) -> bool {
        self.workbook.active().is_calendar()
    }

    pub fn calendar_shift_month(&mut self, delta: i32) {
        if let Some(cal) = self.workbook.active_mut().calendar.as_mut() {
            cal.shift_month(delta);
        }
        self.persist();
    }

    pub fn calendar_select_day(&mut self, day: u32) {
        if let Some(cal) = self.workbook.active_mut().calendar.as_mut() {
            cal.selected_day = day.clamp(1, crate::calendar::CalendarDoc::days_in_month(cal.year, cal.month));
        }
        self.persist();
    }

    pub fn calendar_add_event(&mut self) {
        let title = self.calendar_new_event.text.trim().to_string();
        let final_title = if title.is_empty() {
            "New event".to_string()
        } else {
            title
        };
        let time = self.calendar_new_time.text.trim().to_string();
        if let Some(cal) = self.workbook.active_mut().calendar.as_mut() {
            cal.add_event(final_title, time);
        }
        self.calendar_new_event = TextEdit::new("");
        self.calendar_new_time = TextEdit::new("");
        self.persist();
    }

    pub fn calendar_toggle_event(&mut self, id: u64) {
        if let Some(cal) = self.workbook.active_mut().calendar.as_mut() {
            cal.toggle_event(id);
        }
        self.persist();
    }

    pub fn calendar_delete_event(&mut self, id: u64) {
        if let Some(cal) = self.workbook.active_mut().calendar.as_mut() {
            cal.delete_event(id);
        }
        self.persist();
    }

    pub fn calendar_export_md(&mut self) {
        let Some(cal) = self.workbook.active().calendar.as_ref() else { return };
        let md = format!("# {}\n\n{}", self.workbook.active().title, cal.to_markdown());
        let fname = format!("{}.md", crate::platform::sanitize_filename(&self.workbook.active().title));
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Calendar Markdown to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, md) {
            Ok(()) => self.status_toast = Some(format!("Exported calendar to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }
}
