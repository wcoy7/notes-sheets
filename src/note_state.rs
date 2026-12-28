//! The open note's editing session, and the `AppState` actions the note editor drives.

use crate::note::{self, FontRun, IMG_LABEL, IMG_PREFIX, Note};
use crate::state::{AppState, PopoverKind};
use rune::{Block, ClipboardContent, Mark, TextEdit, Tx};
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// How long typing must pause before a note is written to disk.
const AUTOSAVE_AFTER: Duration = Duration::from_millis(1200);

/// Which of the note toolbar's menus is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NoteMenu {
    #[default]
    None,
    Style,
    Family,
    Size,
    Color,
    Page,
    More,
}

/// A font change armed at the caret, applied to the next text typed there.
#[derive(Clone, Debug)]
pub struct PendingFont {
    pub at: usize,
    pub family: Option<Option<String>>,
    pub size: Option<Option<f32>>,
}

pub struct NoteSession {
    /// The sheet id of the note in the editor.
    pub sheet_id: Option<u64>,
    pub edit: TextEdit,
    pub fonts: Vec<FontRun>,
    /// `edit.text` as of the last time `fonts` were brought up to date.
    pub fonts_text: String,
    pub pending_font: Option<PendingFont>,
    /// Hash of the editor content last written to the note.
    saved_hash: u64,
    /// When the content first changed since the last save.
    pub dirty_since: Option<Instant>,
    /// Markdown source mode: the Markdown being edited directly.
    pub source: Option<TextEdit>,
    pub menu: NoteMenu,
    /// Hex input of the colour menus.
    pub color_edit: TextEdit,
    /// Status line text (export results and the like).
    pub status: Option<String>,
    /// Decodes embedded images; made once the app's waker is known.
    pub image_cache: RefCell<Option<rune::ImageCache>>,
    /// Decoded images by image id.
    pub images: RefCell<HashMap<String, rune::Image>>,
    /// Installed font families, listed on first use.
    pub families: RefCell<Option<Vec<String>>>,
}

impl Default for NoteSession {
    fn default() -> Self {
        Self {
            sheet_id: None,
            edit: TextEdit::new("").rich().allow_color(true),
            fonts: Vec::new(),
            fonts_text: String::new(),
            pending_font: None,
            saved_hash: 0,
            dirty_since: None,
            source: None,
            menu: NoteMenu::None,
            color_edit: TextEdit::new(""),
            status: None,
            image_cache: RefCell::new(None),
            images: RefCell::new(HashMap::new()),
            families: RefCell::new(None),
        }
    }
}

fn content_hash(edit: &TextEdit, fonts: &[FontRun]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    edit.text.hash(&mut h);
    edit.marks().hash(&mut h);
    edit.blocks().hash(&mut h);
    for f in fonts {
        (f.start, f.end, &f.family, f.size.map(f32::to_bits)).hash(&mut h);
    }
    h.finish()
}

impl NoteSession {
    /// The selection as an ordered byte range.
    pub fn selection(&self) -> std::ops::Range<usize> {
        let (a, b) = (self.edit.anchor.min(self.edit.focus), self.edit.anchor.max(self.edit.focus));
        a..b
    }

    /// Font runs as they apply to the editor's current text (the editor may have changed
    /// it since `fonts` were last brought up to date).
    pub fn live_fonts(&self) -> std::borrow::Cow<'_, [FontRun]> {
        if self.fonts_text == self.edit.text {
            std::borrow::Cow::Borrowed(&self.fonts)
        } else {
            let mut f = self.fonts.clone();
            note::remap_runs(&mut f, &self.fonts_text, &self.edit.text);
            std::borrow::Cow::Owned(f)
        }
    }

    /// Brings `fonts` up to date with the editor's text, applying an armed typing font.
    pub fn sync_fonts(&mut self) {
        if self.fonts_text == self.edit.text {
            if let Some(p) = &self.pending_font {
                if self.edit.focus != p.at || self.edit.anchor != p.at {
                    self.pending_font = None;
                }
            }
            return;
        }
        let range = note::edit_range(&self.fonts_text, &self.edit.text);
        note::remap_runs(&mut self.fonts, &self.fonts_text, &self.edit.text);
        if let (Some(p), Some((start, old_end, new_end))) = (self.pending_font.clone(), range) {
            if start == p.at && old_end == start && new_end > start {
                note::apply_font(&mut self.fonts, start..new_end, p.family.clone(), p.size);
                self.pending_font = Some(PendingFont { at: new_end, ..p });
            } else {
                self.pending_font = None;
            }
        }
        self.fonts_text = self.edit.text.clone();
    }

    /// The font in effect at the caret (or the selection's start), armed typing font first.
    pub fn caret_font(&self) -> (Option<String>, Option<f32>) {
        let sel = self.selection();
        let fonts = self.live_fonts();
        let at = if sel.is_empty() { sel.start.saturating_sub(1) } else { sel.start };
        let (mut fam, mut size) = note::font_at(&fonts, at);
        if let Some(p) = &self.pending_font {
            if let Some(f) = &p.family {
                fam = f.clone();
            }
            if let Some(sz) = p.size {
                size = sz;
            }
        }
        (fam, size)
    }

    /// Image ids of the pills in the selection (or touching the caret).
    pub fn selected_images(&self) -> Vec<String> {
        let sel = self.selection();
        self.edit
            .pills()
            .filter(|(r, _)| if sel.is_empty() { r.start <= sel.start && sel.start <= r.end } else { r.start < sel.end && sel.start < r.end })
            .filter_map(|(_, id)| id.strip_prefix(IMG_PREFIX).map(str::to_string))
            .collect()
    }

    /// The decoded image for `id`, decoding it on first use.
    pub fn image(&self, id: &str, note: &Note) -> Option<rune::Image> {
        if let Some(img) = self.images.borrow().get(id) {
            return Some(img.clone());
        }
        let data = note.images.get(id)?;
        let mut cache = self.image_cache.borrow_mut();
        let cache = cache.get_or_insert_with(|| rune::ImageCache::new(std::sync::Arc::new(|| {})));
        let img = cache.load(data.bytes());
        self.images.borrow_mut().insert(id.to_string(), img.clone());
        Some(img)
    }

    /// Installed font families worth offering, read from fontconfig once.
    pub fn font_families(&self) -> Vec<String> {
        if let Some(list) = self.families.borrow().as_ref() {
            return list.clone();
        }
        let mut list: Vec<String> = std::process::Command::new("fc-list")
            .args([":", "family"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split(',').next())
            .map(|f| f.trim().to_string())
            .filter(|f| {
                !f.is_empty()
                    && !f.contains("Awesome")
                    && !f.contains("Emoji")
                    && !f.contains("Symbol")
                    && !f.ends_with(" UI")
                    && !f.contains("Rotated")
                    && !f.contains("Vertical")
                    // Script-specific Noto faces (Noto Sans Arabic, …) crowd out the useful ones.
                    && !(f.starts_with("Noto ") && f.split_whitespace().count() > 2 && !f.contains("Mono"))
            })
            .collect();
        list.sort();
        list.dedup();
        *self.families.borrow_mut() = Some(list.clone());
        list
    }
}

impl AppState {
    pub fn active_is_note(&self) -> bool {
        self.workbook.active().is_note()
    }

    /// Loads the active sheet's note into the editor (or empties the editor for a spreadsheet).
    pub fn note_reload(&mut self) {
        let sheet = self.workbook.active();
        let Some(n) = &sheet.note else {
            self.note.sheet_id = None;
            self.note.source = None;
            return;
        };
        let (edit, fonts) = note::to_edit(n);
        let id = sheet.id;
        let same = self.note.sheet_id == Some(id);
        let ns = &mut self.note;
        ns.sheet_id = Some(id);
        ns.fonts_text = edit.text.clone();
        ns.saved_hash = content_hash(&edit, &fonts);
        ns.edit = edit;
        ns.fonts = fonts;
        ns.pending_font = None;
        ns.dirty_since = None;
        ns.menu = NoteMenu::None;
        if !same {
            ns.source = None;
            ns.status = None;
        }
        if ns.edit.text.is_empty() {
            ns.edit.focused = true;
        }
    }

    /// Writes the editor's content back to its note when it changed, and saves the workbook.
    pub fn note_commit(&mut self) {
        let Some(id) = self.note.sheet_id else { return };
        if let Some(src) = &self.note.source {
            let md = src.text.clone();
            let Some(n) = self.workbook.sheets.iter_mut().find(|s| s.id == id).and_then(|s| s.note.as_mut()) else { return };
            if n.markdown != md {
                n.markdown = md;
                n.prune_images();
                self.persist();
            }
            return;
        }
        self.note.sync_fonts();
        let hash = content_hash(&self.note.edit, &self.note.fonts);
        self.note.dirty_since = None;
        if hash == self.note.saved_hash {
            return;
        }
        let md = note::from_edit(&self.note.edit, &self.note.fonts);
        let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) else { return };
        let Some(n) = sheet.note.as_mut() else { return };
        self.note.saved_hash = hash;
        if n.markdown != md {
            n.markdown = md;
            n.prune_images();
            sheet.time_label = "Just now".into();
            self.persist();
        }
    }

    /// Called from the app's poll: keeps font runs in step and autosaves after a pause.
    pub fn note_poll(&mut self) -> bool {
        if self.note.sheet_id.is_none() || self.note.source.is_some() {
            return false;
        }
        self.note.sync_fonts();
        let hash = content_hash(&self.note.edit, &self.note.fonts);
        if hash == self.note.saved_hash {
            self.note.dirty_since = None;
            return false;
        }
        let since = *self.note.dirty_since.get_or_insert_with(Instant::now);
        if since.elapsed() >= AUTOSAVE_AFTER {
            self.note_commit();
            return true;
        }
        false
    }

    /// The editor, with font runs brought up to date first (the field's edit lens).
    pub fn note_edit_mut(&mut self) -> &mut TextEdit {
        self.note.sync_fonts();
        &mut self.note.edit
    }

    pub fn new_note(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.push_undo();
        let n = self.workbook.sheets.iter().filter(|s| s.is_note()).count() + 1;
        let id = self.workbook.add_sheet(if n == 1 { "Untitled Note".to_string() } else { format!("Untitled Note {n}") });
        if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
            sheet.note = Some(Note::new());
            sheet.cells.clear();
        }
        self.sync_editors_from_active();
        self.persist();
    }

    fn note_changed(&mut self) {
        self.note.dirty_since.get_or_insert_with(Instant::now);
    }

    fn note_refocus(tx: &mut Tx) {
        tx.focus("note-editor", false);
    }

    pub fn note_toggle_mark(&mut self, mark: Mark, tx: &mut Tx) {
        self.note.sync_fonts();
        self.note.edit.toggle_mark(mark);
        self.note_changed();
        Self::note_refocus(tx);
    }

    pub fn note_set_link(&mut self, url: Option<&str>, tx: &mut Tx) {
        self.note.sync_fonts();
        self.note.edit.set_link(url);
        self.note_changed();
        Self::note_refocus(tx);
    }

    pub fn note_set_color(&mut self, color: Option<&str>, tx: &mut Tx) {
        self.note.sync_fonts();
        self.note.edit.set_color(color);
        self.note.menu = NoteMenu::None;
        self.note_changed();
        Self::note_refocus(tx);
    }

    pub fn note_set_block(&mut self, block: Block, tx: &mut Tx) {
        self.note.sync_fonts();
        if block == Block::Rule {
            self.note.edit.insert_rule();
        } else if self.note.edit.current_block() == block && block != Block::Paragraph {
            self.note.edit.set_block(Block::Paragraph);
        } else {
            self.note.edit.set_block(block);
        }
        self.note.menu = NoteMenu::None;
        self.note_changed();
        Self::note_refocus(tx);
    }

    pub fn note_indent(&mut self, out: bool, tx: &mut Tx) {
        self.note.sync_fonts();
        if out {
            self.note.edit.outdent_list();
        } else {
            self.note.edit.indent_list();
        }
        self.note_changed();
        Self::note_refocus(tx);
    }

    /// Sets the font family (`Some(None)`: the note's default) and/or size over the selection,
    /// or arms it for the next text typed at the caret.
    pub fn note_set_font(&mut self, family: Option<Option<String>>, size: Option<Option<f32>>, tx: &mut Tx) {
        self.note.sync_fonts();
        let sel = self.note.selection();
        if sel.is_empty() {
            let at = sel.start;
            let mut p = match self.note.pending_font.take() {
                Some(p) if p.at == at => p,
                _ => PendingFont { at, family: None, size: None },
            };
            if family.is_some() {
                p.family = family;
            }
            if size.is_some() {
                p.size = size;
            }
            self.note.pending_font = Some(p);
        } else {
            note::apply_font(&mut self.note.fonts, sel, family, size);
            self.note_changed();
        }
        self.note.menu = NoteMenu::None;
        Self::note_refocus(tx);
    }

    /// Grows or shrinks the selection's (or caret's) size by one step.
    pub fn note_step_size(&mut self, up: bool, tx: &mut Tx) {
        const STEPS: [f32; 16] = [8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 40.0, 48.0];
        let base = self.workbook.active().note.as_ref().map_or(15.0, |n| n.style.size);
        let cur = self.note.caret_font().1.unwrap_or(base);
        let next = if up {
            STEPS.iter().copied().find(|&s| s > cur + 0.01).unwrap_or(72.0)
        } else {
            STEPS.iter().rev().copied().find(|&s| s < cur - 0.01).unwrap_or(7.0)
        };
        let size = if (next - base).abs() < 0.01 { None } else { Some(next) };
        self.note_set_font(None, Some(size), tx);
    }

    /// Clears all inline formatting and fonts in the selection.
    pub fn note_clear_formatting(&mut self, tx: &mut Tx) {
        self.note.sync_fonts();
        let sel = self.note.selection();
        if sel.is_empty() {
            self.note.edit.clear_typing_style();
            self.note.pending_font = None;
        } else {
            for m in [Mark::Bold, Mark::Italic, Mark::Underline, Mark::Strike, Mark::Code] {
                self.note.edit.remove_mark(&m);
            }
            self.note.edit.set_color(None);
            self.note.edit.set_link(None);
            note::apply_font(&mut self.note.fonts, sel, Some(None), Some(None));
            self.note_changed();
        }
        Self::note_refocus(tx);
    }

    /// Whole-note typography.
    pub fn note_style_mut(&mut self) -> Option<&mut note::NoteStyle> {
        let id = self.note.sheet_id?;
        self.workbook.sheets.iter_mut().find(|s| s.id == id)?.note.as_mut().map(|n| &mut n.style)
    }

    pub fn note_update_style(&mut self, f: impl FnOnce(&mut note::NoteStyle)) {
        if let Some(style) = self.note_style_mut() {
            f(style);
            self.persist();
        }
    }

    // ── Images ──

    /// Embeds image bytes in the note and inserts it at the caret. Returns false when the
    /// bytes aren't an image the note can show.
    pub fn note_insert_image(&mut self, bytes: &[u8]) -> bool {
        let Some((mime, size)) = note::sniff_image(bytes) else { return false };
        let Some(id) = self.note.sheet_id else { return false };
        let Some(n) = self.workbook.sheets.iter_mut().find(|s| s.id == id).and_then(|s| s.note.as_mut()) else { return false };
        let img_id = n.add_image(bytes, mime, size);
        self.note.sync_fonts();
        self.note.edit.undo_group(|e| {
            e.insert_pill(format!("{IMG_PREFIX}{img_id}"), IMG_LABEL);
        });
        self.note.sync_fonts();
        // Commit now so the image's bytes and its reference are saved together.
        self.note_commit();
        true
    }

    /// The field's paste hook: images (and image files) become inline images; anything else
    /// pastes as usual.
    pub fn note_paste(&mut self, content: &ClipboardContent) -> bool {
        if let Some(img) = content.image() {
            return self.note_insert_image(img.png());
        }
        let files: Vec<std::path::PathBuf> = content.files().iter().filter(|p| note::is_image_path(p)).cloned().collect();
        if files.is_empty() {
            return false;
        }
        let mut any = false;
        for f in files {
            if let Ok(bytes) = std::fs::read(&f) {
                any |= self.note_insert_image(&bytes);
            }
        }
        any
    }

    pub fn note_pick_image(&mut self, tx: &mut Tx) {
        let picked = crate::platform::pick_file("Insert image", &[("Images", &["png", "jpg", "jpeg", "gif", "webp"])]);
        match picked {
            Ok(Some(path)) => match std::fs::read(&path) {
                Ok(bytes) => {
                    if !self.note_insert_image(&bytes) {
                        self.note.status = Some("That file isn't a PNG, JPEG, GIF or WebP image".into());
                    }
                }
                Err(e) => self.note.status = Some(format!("Couldn't read the image: {e}")),
            },
            Ok(None) => {}
            Err(e) => self.note.status = Some(e),
        }
        Self::note_refocus(tx);
    }

    /// Sets the shown width of the selected images (`None`: natural size).
    pub fn note_set_image_width(&mut self, width: Option<f32>, tx: &mut Tx) {
        let ids = self.note.selected_images();
        if ids.is_empty() {
            return;
        }
        if let Some(id) = self.note.sheet_id {
            if let Some(n) = self.workbook.sheets.iter_mut().find(|s| s.id == id).and_then(|s| s.note.as_mut()) {
                for i in ids {
                    if let Some(img) = n.images.get_mut(&i) {
                        img.width_pt = width;
                    }
                }
                self.persist();
            }
        }
        Self::note_refocus(tx);
    }

    // ── Source mode, import and export ──

    pub fn note_toggle_source(&mut self, tx: &mut Tx) {
        self.note.menu = NoteMenu::None;
        if self.note.source.is_some() {
            self.note_commit();
            self.note.source = None;
            self.note_reload();
            Self::note_refocus(tx);
        } else {
            self.note_commit();
            let md = self.workbook.active().note.as_ref().map(|n| n.markdown.clone()).unwrap_or_default();
            let mut src = TextEdit::new(md);
            src.focused = true;
            self.note.source = Some(src);
            tx.focus("note-source", false);
        }
    }

    pub fn note_copy_markdown(&mut self, tx: &mut Tx) {
        self.note_commit();
        let md = self.workbook.active().note.as_ref().map(|n| n.markdown.clone()).unwrap_or_default();
        tx.copy(md);
        self.note.menu = NoteMenu::None;
        self.note.status = Some("Markdown copied".into());
    }

    pub fn note_export(&mut self) {
        self.note_commit();
        self.note.menu = NoteMenu::None;
        let sheet = self.workbook.active();
        let Some(n) = sheet.note.clone() else { return };
        let Ok(Some(dir)) = crate::platform::pick_folder("Export note to folder") else { return };
        let stem: String = sheet.title.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' }).collect();
        let stem = if stem.trim().is_empty() { "Note".to_string() } else { stem.trim().to_string() };
        let assets = format!("{stem} images");
        let (md, files) = note::export_markdown(&n, &assets);
        let result = (|| -> std::io::Result<std::path::PathBuf> {
            if !files.is_empty() {
                std::fs::create_dir_all(dir.join(&assets))?;
                for (name, bytes) in &files {
                    std::fs::write(dir.join(&assets).join(name), bytes)?;
                }
            }
            let path = dir.join(format!("{stem}.md"));
            std::fs::write(&path, md)?;
            Ok(path)
        })();
        self.note.status = Some(match result {
            Ok(p) => format!("Exported to {}", p.display()),
            Err(e) => format!("Export failed: {e}"),
        });
    }

    pub fn note_import(&mut self) {
        self.note.menu = NoteMenu::None;
        let Ok(Some(path)) = crate::platform::pick_file("Import Markdown", &[("Markdown", &["md", "markdown", "txt"])]) else { return };
        let Ok(src) = std::fs::read_to_string(&path) else {
            self.note.status = Some("Couldn't read that file".into());
            return;
        };
        let base = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let note = note::import_markdown(&src, &base);
        self.new_note();
        let title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Imported Note".into());
        let sheet = self.workbook.active_mut();
        sheet.title = title;
        sheet.note = Some(note);
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn note_insert_barcode(&mut self, kind: crate::barcode::BarcodeKind, value: &str, tx: &mut Tx) {
        let fence = match kind {
            crate::barcode::BarcodeKind::Code39 => "barcode-39",
            crate::barcode::BarcodeKind::Code128 => "barcode-128",
            crate::barcode::BarcodeKind::QrCode => "qr",
            crate::barcode::BarcodeKind::Ean13 => "ean-13",
            crate::barcode::BarcodeKind::UpcA => "upc-a",
            crate::barcode::BarcodeKind::Itf14 => "itf-14",
            crate::barcode::BarcodeKind::Codabar => "codabar",
            crate::barcode::BarcodeKind::DataMatrix => "datamatrix",
            crate::barcode::BarcodeKind::Pdf417 => "pdf417",
            crate::barcode::BarcodeKind::Aztec => "aztec",
        };
        let snippet = format!("\n```{fence}\n{value}\n```\n");
        if let Some(src) = &mut self.note.source {
            src.text.push_str(&snippet);
            self.note_changed();
            tx.focus("note-source", false);
        } else {
            self.note.sync_fonts();
            self.note.edit.text.push_str(&snippet);
            self.note.edit.set_block(Block::Paragraph);
            self.note_changed();
            Self::note_refocus(tx);
        }
        self.status_toast = Some(format!("Inserted {} Markdown block", kind.label()));
    }

    pub fn note_insert_snippet(&mut self, snippet: &str, label: &str, tx: &mut Tx) {
        if let Some(src) = &mut self.note.source {
            src.text.push_str(snippet);
            self.note_changed();
            tx.focus("note-source", false);
        } else {
            self.note.sync_fonts();
            self.note.edit.text.push_str(snippet);
            self.note.edit.set_block(Block::Paragraph);
            self.note_changed();
            Self::note_refocus(tx);
        }
        self.status_toast = Some(format!("Inserted {label}"));
    }

    pub fn note_export_html(&mut self) {
        self.note_commit();
        let sheet = self.workbook.active();
        let Some(note) = sheet.note.as_ref() else { return };
        let title = sheet.title.clone();
        let md = note.markdown.clone();
        let esc = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
        };
        let mut body = String::new();
        let mut lines = md.lines();
        while let Some(line) = lines.next() {
            if let Some(fence) = line.trim().strip_prefix("```") {
                let tag = fence.trim().to_ascii_lowercase();
                let mut block = Vec::new();
                for next in lines.by_ref() {
                    if next.trim() == "```" {
                        break;
                    }
                    block.push(next);
                }
                let content = block.join("\n");
                let bc_kind = match tag.as_str() {
                    "barcode-39" => Some(crate::barcode::BarcodeKind::Code39),
                    "barcode-128" => Some(crate::barcode::BarcodeKind::Code128),
                    "qr" => Some(crate::barcode::BarcodeKind::QrCode),
                    "ean-13" => Some(crate::barcode::BarcodeKind::Ean13),
                    "upc-a" => Some(crate::barcode::BarcodeKind::UpcA),
                    "itf-14" => Some(crate::barcode::BarcodeKind::Itf14),
                    "codabar" => Some(crate::barcode::BarcodeKind::Codabar),
                    "datamatrix" => Some(crate::barcode::BarcodeKind::DataMatrix),
                    "pdf417" => Some(crate::barcode::BarcodeKind::Pdf417),
                    "aztec" => Some(crate::barcode::BarcodeKind::Aztec),
                    _ => None,
                };
                if let Some(kind) = bc_kind {
                    let size = if matches!(kind, crate::barcode::BarcodeKind::QrCode | crate::barcode::BarcodeKind::DataMatrix | crate::barcode::BarcodeKind::Aztec) { 128 } else { 48 };
                    let svg = crate::barcode::barcode_svg(kind, content.trim(), size)
                        .unwrap_or_else(|e| format!(r#"<p style="color:#b00">{}</p>"#, esc(&e)));
                    body.push_str(&format!(r#"<div class="bc">{svg}</div>"#));
                } else {
                    body.push_str(&format!("<pre><code>{}</code></pre>", esc(&content)));
                }
            } else if let Some(h) = line.strip_prefix("### ") {
                body.push_str(&format!("<h3>{}</h3>", esc(h)));
            } else if let Some(h) = line.strip_prefix("## ") {
                body.push_str(&format!("<h2>{}</h2>", esc(h)));
            } else if let Some(h) = line.strip_prefix("# ") {
                body.push_str(&format!("<h1>{}</h1>", esc(h)));
            } else if let Some(t) = line.strip_prefix("- [x] ").or_else(|| line.strip_prefix("- [X] ")) {
                body.push_str(&format!(r#"<p><input type="checkbox" checked disabled> {}</p>"#, esc(t)));
            } else if let Some(t) = line.strip_prefix("- [ ] ") {
                body.push_str(&format!(r#"<p><input type="checkbox" disabled> {}</p>"#, esc(t)));
            } else if !line.trim().is_empty() {
                body.push_str(&format!("<p>{}</p>", esc(line)));
            }
        }
        let html = format!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{}</title><style>body{{max-width:760px;margin:40px auto;padding:0 20px;font-family:system-ui,sans-serif;line-height:1.6;color:#18201b}}pre{{background:#f2f5f3;padding:12px;border-radius:8px;overflow:auto}}.bc{{margin:14px 0;padding:10px;border:1px solid #d5ddd8;border-radius:8px;display:inline-block;background:#fff}}</style></head><body><h1>{}</h1>{body}</body></html>"#,
            esc(&title),
            esc(&title)
        );
        let fname = format!("{}.html", title.replace(' ', "-").to_lowercase());
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Note HTML to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, html) {
            Ok(()) => self.status_toast = Some(format!("Exported note HTML to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }

    pub fn note_word_count(&self) -> (usize, usize) {
        let t = &self.note.edit.text;
        let words = t.split_whitespace().filter(|w| *w != IMG_LABEL).count();
        let chars = t.chars().filter(|c| *c != '\n' && c.to_string() != IMG_LABEL).count();
        (words, chars)
    }
}
