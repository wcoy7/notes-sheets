use crate::formula::{CellPos, extract_refs, shift_formula_refs};
use crate::model::{CellStyle, ChartKind, ChartSpec, CustomTemplate, HAlign, NumberFormat, Workbook};
use crate::qfx::{guess_category, parse_qfx};
use crate::samples::default_workbook;
use crate::sync::{self, Msg as SyncMsg, Snapshot as SyncSnapshot, SyncConfig, SyncEvent, SyncHandle, To as SyncTo};
use rune::{TextEdit, Tx};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverKind {
    None,
    FormatMenu,
    TextColor,
    FillColor,
    FunctionsMenu,
    MoreMenu,
    SyncMenu,
}

pub struct AppState {
    pub workbook: Workbook,
    pub sidebar_open: bool,
    pub active: CellPos,
    pub sel_end: CellPos,
    pub editing_cell: bool,
    pub formula_edit: TextEdit,
    pub title_edit: TextEdit,
    pub search_edit: TextEdit,
    pub popover: PopoverKind,
    pub show_new_folder_modal: bool,
    pub new_folder_name: TextEdit,
    pub new_folder_smart: bool,
    pub new_folder_filter: TextEdit,
    pub show_templates_modal: bool,
    pub show_charts: bool,
    pub editing_template_id: Option<u64>,
    pub editing_template_sheet_id: Option<u64>,
    pub pre_edit_sheet_id: Option<u64>,
    pub undo_stack: Vec<Workbook>,
    pub redo_stack: Vec<Workbook>,
    pub clipboard: Option<(String, CellStyle, CellPos)>,
    pub status_toast: Option<String>,
    pub sync_config: SyncConfig,
    pub sync_trouble: Option<String>,
    pub sync_drives: Vec<(String, PathBuf)>,
    pub sync_handle: Option<SyncHandle>,
}

impl Default for AppState {
    fn default() -> Self {
        let workbook = Workbook::load_from_disk().unwrap_or_else(default_workbook);
        let active = CellPos::new(0, 0);
        let raw = workbook.active().get_raw(active).to_string();
        let title = workbook.active().title.clone();
        Self {
            workbook,
            sidebar_open: true,
            active,
            sel_end: active,
            editing_cell: false,
            formula_edit: TextEdit::new(raw),
            title_edit: TextEdit::new(title),
            search_edit: TextEdit::new(""),
            popover: PopoverKind::None,
            show_new_folder_modal: false,
            new_folder_name: TextEdit::new("New Folder"),
            new_folder_smart: false,
            new_folder_filter: TextEdit::new(""),
            show_templates_modal: false,
            show_charts: false,
            editing_template_id: None,
            editing_template_sheet_id: None,
            pre_edit_sheet_id: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: None,
            status_toast: None,
            sync_config: SyncConfig::load(),
            sync_trouble: None,
            sync_drives: sync::drives(),
            sync_handle: None,
        }
    }
}

impl AppState {
    /// Fresh sample workbook (used by deterministic headless snapshot scenes).
    pub fn with_samples() -> Self {
        let workbook = default_workbook();
        let active = CellPos::new(0, 0);
        let raw = workbook.active().get_raw(active).to_string();
        let title = workbook.active().title.clone();
        Self {
            workbook,
            sidebar_open: true,
            active,
            sel_end: active,
            editing_cell: false,
            formula_edit: TextEdit::new(raw),
            title_edit: TextEdit::new(title),
            search_edit: TextEdit::new(""),
            popover: PopoverKind::None,
            show_new_folder_modal: false,
            new_folder_name: TextEdit::new("New Folder"),
            new_folder_smart: false,
            new_folder_filter: TextEdit::new(""),
            show_templates_modal: false,
            show_charts: false,
            editing_template_id: None,
            editing_template_sheet_id: None,
            pre_edit_sheet_id: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: None,
            status_toast: None,
            sync_config: SyncConfig::default(),
            sync_trouble: None,
            sync_drives: Vec::new(),
            sync_handle: None,
        }
    }

    pub fn persist(&self) {
        self.workbook.save_to_disk();
        self.notify_sync_saved();
    }

    pub fn start_sync(&mut self, waker: rune::Waker) {
        if self.sync_handle.is_some() {
            return;
        }
        let init_snap = self.sync_snapshot();
        self.sync_handle = Some(sync::start(init_snap, waker));
    }

    fn sync_snapshot(&self) -> Option<SyncSnapshot> {
        let dir = self.sync_config.dir.clone()?;
        Some(SyncSnapshot::from_workbook(
            &self.workbook,
            dir,
            self.sync_config.synced.clone(),
        ))
    }

    pub fn notify_sync_saved(&self) {
        if let Some(handle) = &self.sync_handle {
            let _ = handle.tx.send(SyncMsg::Saved(self.sync_snapshot()));
        }
    }

    pub fn sync_place_label(&self) -> String {
        self.sync_config
            .dir
            .as_deref()
            .map(sync::place_label)
            .unwrap_or_else(|| "Local".into())
    }

    pub fn open_sync_menu(&mut self) {
        if self.popover == PopoverKind::SyncMenu {
            self.popover = PopoverKind::None;
        } else {
            self.sync_drives = sync::drives();
            self.popover = PopoverKind::SyncMenu;
        }
    }

    pub fn set_sync_folder(&mut self, dir: Option<PathBuf>) {
        self.sync_trouble = None;
        self.popover = PopoverKind::None;
        if dir == self.sync_config.dir {
            return;
        }
        self.sync_config.dir = dir.clone();
        self.sync_config.synced.clear();
        self.sync_config.save();
        self.notify_sync_saved();
        if let Some(d) = dir {
            let label = sync::place_label(&d);
            self.status_toast = Some(format!("Syncing sheets with {label}"));
            if let Some(handle) = &self.sync_handle {
                let _ = handle.tx.send(SyncMsg::SyncNow);
            }
        } else {
            self.status_toast = Some("Keeping sheets on this device only".into());
        }
    }

    pub fn choose_sync_drive(&mut self, root: PathBuf) {
        self.popover = PopoverKind::None;
        if let Some(handle) = &self.sync_handle {
            let _ = handle.tx.send(SyncMsg::Choose(root));
        } else if let Ok(target) = sync::settle_on(&root) {
            self.set_sync_folder(Some(target));
        }
    }

    pub fn choose_sync_folder_dialog(&mut self) {
        self.popover = PopoverKind::None;
        if let Some(picked) = sync::pick_folder_dialog() {
            self.choose_sync_drive(picked);
        }
    }

    pub fn sync_now(&mut self) {
        self.popover = PopoverKind::None;
        if let Some(handle) = &self.sync_handle {
            let _ = handle.tx.send(SyncMsg::SyncNow);
        }
    }

    pub fn open_sync_folder(&mut self) {
        self.popover = PopoverKind::None;
        if let Some(dir) = &self.sync_config.dir {
            sync::open_folder_in_shell(dir);
        }
    }

    pub fn poll_sync(&mut self) -> bool {
        let mut events = Vec::new();
        if let Some(handle) = &self.sync_handle {
            while let Ok(ev) = handle.rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return false;
        }
        let mut changed = false;
        for ev in events {
            match ev {
                SyncEvent::Chosen(Ok(dir)) => {
                    self.set_sync_folder(Some(dir));
                    changed = true;
                }
                SyncEvent::Chosen(Err(msg)) => {
                    self.sync_trouble = Some(msg.clone());
                    self.status_toast = Some(msg);
                    changed = true;
                }
                SyncEvent::Work(work) => {
                    if self.sync_config.dir.as_ref() != Some(&work.dir) {
                        continue;
                    }
                    let mut applied_any = false;
                    let mut updated_synced = work.synced;
                    for ch in work.changes {
                        let cur_json = self
                            .workbook
                            .sheets
                            .iter()
                            .find(|s| s.id == ch.id)
                            .and_then(|s| serde_json::to_string_pretty(s).ok());
                        // Skip if local state moved on or user is actively editing this sheet
                        let busy = self.workbook.active_id == ch.id && self.editing_cell;
                        if cur_json != ch.had || (busy && matches!(ch.to, SyncTo::Remove)) {
                            continue;
                        }
                        match ch.to {
                            SyncTo::Take(mut sheet) => {
                                sheet.recalc();
                                let h = sync::hash_sheet(&sheet);
                                if let Some(slot) = self.workbook.sheets.iter_mut().find(|s| s.id == ch.id) {
                                    *slot = sheet;
                                } else {
                                    self.workbook.next_id = self.workbook.next_id.max(sheet.id + 1);
                                    self.workbook.sheets.insert(0, sheet);
                                }
                                updated_synced.insert(ch.id, h);
                                applied_any = true;
                            }
                            SyncTo::KeepBoth(mut remote) => {
                                if let Some(existing) = self.workbook.sheets.iter().find(|s| s.id == ch.id).cloned() {
                                    let copy_id = self.workbook.next_id;
                                    self.workbook.next_id += 1;
                                    let mut local_copy = existing;
                                    local_copy.id = copy_id;
                                    local_copy.title = sync::copy_title(&local_copy.title);
                                    local_copy.recalc();
                                    self.workbook.sheets.insert(0, local_copy);
                                }
                                remote.recalc();
                                let h = sync::hash_sheet(&remote);
                                if let Some(slot) = self.workbook.sheets.iter_mut().find(|s| s.id == ch.id) {
                                    *slot = remote;
                                } else {
                                    self.workbook.sheets.insert(0, remote);
                                }
                                updated_synced.insert(ch.id, h);
                                applied_any = true;
                            }
                            SyncTo::Remove => {
                                if self.workbook.sheets.len() > 1 {
                                    self.workbook.sheets.retain(|s| s.id != ch.id);
                                    if self.workbook.active_id == ch.id {
                                        self.workbook.active_id = self.workbook.sheets[0].id;
                                    }
                                    updated_synced.remove(&ch.id);
                                    applied_any = true;
                                }
                            }
                        }
                    }
                    self.sync_trouble = work.trouble;
                    self.sync_config.synced = updated_synced;
                    self.sync_config.save();
                    if applied_any {
                        self.sync_editors_from_active();
                        self.workbook.save_to_disk();
                        self.notify_sync_saved();
                    }
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.workbook.clone());
        if self.undo_stack.len() > 60 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.workbook.clone());
            self.workbook = prev;
            self.workbook.recalc_all();
            self.sync_editors_from_active();
            self.persist();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.workbook.clone());
            self.workbook = next;
            self.workbook.recalc_all();
            self.sync_editors_from_active();
            self.persist();
        }
    }

    pub fn sync_editors_from_active(&mut self) {
        let raw = self.workbook.active().get_raw(self.active).to_string();
        self.formula_edit = TextEdit::new(raw);
        let title = self.workbook.active().title.clone();
        self.title_edit = TextEdit::new(title);
    }

    pub fn sync_title_to_model(&mut self) {
        let t = self.title_edit.text.trim().to_string();
        if !t.is_empty() && t != self.workbook.active().title {
            self.workbook.active_mut().title = t;
            self.persist();
        }
    }

    pub fn commit_formula_edit(&mut self) {
        let new_raw = self.formula_edit.text.clone();
        let old_raw = self.workbook.active().get_raw(self.active).to_string();
        if new_raw != old_raw {
            self.push_undo();
            self.workbook.active_mut().set_raw(self.active, new_raw);
            self.workbook.active_mut().time_label = "Just now".into();
            self.persist();
        }
        self.editing_cell = false;
    }

    pub fn select_cell(&mut self, pos: CellPos, extend_selection: bool) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let sheet = self.workbook.active();
        let clamped = CellPos::new(
            pos.col.min(sheet.col_count.saturating_sub(1)),
            pos.row.min(sheet.row_count.saturating_sub(1)),
        );
        self.active = clamped;
        if !extend_selection {
            self.sel_end = clamped;
        }
        let raw = self.workbook.active().get_raw(clamped).to_string();
        self.formula_edit = TextEdit::new(raw);
        self.popover = PopoverKind::None;
    }

    pub fn start_cell_edit(&mut self, pos: CellPos, tx: &mut Tx) {
        self.select_cell(pos, false);
        self.editing_cell = true;
        tx.focus("formula-input", false);
    }

    pub fn switch_sheet(&mut self, id: u64) {
        if self.editing_template_id.is_some() {
            self.finish_editing_template(false);
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.workbook.active_id = id;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
    }

    pub fn new_sheet(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.push_undo();
        let n = self.workbook.sheets.len() + 1;
        self.workbook.add_sheet(format!("Untitled Sheet {n}"));
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn duplicate_active_sheet(&mut self) {
        self.push_undo();
        let mut copy = self.workbook.active().clone();
        let id = self.workbook.next_id;
        self.workbook.next_id += 1;
        copy.id = id;
        copy.title = format!("{} Copy", copy.title);
        copy.time_label = "Just now".into();
        self.workbook.sheets.insert(0, copy);
        self.workbook.active_id = id;
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn delete_active_sheet(&mut self) {
        if self.workbook.sheets.len() <= 1 {
            return;
        }
        self.push_undo();
        self.workbook.delete_active();
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn open_new_folder_modal(&mut self, tx: &mut Tx) {
        self.popover = PopoverKind::None;
        self.show_new_folder_modal = true;
        self.new_folder_name = TextEdit::new("New Folder");
        self.new_folder_smart = false;
        self.new_folder_filter = TextEdit::new("");
        tx.focus("new-folder-name-input", false);
    }

    pub fn close_new_folder_modal(&mut self) {
        self.show_new_folder_modal = false;
    }

    pub fn confirm_new_folder(&mut self) {
        let name = self.new_folder_name.text.trim().to_string();
        if name.is_empty() {
            return;
        }
        let filter = self.new_folder_filter.text.trim().to_string();
        self.push_undo();
        let fid = self.workbook.add_folder(name, self.new_folder_smart, filter);
        self.workbook.active_folder = Some(fid);
        self.show_new_folder_modal = false;
        self.persist();
    }

    pub fn select_folder(&mut self, folder_id: Option<u64>) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.workbook.active_folder = folder_id;
        self.popover = PopoverKind::None;
        // If active sheet isn't in the newly selected folder, switch to the first visible sheet
        let active_visible = self
            .workbook
            .sheets
            .iter()
            .find(|s| s.id == self.workbook.active_id)
            .map(|s| self.workbook.sheet_matches_folder(s, folder_id))
            .unwrap_or(false);
        if !active_visible {
            if let Some(first_id) = self
                .workbook
                .sheets
                .iter()
                .find(|s| self.workbook.sheet_matches_folder(s, folder_id))
                .map(|s| s.id)
            {
                self.workbook.active_id = first_id;
                self.active = CellPos::new(0, 0);
                self.sel_end = self.active;
                self.sync_editors_from_active();
            }
        }
        self.persist();
    }

    pub fn move_active_sheet_to_folder(&mut self, folder_id: Option<u64>) {
        self.push_undo();
        self.workbook.active_mut().folder_id = folder_id;
        self.popover = PopoverKind::None;
        self.persist();
    }

    pub fn delete_active_folder(&mut self) {
        if let Some(fid) = self.workbook.active_folder {
            self.push_undo();
            self.workbook.delete_folder(fid);
            self.popover = PopoverKind::None;
            self.persist();
        }
    }

    pub fn open_templates_modal(&mut self) {
        self.popover = PopoverKind::None;
        self.show_templates_modal = true;
    }

    pub fn close_templates_modal(&mut self) {
        self.show_templates_modal = false;
    }

    pub fn toggle_charts(&mut self) {
        self.show_charts = !self.show_charts;
    }

    pub fn add_chart_from_selection(&mut self) {
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active();
        let (label_col, value_col, start_row, end_row) = if a != b && b.col > a.col {
            (a.col, b.col, a.row, b.row)
        } else {
            // Smart default: find first column containing numbers
            let mut vcol = 1.min(sheet.col_count - 1);
            for c in 1..sheet.col_count.min(6) {
                let has_num = (1..sheet.row_count.min(12))
                    .any(|r| matches!(sheet.get_value(CellPos::new(c, r)), crate::formula::Value::Number(_)));
                if has_num {
                    vcol = c;
                    break;
                }
            }
            let mut er = 1usize;
            for r in 1..sheet.row_count.min(12) {
                let lbl = sheet.display_text(CellPos::new(0, r)).to_lowercase();
                if lbl == "total" || lbl.starts_with("total ") {
                    break;
                }
                if matches!(sheet.get_value(CellPos::new(vcol, r)), crate::formula::Value::Number(_)) {
                    er = r;
                }
            }
            (0, vcol, 1, er.max(1))
        };
        let col_title = sheet.display_text(CellPos::new(value_col, 0));
        let title = if col_title.is_empty() { "Chart".into() } else { col_title };
        self.push_undo();
        self.workbook.active_mut().charts.push(ChartSpec {
            title,
            kind: ChartKind::Bar,
            label_col,
            value_col,
            value_col_2: None,
            series_names: None,
            start_row,
            end_row,
            color: 0x2E7D4F,
        });
        self.show_charts = true;
        self.popover = PopoverKind::None;
        self.persist();
    }

    pub fn cycle_chart_kind(&mut self, idx: usize) {
        self.push_undo();
        if let Some(ch) = self.workbook.active_mut().charts.get_mut(idx) {
            ch.kind = ch.kind.next();
        }
        self.persist();
    }

    pub fn delete_chart(&mut self, idx: usize) {
        self.push_undo();
        let charts = &mut self.workbook.active_mut().charts;
        if idx < charts.len() {
            charts.remove(idx);
        }
        self.persist();
    }

    pub fn new_sheet_from_template(&mut self, tpl_id: u64) {
        if self.editing_template_id.is_some() {
            self.finish_editing_template(false);
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let Some(tpl) = self.workbook.templates.iter().find(|t| t.id == tpl_id).cloned() else {
            return;
        };
        self.push_undo();
        let id = self.workbook.next_id;
        self.workbook.next_id += 1;
        let mut sheet = tpl.sheet.clone();
        sheet.id = id;
        sheet.title = tpl.name.clone();
        sheet.time_label = "Just now".into();
        if let Some(fid) = self.workbook.active_folder {
            if self.workbook.folders.iter().any(|f| f.id == fid && !f.is_smart) {
                sheet.folder_id = Some(fid);
            }
        }
        sheet.recalc();
        self.workbook.sheets.insert(0, sheet);
        self.workbook.active_id = id;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.show_templates_modal = false;
        self.show_charts = !self.workbook.active().charts.is_empty();
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn edit_template(&mut self, tpl_id: u64) {
        if self.editing_template_id.is_some() {
            self.finish_editing_template(false);
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let Some(tpl) = self.workbook.templates.iter().find(|t| t.id == tpl_id).cloned() else {
            return;
        };
        self.pre_edit_sheet_id = Some(self.workbook.active_id);
        let temp_id = 900_000 + tpl_id;
        let mut work = tpl.sheet.clone();
        work.id = temp_id;
        work.title = tpl.name.clone();
        work.recalc();
        self.workbook.sheets.retain(|s| s.id != temp_id);
        self.workbook.sheets.push(work);
        self.workbook.active_id = temp_id;
        self.editing_template_id = Some(tpl_id);
        self.editing_template_sheet_id = Some(temp_id);
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.show_templates_modal = false;
        self.show_charts = !self.workbook.active().charts.is_empty();
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
    }

    pub fn finish_editing_template(&mut self, show_toast: bool) {
        let Some(tpl_id) = self.editing_template_id.take() else { return };
        let temp_id = self.editing_template_sheet_id.take();
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let mut saved_name = String::new();
        if let Some(tid) = temp_id {
            if let Some(pos) = self.workbook.sheets.iter().position(|s| s.id == tid) {
                let mut edited = self.workbook.sheets.remove(pos);
                edited.recalc();
                saved_name = edited.title.clone();
                if let Some(tpl) = self.workbook.templates.iter_mut().find(|t| t.id == tpl_id) {
                    if !saved_name.trim().is_empty() {
                        tpl.name = saved_name.clone();
                    }
                    tpl.sheet = edited;
                }
            }
        }
        if let Some(prev_id) = self.pre_edit_sheet_id.take() {
            if self.workbook.sheets.iter().any(|s| s.id == prev_id) {
                self.workbook.active_id = prev_id;
            } else if let Some(first) = self.workbook.sheets.first() {
                self.workbook.active_id = first.id;
            }
        }
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        if show_toast && !saved_name.is_empty() {
            self.status_toast = Some(format!("Updated template \"{saved_name}\""));
        }
    }

    pub fn save_active_as_template(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let mut sheet = self.workbook.active().clone();
        let id = self.workbook.next_template_id.max(1);
        self.workbook.next_template_id = id + 1;
        let name = sheet.title.clone();
        sheet.id = 10_000 + id;
        sheet.recalc();
        self.workbook.templates.push(CustomTemplate {
            id,
            name: name.clone(),
            category: "Custom".into(),
            description: "Saved from your sheet — edit anytime.".into(),
            badge_color: 0xDCECE0,
            sheet,
        });
        self.popover = PopoverKind::None;
        self.status_toast = Some(format!("Saved \"{name}\" as a template"));
        self.persist();
    }

    pub fn delete_template(&mut self, tpl_id: u64) {
        self.workbook.templates.retain(|t| t.id != tpl_id);
        self.persist();
    }

    pub fn restore_default_templates(&mut self) {
        self.workbook.restore_default_templates();
        self.persist();
    }

    pub fn toggle_popover(&mut self, kind: PopoverKind) {
        self.popover = if self.popover == kind {
            PopoverKind::None
        } else {
            kind
        };
    }

    pub fn selected_bounds(&self) -> (CellPos, CellPos) {
        (
            CellPos::new(self.active.col.min(self.sel_end.col), self.active.row.min(self.sel_end.row)),
            CellPos::new(self.active.col.max(self.sel_end.col), self.active.row.max(self.sel_end.row)),
        )
    }

    #[allow(dead_code)]
    pub fn for_each_selected_pos(&self, mut f: impl FnMut(CellPos)) {
        let (a, b) = self.selected_bounds();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                f(CellPos::new(c, r));
            }
        }
    }

    pub fn apply_style_change(&mut self, mut f: impl FnMut(&mut CellStyle)) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active_mut();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                sheet.update_style(CellPos::new(c, r), &mut f);
            }
        }
        self.workbook.active_mut().recalc();
        self.persist();
    }

    pub fn toggle_bold(&mut self) {
        let target = !self.workbook.active().get_style(self.active).bold;
        self.apply_style_change(|st| st.bold = target);
    }

    pub fn toggle_italic(&mut self) {
        let target = !self.workbook.active().get_style(self.active).italic;
        self.apply_style_change(|st| st.italic = target);
    }

    pub fn set_align(&mut self, align: HAlign) {
        self.apply_style_change(|st| st.align = align);
    }

    pub fn set_format(&mut self, fmt: NumberFormat) {
        self.apply_style_change(|st| st.format = fmt);
        self.popover = PopoverKind::None;
    }

    pub fn set_text_color(&mut self, color: Option<u32>) {
        self.apply_style_change(|st| st.text_color = color);
        self.popover = PopoverKind::None;
    }

    pub fn set_fill_color(&mut self, color: Option<u32>) {
        self.apply_style_change(|st| st.fill_color = color);
        self.popover = PopoverKind::None;
    }

    pub fn insert_function_snippet(&mut self, snippet: &str, tx: &mut Tx) {
        self.formula_edit = TextEdit::new(snippet);
        self.editing_cell = true;
        self.popover = PopoverKind::None;
        tx.focus("formula-input", false);
    }

    pub fn move_active(&mut self, dcol: isize, drow: isize, extend: bool) {
        let sheet = self.workbook.active();
        let nc = (self.active.col as isize + dcol)
            .clamp(0, sheet.col_count.saturating_sub(1) as isize) as usize;
        let nr = (self.active.row as isize + drow)
            .clamp(0, sheet.row_count.saturating_sub(1) as isize) as usize;
        self.select_cell(CellPos::new(nc, nr), extend);
    }

    pub fn clear_selected(&mut self) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active_mut();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                if let Some(cell) = sheet.cells.get_mut(&CellPos::new(c, r)) {
                    cell.raw.clear();
                }
            }
        }
        self.workbook.active_mut().recalc();
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn copy_active(&mut self) {
        let sheet = self.workbook.active();
        let raw = sheet.get_raw(self.active).to_string();
        let style = sheet.get_style(self.active);
        self.clipboard = Some((raw, style, self.active));
    }

    pub fn paste_active(&mut self) {
        let Some((raw, style, src)) = self.clipboard.clone() else { return };
        self.push_undo();
        let dc = self.active.col as isize - src.col as isize;
        let dr = self.active.row as isize - src.row as isize;
        let new_raw = if raw.starts_with('=') {
            shift_formula_refs(&raw, dc, dr)
        } else {
            raw
        };
        let sheet = self.workbook.active_mut();
        sheet.set_cell(self.active.col, self.active.row, new_raw, style);
        sheet.recalc();
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn import_qfx_dialog(&mut self) {
        self.popover = PopoverKind::None;
        let output = {
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                std::process::Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-Sta",
                        "-Command",
                        concat!(
                            "Add-Type -AssemblyName System.Windows.Forms; ",
                            "$d = New-Object System.Windows.Forms.OpenFileDialog; ",
                            "$d.Title = 'Import QFX / OFX Bank Statement'; ",
                            "$d.Filter = 'QFX / OFX Files (*.qfx;*.ofx)|*.qfx;*.ofx|All Files (*.*)|*.*'; ",
                            "if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { ",
                            "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; ",
                            "Write-Output $d.FileName }"
                        ),
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output()
            }
            #[cfg(target_os = "macos")]
            {
                std::process::Command::new("osascript")
                    .args([
                        "-e",
                        r#"POSIX path of (choose file with prompt "Import QFX / OFX Bank Statement")"#,
                    ])
                    .output()
            }
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            {
                Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "File dialog not implemented on this OS",
                ))
            }
        };
        let Ok(out) = output else {
            self.status_toast = Some("Could not open file picker".into());
            return;
        };
        if !out.status.success() {
            return;
        }
        let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if path_str.is_empty() {
            return;
        }
        let path = std::path::Path::new(&path_str);
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "statement.qfx".into());
        let Ok(content) = std::fs::read_to_string(path) else {
            self.status_toast = Some(format!("Failed to read {file_name}"));
            return;
        };
        self.import_qfx_content(&content, &file_name);
    }

    pub fn import_qfx_content(&mut self, content: &str, source_name: &str) {
        let stmt = parse_qfx(content);
        if stmt.transactions.is_empty() {
            self.status_toast = Some(format!("No transactions found in {source_name}"));
            return;
        }
        self.push_undo();

        // Check if active sheet is already a Checkbook Register layout
        let is_register = self
            .workbook
            .active()
            .display_text(CellPos::new(7, 0))
            .eq_ignore_ascii_case("balance")
            && self
                .workbook
                .active()
                .display_text(CellPos::new(5, 0))
                .to_lowercase()
                .contains("payment");

        if !is_register {
            let id = self.workbook.next_id;
            self.workbook.next_id += 1;
            let mut reg = crate::samples::checkbook_register(id);
            reg.title = format!("Register — {}", source_name.trim_end_matches(".qfx").trim_end_matches(".ofx").trim_end_matches(".QFX").trim_end_matches(".OFX"));
            // Keep headers (row 0) and replace starter rows with clean opening balance row
            reg.cells.retain(|p, _| p.row == 0);
            reg.set_cell(0, 1, stmt.transactions[0].date.clone(), CellStyle::default());
            reg.set_cell(2, 1, "Opening Balance", CellStyle { bold: true, ..CellStyle::default() });
            reg.set_cell(3, 1, "Opening", CellStyle { align: HAlign::Center, fill_color: Some(0xF1F3F1), ..CellStyle::default() });
            reg.set_cell(4, 1, "Cleared", CellStyle { align: HAlign::Center, fill_color: Some(0xD9F0DC), ..CellStyle::default() });
            let opening = if let Some(ledger) = stmt.ledger_balance {
                let net: f64 = stmt.transactions.iter().map(|t| t.amount).sum();
                (ledger - net).max(0.0)
            } else {
                0.0
            };
            reg.set_cell(6, 1, format!("{opening:.2}"), CellStyle { align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() });
            reg.set_cell(7, 1, "=G2-F2", CellStyle { bold: true, align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() });
            if let Some(fid) = self.workbook.active_folder {
                if self.workbook.folders.iter().any(|f| f.id == fid && !f.is_smart) {
                    reg.folder_id = Some(fid);
                }
            }
            self.workbook.sheets.insert(0, reg);
            self.workbook.active_id = id;
        }

        let sheet = self.workbook.active_mut();
        // Collect existing (date, payee_lower, amount_cents) for duplicate skipping
        let mut seen = std::collections::HashSet::new();
        let mut last_row = 1usize;
        for r in 1..sheet.row_count {
            let date = sheet.display_text(CellPos::new(0, r));
            let payee = sheet.display_text(CellPos::new(2, r));
            if !date.is_empty() || !payee.is_empty() {
                last_row = r;
                let pay = sheet.get_value(CellPos::new(5, r)).to_number().unwrap_or(0.0);
                let dep = sheet.get_value(CellPos::new(6, r)).to_number().unwrap_or(0.0);
                let net_cents = ((dep - pay) * 100.0).round() as i64;
                seen.insert((date, payee.to_lowercase(), net_cents));
            }
        }

        let mut added = 0usize;
        let mut skipped = 0usize;
        let currency = CellStyle { align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() };
        let currency_b = CellStyle { bold: true, align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() };

        for txn in stmt.transactions {
            let cents = (txn.amount * 100.0).round() as i64;
            let key = (txn.date.clone(), txn.payee.to_lowercase(), cents);
            if seen.contains(&key) {
                skipped += 1;
                continue;
            }
            seen.insert(key);
            last_row += 1;
            if last_row >= sheet.row_count {
                sheet.row_count = last_row + 15;
            }
            let r = last_row;
            let rn = r + 1;
            let prev = r;
            let (cat, cat_fill) = guess_category(&txn.payee, txn.amount);

            sheet.set_cell(0, r, txn.date, CellStyle::default());
            if !txn.check_num.is_empty() {
                sheet.set_cell(1, r, txn.check_num, CellStyle { align: HAlign::Center, ..CellStyle::default() });
            }
            sheet.set_cell(2, r, txn.payee, CellStyle::default());
            sheet.set_cell(3, r, cat, CellStyle { align: HAlign::Center, fill_color: Some(cat_fill), text_color: Some(0x283029), ..CellStyle::default() });
            sheet.set_cell(4, r, "Cleared", CellStyle { align: HAlign::Center, fill_color: Some(0xD9F0DC), text_color: Some(0x283029), ..CellStyle::default() });
            if txn.amount < 0.0 {
                sheet.set_cell(5, r, format!("{:.2}", txn.amount.abs()), currency);
            } else if txn.amount > 0.0 {
                sheet.set_cell(6, r, format!("{:.2}", txn.amount), currency);
            }
            sheet.set_cell(7, r, format!("=H{prev}-F{rn}+G{rn}"), currency_b);
            added += 1;
        }

        // Update or add Running Balance chart
        if let Some(ch) = sheet.charts.iter_mut().find(|c| c.value_col == 7) {
            ch.end_row = last_row;
        } else {
            sheet.charts.push(ChartSpec {
                title: "Running Balance".into(),
                kind: ChartKind::Line,
                label_col: 0,
                value_col: 7,
                value_col_2: None,
                series_names: None,
                start_row: 1,
                end_row: last_row,
                color: 0x2E7D4F,
            });
        }

        sheet.recalc();
        self.show_charts = true;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(if skipped > 0 {
            format!("Imported {added} transactions from {source_name} (skipped {skipped} duplicates)")
        } else {
            format!("Imported {added} transactions from {source_name}")
        });
    }

    pub fn export_active_csv(&mut self) {
        let csv = self.workbook.active().to_csv();
        let safe_name: String = self
            .workbook
            .active()
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
            .collect();
        let home = if cfg!(target_os = "windows") {
            std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))
        } else {
            std::env::var_os("HOME")
        };
        if let Some(home) = home {
            let dir = std::path::PathBuf::from(home).join("Downloads");
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join(format!("{safe_name}.csv"));
            match std::fs::write(&path, csv) {
                Ok(()) => {
                    self.status_toast = Some(format!("Saved CSV to Downloads/{safe_name}.csv"));
                }
                Err(e) => {
                    self.status_toast = Some(format!("Failed to save CSV: {e}"));
                }
            }
        }
        self.popover = PopoverKind::None;
    }

    pub fn formula_refs_for_active(&self) -> Vec<(CellPos, CellPos)> {
        if self.editing_cell && self.formula_edit.text.starts_with('=') {
            return extract_refs(&self.formula_edit.text);
        }
        Vec::new()
    }
}
