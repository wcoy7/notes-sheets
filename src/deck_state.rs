//! Editing session and `AppState` methods for slide deck presentations.

use crate::deck::{DeckTheme, SlideDeck, SlideLayout};
use crate::state::AppState;
use rune::TextEdit;
use std::time::{Duration, Instant};

const AUTOSAVE_DELAY: Duration = Duration::from_millis(600);

pub struct DeckSession {
    pub loaded_sheet_id: Option<u64>,
    pub loaded_slide_idx: usize,
    pub title_edit: TextEdit,
    pub body_edit: TextEdit,
    pub notes_edit: TextEdit,
    pub presenting: bool,
    pub show_notes: bool,
    pub dirty_since: Option<Instant>,
}

impl Default for DeckSession {
    fn default() -> Self {
        Self {
            loaded_sheet_id: None,
            loaded_slide_idx: 0,
            title_edit: TextEdit::new(""),
            body_edit: TextEdit::new(""),
            notes_edit: TextEdit::new(""),
            presenting: false,
            show_notes: false,
            dirty_since: None,
        }
    }
}

impl AppState {
    pub fn active_is_deck(&self) -> bool {
        self.workbook.active().is_deck()
    }

    pub fn deck_reload(&mut self) {
        let sheet_id = self.workbook.active().id;
        let Some(deck) = self.workbook.active().deck.as_ref() else {
            self.deck.loaded_sheet_id = None;
            self.deck.presenting = false;
            return;
        };
        let idx = deck.active_slide.min(deck.slides.len().saturating_sub(1));
        if let Some(slide) = deck.slides.get(idx) {
            self.deck.title_edit = TextEdit::new(&slide.title);
            self.deck.body_edit = TextEdit::new(&slide.body);
            self.deck.notes_edit = TextEdit::new(&slide.notes);
        }
        self.deck.loaded_sheet_id = Some(sheet_id);
        self.deck.loaded_slide_idx = idx;
        self.deck.dirty_since = None;
    }

    pub fn deck_commit(&mut self) {
        let (Some(loaded_id), idx) = (self.deck.loaded_sheet_id, self.deck.loaded_slide_idx) else {
            return;
        };
        let title = self.deck.title_edit.text.clone();
        let body = self.deck.body_edit.text.clone();
        let notes = self.deck.notes_edit.text.clone();
        if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == loaded_id) {
            if let Some(deck) = sheet.deck.as_mut() {
                if let Some(slide) = deck.slides.get_mut(idx) {
                    if slide.title != title || slide.body != body || slide.notes != notes {
                        slide.title = title;
                        slide.body = body;
                        slide.notes = notes;
                        sheet.time_label = "Just now".into();
                    }
                }
            }
        }
        self.deck.dirty_since = None;
    }

    pub fn deck_attach_image(&mut self) {
        self.deck_commit();
        let Ok(Some(path)) = crate::platform::pick_file(
            "Attach image to slide",
            &[("Images", &["png", "jpg", "jpeg", "webp", "svg"])],
        ) else {
            return;
        };
        let p = path.display().to_string();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            if let Some(slide) = deck.active_mut() {
                slide.image_path = Some(p.clone());
            }
        }
        self.status_toast = Some(format!("Attached image: {p}"));
        self.persist();
    }

    pub fn deck_clear_image(&mut self) {
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            if let Some(slide) = deck.active_mut() {
                slide.image_path = None;
            }
        }
        self.persist();
    }

    pub fn deck_mark_dirty(&mut self) {
        self.deck.dirty_since.get_or_insert_with(Instant::now);
    }

    pub fn deck_poll(&mut self) -> bool {
        if let Some(since) = self.deck.dirty_since {
            if since.elapsed() >= AUTOSAVE_DELAY {
                self.deck_commit();
                self.persist();
                return true;
            }
        }
        false
    }

    pub fn deck_select_slide(&mut self, idx: usize) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            if idx < deck.slides.len() {
                deck.active_slide = idx;
            }
        }
        self.deck_reload();
    }

    pub fn deck_add_slide(&mut self, layout: SlideLayout) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            deck.add_slide(layout);
        }
        self.deck_reload();
        self.persist();
    }

    pub fn deck_duplicate_slide(&mut self) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            deck.duplicate_active();
        }
        self.deck_reload();
        self.persist();
    }

    pub fn deck_delete_slide(&mut self) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            deck.delete_active();
        }
        self.deck_reload();
        self.persist();
    }

    pub fn deck_move_slide(&mut self, delta: isize) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            deck.move_active(delta);
        }
        self.deck_reload();
        self.persist();
    }

    pub fn deck_set_layout(&mut self, layout: SlideLayout) {
        self.deck_commit();
        if let Some(slide) = self.workbook.active_mut().deck.as_mut().and_then(SlideDeck::active_mut) {
            slide.layout = layout;
        }
        self.persist();
    }

    pub fn deck_set_theme(&mut self, theme: DeckTheme) {
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            deck.theme = theme;
        }
        self.persist();
    }

    pub fn deck_toggle_notes(&mut self) {
        self.deck.show_notes = !self.deck.show_notes;
    }

    pub fn deck_start_present(&mut self) {
        self.deck_commit();
        self.deck.presenting = true;
        crate::platform::toggle_os_fullscreen(true);
    }

    pub fn deck_stop_present(&mut self) {
        if self.deck.presenting {
            self.deck.presenting = false;
            crate::platform::toggle_os_fullscreen(false);
        }
    }

    pub fn deck_next_slide(&mut self) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            if deck.active_slide + 1 < deck.slides.len() {
                deck.active_slide += 1;
            }
        }
        self.deck_reload();
    }

    pub fn deck_prev_slide(&mut self) {
        self.deck_commit();
        if let Some(deck) = self.workbook.active_mut().deck.as_mut() {
            if deck.active_slide > 0 {
                deck.active_slide -= 1;
            }
        }
        self.deck_reload();
    }

    pub fn deck_export_html(&mut self) {
        self.deck_commit();
        let Some(deck) = self.workbook.active().deck.as_ref() else { return };
        let title = self.workbook.active().title.clone();
        let (bg, fg, body, accent) = deck.theme.palette();
        let esc = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
        };
        let mut slides_html = String::new();
        for (i, sl) in deck.slides.iter().enumerate() {
            let active = if i == 0 { " active" } else { "" };
            slides_html.push_str(&format!(
                r#"<section class="slide{active}"><div class="bar"></div><h1>{}</h1><pre class="body">{}</pre><footer>{} / {}</footer></section>"#,
                esc(&sl.title),
                esc(&sl.body),
                i + 1,
                deck.slides.len()
            ));
        }
        let html = format!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{}</title><style>body{{margin:0;background:#{bg:06x};color:#{fg:06x};font-family:system-ui,sans-serif}}.slide{{display:none;min-height:100vh;padding:8vh 9vw;box-sizing:border-box;flex-direction:column;justify-content:center;gap:24px}}.slide.active{{display:flex}}.bar{{width:72px;height:5px;border-radius:3px;background:#{accent:06x}}}h1{{margin:0;font-size:clamp(2rem,5vw,3.5rem)}}.body{{margin:0;white-space:pre-wrap;font-family:inherit;font-size:clamp(1.1rem,2.4vw,1.6rem);color:#{body:06x};line-height:1.6}}footer{{position:fixed;right:24px;bottom:20px;color:#{body:06x};font-size:14px}}</style></head><body>{slides_html}<script>const s=[...document.querySelectorAll('.slide')];let i=0;const show=n=>{{s[i].classList.remove('active');i=(n+s.length)%s.length;s[i].classList.add('active')}};addEventListener('keydown',e=>{{if(e.key==='ArrowRight'||e.key===' ')show(i+1);if(e.key==='ArrowLeft')show(i-1)}});addEventListener('click',()=>show(i+1));</script></body></html>"#,
            esc(&title)
        );
        let fname = format!("{}.html", title.replace(' ', "-").to_lowercase());
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Presentation HTML to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, html) {
            Ok(()) => self.status_toast = Some(format!("Exported slideshow to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }
}
