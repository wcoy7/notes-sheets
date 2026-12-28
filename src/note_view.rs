//! The note editor's view: a formatting toolbar, the page, and a status bar.

use super::*;
use crate::note::{IMG_PREFIX, NoteStyle};
use crate::note_state::NoteMenu;
use rune::{Block, InlineImage, Mark, RichStyle, Span, Tx};

const NOTE_TOOLBAR_H: f32 = 40.0;

const SIZES: [f32; 18] = [8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 20.0, 22.0, 24.0, 28.0, 32.0, 36.0, 48.0, 64.0];

const TEXT_COLORS: [(&str, &str); 12] = [
    ("Red", "#e05252"),
    ("Orange", "#e8833a"),
    ("Amber", "#d9a21b"),
    ("Green", "#3fa34d"),
    ("Teal", "#1f9e93"),
    ("Blue", "#3b82f6"),
    ("Indigo", "#5b5bd6"),
    ("Purple", "#9b51e0"),
    ("Pink", "#d6409f"),
    ("Brown", "#8d6e4f"),
    ("Gray", "#7a7f7c"),
    ("Black", "#1b1f1c"),
];

fn note_font_style(style: &NoteStyle) -> TextStyle {
    let family = match &style.family {
        Some(f) => Family::intern(f),
        None => Family::Sans,
    };
    TextStyle {
        size: style.size,
        weight: 400.0,
        family,
        line_height: style.size * style.line_height,
        tracking: 0.0,
        variations: "",
        features: "",
        optical_size: OpticalSize::Auto,
        italic: false,
    }
}

/// A toolbar button: an icon or a short glyph label.
fn tb_btn(key: impl Into<String>, label: &str, help: &'static str, active: bool) -> El {
    el()
        .key(key.into())
        .h(28.0)
        .min_w(28.0)
        .px(6.0)
        .center()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .label(help)
        .help(help)
        .child(
            text(label.to_string())
                .font(ui_style(13.0, 600.0, false, false))
                .color(if active { c_accent_text() } else { c_toolbar_icon() }),
        )
}

fn tb_styled_btn(key: &'static str, label: &str, help: &'static str, active: bool, font: TextStyle) -> El {
    el()
        .key(key)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .label(help)
        .help(help)
        .child(text(label.to_string()).font(font).color(if active { c_accent_text() } else { c_toolbar_icon() }))
}

fn tb_icon(key: &'static str, ic: &'static rune::Icon, help: &'static str, active: bool) -> El {
    el()
        .key(key)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .label(help)
        .help(help)
        .child(icon(ic, 14.0).color(if active { c_accent_text() } else { c_toolbar_icon() }))
}

/// A dropdown-looking toolbar field.
fn tb_dropdown(key: &'static str, value: String, width: f32, help: &'static str, open: bool) -> El {
    row()
        .key(key)
        .h(28.0)
        .w(width)
        .px(8.0)
        .gap(4.0)
        .items_center()
        .justify_between()
        .radius(6.0)
        .fill(if open { c_accent_pill() } else { c_search_bg() })
        .hover(if open { c_accent_pill() } else { c_hover() })
        .label(help)
        .help(help)
        .child(
            text(value)
                .font(ui_style(12.2, 500.0, false, false))
                .color(c_text_primary())
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .child(icon(&icons::CHEVRON_DOWN, 10.5).color(c_text_muted()))
}

fn tb_sep() -> El {
    el().w(1.0).h(18.0).mx(4.0).fill(c_ribbon_divider())
}

fn toggle_menu(s: &mut AppState, m: NoteMenu) {
    s.note.menu = if s.note.menu == m { NoteMenu::None } else { m };
}

fn block_label(b: Block) -> &'static str {
    match b {
        Block::Heading(1) => "Title",
        Block::Heading(2) => "Heading",
        Block::Heading(3) => "Subheading",
        Block::Heading(_) => "Minor heading",
        Block::Bullet(_) => "Bulleted list",
        Block::Numbered(_) => "Numbered list",
        Block::Quote => "Quote",
        Block::Code => "Code block",
        Block::Rule => "Divider",
        _ => "Body",
    }
}

fn note_toolbar(s: &AppState) -> El {
    let ns = &s.note;
    let marks = ns.edit.active_marks();
    let has = |m: &Mark| marks.iter().any(|x| x.same_kind(m));
    let block = ns.edit.current_block();
    let style = s.workbook.active().note.as_ref().map(|n| n.style.clone()).unwrap_or_default();
    let (fam, size) = ns.caret_font();
    let fam_label = fam.clone().or(style.family.clone()).unwrap_or_else(|| "Default font".into());
    let size_label = trim_pt(size.unwrap_or(style.size));
    let source = ns.source.is_some();
    let menu = ns.menu;

    let mut bar = row()
        .key("note-toolbar")
        .w_full()
        .h(NOTE_TOOLBAR_H)
        .px(10.0)
        .gap(2.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
        .keeps_text_selection()
        .clip_x();

    if source {
        bar = bar
            .child(text("Markdown source").font(ui_style(12.4, 600.0, false, false)).color(c_text_primary()).px(6.0))
            .child(
                text("Edit the Markdown directly; switch back to see it formatted.")
                    .font(ui_style(11.6, 400.0, false, false))
                    .color(c_text_muted())
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            )
            .child(
                tb_btn("note-source-done", "Done", "Back to the formatted editor", true)
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_source(tx)),
            );
        return bar;
    }

    bar = bar
        .child(
            tb_dropdown("note-style-dd", block_label(block).into(), 118.0, "Paragraph style", menu == NoteMenu::Style)
                .on_press(|s: &mut AppState| toggle_menu(s, NoteMenu::Style)),
        )
        .child(el().w(4.0))
        .child(
            tb_dropdown("note-family-dd", fam_label, 150.0, "Font", menu == NoteMenu::Family)
                .on_press(|s: &mut AppState| toggle_menu(s, NoteMenu::Family)),
        )
        .child(el().w(4.0))
        .child(
            tb_dropdown("note-size-dd", size_label, 58.0, "Font size", menu == NoteMenu::Size)
                .on_press(|s: &mut AppState| toggle_menu(s, NoteMenu::Size)),
        )
        .child(
            tb_btn("note-size-down", "A−", "Smaller text (Ctrl+[)", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_step_size(false, tx)),
        )
        .child(
            tb_btn("note-size-up", "A+", "Larger text (Ctrl+])", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_step_size(true, tx)),
        )
        .child(tb_sep())
        .child(
            tb_styled_btn("note-bold", "B", "Bold (Ctrl+B)", has(&Mark::Bold), ui_style(14.0, 800.0, false, false))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Bold, tx)),
        )
        .child(
            tb_styled_btn("note-italic", "I", "Italic (Ctrl+I)", has(&Mark::Italic), ui_style(14.0, 500.0, true, false))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Italic, tx)),
        )
        .child(
            tb_btn("note-underline", "U̲", "Underline (Ctrl+U)", has(&Mark::Underline))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Underline, tx)),
        )
        .child(
            tb_btn("note-strike", "S̶", "Strikethrough", has(&Mark::Strike))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Strike, tx)),
        )
        .child(
            tb_btn("note-code", "</>", "Inline code", has(&Mark::Code))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Code, tx)),
        )
        .child({
            let color = ns.edit.active_color().and_then(|c| rune::color::hex(c)).unwrap_or(c_text_primary());
            el()
                .key("note-color")
                .size(28.0, 28.0)
                .center()
                .radius(6.0)
                .fill(if menu == NoteMenu::Color { c_accent_pill() } else { Color::TRANSPARENT })
                .hover(c_hover())
                .label("Text colour")
                .help("Text colour")
                .on_press(|s: &mut AppState| toggle_menu(s, NoteMenu::Color))
                .child(
                    col()
                        .items_center()
                        .gap(1.0)
                        .child(text("A").font(ui_style(13.0, 700.0, false, false)).color(c_toolbar_icon()))
                        .child(el().w(14.0).h(3.0).radius(1.5).fill(color)),
                )
        })
        .child(
            tb_btn("note-clear", "T̸", "Clear formatting", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_clear_formatting(tx)),
        )
        .child(tb_sep())
        .child(
            tb_btn("note-bullets", "•", "Bulleted list", matches!(block, Block::Bullet(_)))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Bullet(0), tx)),
        )
        .child(
            tb_btn("note-numbers", "1.", "Numbered list", matches!(block, Block::Numbered(_)))
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Numbered(0), tx)),
        )
        .child(
            tb_btn("note-outdent", "⇤", "Decrease indent (Shift+Tab)", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_indent(true, tx)),
        )
        .child(
            tb_btn("note-indent", "⇥", "Increase indent (Tab)", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_indent(false, tx)),
        )
        .child(
            tb_btn("note-quote", "❝", "Quote", block == Block::Quote)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Quote, tx)),
        )
        .child(
            tb_btn("note-codeblock", "{ }", "Code block", block == Block::Code)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Code, tx)),
        )
        .child(
            tb_btn("note-rule", "—", "Divider", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Rule, tx)),
        )
        .child(tb_sep())
        .child(
            tb_btn("note-link", "🔗", "Link the selection to the URL on the clipboard (or remove a link)", ns.edit.active_link().is_some())
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    if s.note.edit.active_link().is_some() {
                        s.note_set_link(None, tx);
                    } else if let Some(url) = crate::platform::clipboard_read().map(|u| u.trim().to_string()).filter(|u| u.contains("://") || u.starts_with("mailto:")) {
                        s.note_set_link(Some(&url), tx);
                    } else {
                        s.note.status = Some("Copy a link (https://…) first, then select text and press Link".into());
                    }
                }),
        )
        .child(
            tb_btn("note-image", "🖼", "Insert image (or paste one with Ctrl+V)", false)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_pick_image(tx)),
        );

    if !ns.selected_images().is_empty() {
        bar = bar.child(tb_sep()).child(text("Image").font(ui_style(11.4, 600.0, false, false)).color(c_text_muted()).px(4.0));
        for (key, label, w) in [("note-img-s", "S", Some(160.0)), ("note-img-m", "M", Some(320.0)), ("note-img-l", "L", Some(520.0)), ("note-img-full", "Fit", None)] {
            bar = bar.child(
                tb_btn(key, label, "Image size", false)
                    .on_press(move |s: &mut AppState, tx: &mut Tx| s.note_set_image_width(w, tx)),
            );
        }
    }

    bar.child(el().grow(1.0))
        .child(
            tb_btn("note-page", "Aa", "Page and default font", menu == NoteMenu::Page)
                .on_press(|s: &mut AppState| toggle_menu(s, NoteMenu::Page)),
        )
        .child(
            tb_icon("note-more", &icons::MORE_CIRCLE, "Markdown, import and export", menu == NoteMenu::More)
                .on_press(|s: &mut AppState| toggle_menu(s, NoteMenu::More)),
        )
}

fn trim_pt(v: f32) -> String {
    let s = format!("{v:.1}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn menu_row(key: impl Into<String>, label: impl Into<String>, active: bool, font: TextStyle) -> El {
    row()
        .key(key.into())
        .w_full()
        .min_h(28.0)
        .px(10.0)
        .py(3.0)
        .items_center()
        .justify_between()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .child(text(label.into()).font(font).color(if active { c_accent_text() } else { c_text_primary() }).truncate().grow(1.0).min_w(0.0))
        .child(if active { el().size(6.0, 6.0).radius(3.0).fill(c_accent()) } else { el().size(6.0, 6.0) })
}

/// The open toolbar menu, positioned under its button.
fn note_menu(s: &AppState) -> Option<El> {
    let ns = &s.note;
    let style = s.workbook.active().note.as_ref().map(|n| n.style.clone()).unwrap_or_default();
    let (fam, size) = ns.caret_font();
    let (x, card) = match ns.menu {
        NoteMenu::None => return None,
        NoteMenu::Style => {
            let cur = ns.edit.current_block();
            let mut m = col().key("note-style-menu").w(220.0).padding(5.0).gap(1.0);
            let base = style.size;
            for (key, label, b, f) in [
                ("ns-body", "Body", Block::Paragraph, ui_style(13.0, 400.0, false, false)),
                ("ns-h1", "Title", Block::Heading(1), ui_style(20.0, 700.0, false, false)),
                ("ns-h2", "Heading", Block::Heading(2), ui_style(17.0, 700.0, false, false)),
                ("ns-h3", "Subheading", Block::Heading(3), ui_style(15.0, 650.0, false, false)),
                ("ns-h4", "Minor heading", Block::Heading(4), ui_style(13.5, 650.0, false, false)),
                ("ns-quote", "Quote", Block::Quote, ui_style(13.0, 400.0, true, false)),
                ("ns-code", "Code block", Block::Code, TextStyle { family: Family::Mono, ..ui_style(12.5, 400.0, false, false) }),
                ("ns-bullet", "Bulleted list", Block::Bullet(0), ui_style(13.0, 400.0, false, false)),
                ("ns-number", "Numbered list", Block::Numbered(0), ui_style(13.0, 400.0, false, false)),
            ] {
                let _ = base;
                let active = cur == b || (cur.is_list() && b.is_list() && std::mem::discriminant(&cur) == std::mem::discriminant(&b));
                m = m.child(menu_row(key, label, active, f).on_press(move |s: &mut AppState, tx: &mut Tx| {
                    if s.note.edit.current_block() == b && b != Block::Paragraph {
                        s.note.menu = NoteMenu::None;
                        tx.focus("note-editor", false);
                    } else {
                        s.note_set_block(b, tx);
                    }
                }));
            }
            (10.0, m)
        }
        NoteMenu::Family => {
            let mut list = col().w_full().gap(1.0);
            let default_name = style.family.clone();
            list = list.child(
                menu_row("nf-default", format!("Default ({})", default_name.clone().unwrap_or_else(|| "app font".into())), fam.is_none(), ui_style(12.5, 500.0, false, false))
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_font(Some(None), None, tx)),
            );
            for (i, f) in ns.font_families().into_iter().enumerate() {
                let active = fam.as_deref() == Some(f.as_str());
                let face = TextStyle { family: Family::intern(&f), ..ui_style(13.0, 400.0, false, false) };
                let name = f.clone();
                list = list.child(
                    menu_row(format!("nf-{i}"), f.clone(), active, face)
                        .on_press(move |s: &mut AppState, tx: &mut Tx| s.note_set_font(Some(Some(name.clone())), None, tx)),
                );
            }
            (136.0, col().key("note-family-menu").w(260.0).h(380.0).padding(5.0).child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)))
        }
        NoteMenu::Size => {
            let cur = size.unwrap_or(style.size);
            let mut list = col().w_full().gap(1.0);
            for sz in SIZES {
                let active = (sz - cur).abs() < 0.01;
                let base = style.size;
                list = list.child(menu_row(format!("nsz-{}", sz as u32), trim_pt(sz), active, ui_style(12.5, 500.0, false, true)).on_press(
                    move |s: &mut AppState, tx: &mut Tx| {
                        let v = if (sz - base).abs() < 0.01 { None } else { Some(sz) };
                        s.note_set_font(None, Some(v), tx)
                    },
                ));
            }
            (290.0, col().key("note-size-menu").w(90.0).h(360.0).padding(5.0).child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)))
        }
        NoteMenu::Color => {
            let active = ns.edit.active_color().map(str::to_string);
            let mut grid = col().gap(6.0);
            for chunk in TEXT_COLORS.chunks(6) {
                let mut r = row().gap(6.0);
                for &(name, code) in chunk {
                    let on = active.as_deref() == Some(code);
                    r = r.child(
                        el()
                            .key(format!("ncol-{name}"))
                            .size(26.0, 26.0)
                            .center()
                            .radius(6.0)
                            .border(if on { 2.0 } else { 1.0 }, if on { c_text_primary() } else { c_border() })
                            .label(name)
                            .help(name)
                            .on_press(move |s: &mut AppState, tx: &mut Tx| s.note_set_color(Some(code), tx))
                            .child(el().size(16.0, 16.0).radius(4.0).fill(rune::color::hex(code).unwrap_or(Color::BLACK))),
                    );
                }
                grid = grid.child(r);
            }
            let custom = row()
                .gap(6.0)
                .items_center()
                .child(text("#").font(ui_style(12.0, 600.0, false, true)).color(c_text_muted()))
                .child(
                    text_input(&ns.color_edit, ui_style(12.0, 400.0, false, true))
                        .key("note-color-hex")
                        .single_line()
                        .w(90.0)
                        .h(24.0)
                        .px(6.0)
                        .radius(5.0)
                        .fill(c_search_bg())
                        .color(c_text_primary())
                        .placeholder("rrggbb", c_text_muted())
                        .label("Custom colour (hex)")
                        .on_edit(|s: &mut AppState| &mut s.note.color_edit)
                        .on_submit(|s: &mut AppState, tx: &mut Tx| {
                            if let Some(c) = crate::note::normalize_color(&s.note.color_edit.text) {
                                s.note_set_color(Some(&c), tx);
                            }
                        }),
                )
                .child(
                    tb_btn("ncol-apply", "Apply", "Apply the custom colour", false).on_press(|s: &mut AppState, tx: &mut Tx| {
                        if let Some(c) = crate::note::normalize_color(&s.note.color_edit.text) {
                            s.note_set_color(Some(&c), tx);
                        }
                    }),
                );
            let m = col()
                .key("note-color-menu")
                .w(210.0)
                .padding(10.0)
                .gap(10.0)
                .child(grid)
                .child(custom)
                .child(
                    menu_row("ncol-auto", "Automatic", active.is_none(), ui_style(12.2, 500.0, false, false))
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_color(None, tx)),
                );
            (430.0, m)
        }
        NoteMenu::Page => {
            let mut m = col().key("note-page-menu").w(270.0).padding(10.0).gap(8.0);
            m = m.child(text("Default font for this note").font(ui_style(11.0, 650.0, false, false)).color(c_text_muted()));
            let mut fams = col().w_full().gap(1.0);
            fams = fams.child(
                menu_row("npf-default", "App font", style.family.is_none(), ui_style(12.5, 500.0, false, false))
                    .on_press(|s: &mut AppState| s.note_update_style(|st| st.family = None)),
            );
            for (i, f) in ns.font_families().into_iter().enumerate() {
                let active = style.family.as_deref() == Some(f.as_str());
                let face = TextStyle { family: Family::intern(&f), ..ui_style(13.0, 400.0, false, false) };
                let name = f.clone();
                fams = fams.child(
                    menu_row(format!("npf-{i}"), f.clone(), active, face)
                        .on_press(move |s: &mut AppState| s.note_update_style(|st| st.family = Some(name.clone()))),
                );
            }
            m = m.child(el().w_full().h(170.0).child(fams.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)));
            let stepper = |key_dn: &'static str, key_up: &'static str, label: String, dn: fn(&mut NoteStyle), up: fn(&mut NoteStyle)| {
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(text(label).font(ui_style(12.2, 500.0, false, false)).color(c_text_primary()))
                    .child(
                        row()
                            .gap(2.0)
                            .child(tb_btn(key_dn, "−", "Less", false).on_press(move |s: &mut AppState| s.note_update_style(dn)))
                            .child(tb_btn(key_up, "+", "More", false).on_press(move |s: &mut AppState| s.note_update_style(up))),
                    )
            };
            m = m
                .child(stepper("npsz-dn", "npsz-up", format!("Size  {} pt", trim_pt(style.size)), |st| st.size = (st.size - 1.0).max(8.0), |st| st.size = (st.size + 1.0).min(40.0)))
                .child(stepper(
                    "nplh-dn",
                    "nplh-up",
                    format!("Line spacing  {:.2}", style.line_height),
                    |st| st.line_height = ((st.line_height - 0.1) * 100.0).round() / 100.0_f32.max(0.0) ,
                    |st| st.line_height = ((st.line_height + 0.1) * 100.0).round() / 100.0,
                ))
                .child(stepper(
                    "npw-dn",
                    "npw-up",
                    format!("Page width  {}", style.page_width.map_or("Full".to_string(), |w| format!("{} pt", w as i32))),
                    |st| st.page_width = Some((st.page_width.unwrap_or(1200.0) - 80.0).max(400.0)),
                    |st| st.page_width = st.page_width.map(|w| w + 80.0).filter(|w| *w <= 1200.0),
                ));
            (WINDOW_W.with(|c| c.get()) - if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 } - 300.0, m)
        }
        NoteMenu::More => {
            let m = col()
                .key("note-more-menu")
                .w(230.0)
                .padding(5.0)
                .gap(1.0)
                .child(menu_row("nm-source", "Edit Markdown source", false, ui_style(12.4, 500.0, false, false)).on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_source(tx)))
                .child(menu_row("nm-copy", "Copy as Markdown", false, ui_style(12.4, 500.0, false, false)).on_press(|s: &mut AppState, tx: &mut Tx| s.note_copy_markdown(tx)))
                .child(menu_row("nm-export", "Export to .md file…", false, ui_style(12.4, 500.0, false, false)).on_press(|s: &mut AppState| s.note_export()))
                .child(menu_row("nm-import", "Import .md file as new note…", false, ui_style(12.4, 500.0, false, false)).on_press(|s: &mut AppState| s.note_import()));
            (WINDOW_W.with(|c| c.get()) - if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 } - 250.0, m)
        }
    };
    let card = card.radius(10.0).fill(c_canvas_bg()).border(1.0, c_popover_border()).keeps_text_selection();
    Some(
        el()
            .key("note-menu-backdrop")
            .w_full()
            .h_full()
            .absolute(0.0, 0.0)
            .keeps_text_selection()
            .on_press(|s: &mut AppState| s.note.menu = NoteMenu::None)
            .child(row().w_full().pt(NOTE_TOOLBAR_H + 2.0).pl(x.max(8.0)).child(card)),
    )
}

/// Spans that draw the note's font runs (size; families go through `span_families`).
fn font_spans(fonts: &[crate::note::FontRun]) -> Vec<Span> {
    fonts
        .iter()
        .filter_map(|f| f.size.map(|sz| Span { size: Some(sz), ..Span::new(f.start, f.end) }))
        .collect()
}

fn note_editor(s: &AppState) -> El {
    let ns = &s.note;
    let Some(n) = s.workbook.active().note.as_ref() else { return el() };
    let style = &n.style;
    let page_w = style.page_width.unwrap_or(f32::MAX);
    let content_w = (WINDOW_W.with(|c| c.get()) - if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 } - 96.0).min(page_w).max(200.0);

    if let Some(src) = &ns.source {
        let field = text_input(src, TextStyle { family: Family::Mono, ..note_font_style(&NoteStyle { family: None, size: 13.5, ..style.clone() }) })
            .key("note-source")
            .w_full()
            .min_h(400.0)
            .color(c_text_primary())
            .return_inserts_newline(true)
            .spans(crate::note::source_spans(&src.text, c_text_muted(), c_accent()))
            .label("Markdown source")
            .on_edit(|s: &mut AppState| s.note.source.as_mut().expect("source mode"));
        return page(field, content_w);
    }

    // Inline images: decoded once, sized to the page.
    let mut imgs: HashMap<String, (rune::Pixels, f32, f32)> = HashMap::new();
    for (_, id) in ns.edit.pills() {
        let Some(img_id) = id.strip_prefix(IMG_PREFIX) else { continue };
        let (Some(img), Some(meta)) = (ns.image(img_id, n), n.images.get(img_id)) else { continue };
        let natural = meta.w.max(1) as f32;
        let w = meta.width_pt.unwrap_or(natural).min(content_w - 8.0).max(16.0);
        let h = w * meta.h.max(1) as f32 / natural;
        imgs.insert(id.to_string(), (img.pixels().clone(), w, h));
    }

    let fonts = ns.live_fonts();
    let families: Vec<(std::ops::Range<usize>, String)> =
        fonts.iter().filter_map(|f| f.family.clone().map(|fam| (f.start..f.end, fam))).collect();
    let mut field = text_input(&ns.edit, note_font_style(style))
        .key("note-editor")
        .w_full()
        .min_h(420.0)
        .color(c_text_primary())
        .placeholder("Start writing… paste images, pick fonts, use the toolbar or Markdown shortcuts", c_text_muted())
        .label("Note")
        .return_inserts_newline(true)
        .indent_with_tab(true)
        .spellcheck(true)
        .rich_style(RichStyle {
            link: c_accent(),
            quote_bar: c_accent(),
            ..RichStyle::default()
        })
        .spans(font_spans(&fonts))
        .pill_inline_image(move |id| imgs.get(id).map(|(px, w, h)| InlineImage::new(px.clone(), *w, *h, 0.0)))
        .on_edit(|s: &mut AppState| s.note_edit_mut())
        .on_input_paste(|s: &mut AppState, content, _tx| s.note_paste(content))
        .on_input_key(|s: &mut AppState, ev, tx| note_key(s, ev, tx))
        .on_focus_change(|s: &mut AppState, focused, _| {
            if !focused {
                s.note_commit();
            }
        });
    if !families.is_empty() {
        field = field.span_families(families);
    }
    page(field, content_w)
}

fn page(field: El, content_w: f32) -> El {
    col()
        .key("note-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .items_center()
        .child(col().w(content_w).pt(28.0).pb(160.0).child(field))
        .scroll(ScrollSpec::default())
}

/// Editor shortcuts the field doesn't have itself.
fn note_key(s: &mut AppState, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    use rune::Key;
    if !ev.mods.cmd {
        return false;
    }
    match &ev.key {
        Key::Command(c) if *c == 'u' => {
            s.note_toggle_mark(Mark::Underline, tx);
            true
        }
        Key::Command(c) if *c == ']' => {
            s.note_step_size(true, tx);
            true
        }
        Key::Command(c) if *c == '[' => {
            s.note_step_size(false, tx);
            true
        }
        Key::Command(c) if *c == 's' => {
            s.save_now();
            true
        }
        Key::Command(c) if *c == 'k' && ev.mods.shift => {
            let url = crate::platform::clipboard_read().map(|u| u.trim().to_string()).filter(|u| u.contains("://"));
            s.note_set_link(url.as_deref(), tx);
            true
        }
        _ => false,
    }
}

fn note_status_bar(s: &AppState) -> El {
    let (words, chars) = s.note_word_count();
    let saving = s.note.dirty_since.is_some();
    let msg = s.note.status.clone().unwrap_or_else(|| if saving { "Editing…".into() } else { "Saved".into() });
    row()
        .key("note-status")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .gap(14.0)
        .items_center()
        .fill(c_status_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(text(msg).font(ui_style(11.2, 500.0, false, false)).color(c_text_muted()).truncate().grow(1.0).min_w(0.0))
        .child(text(format!("{words} words · {chars} characters")).font(ui_style(11.2, 500.0, false, true)).color(c_text_muted()))
        .child(
            tb_btn("note-mode", if s.note.source.is_some() { "Formatted" } else { "Markdown" }, "Switch between formatted and Markdown source", false)
                .h(20.0)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_source(tx)),
        )
}

/// The main pane when the active item is a note.
pub(super) fn note_pane(s: &AppState) -> El {
    let mut pane = col()
        .key("main-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(c_canvas_bg())
        .child(qat_bar(s))
        .child(ribbon_tab_bar(s));
    let mut menu_top = QAT_H + TAB_BAR_H;
    if s.ribbon_mode != RibbonMode::Hidden {
        if s.active_tab_id == "file" {
            pane = pane.child(ribbon_full_body(s));
            menu_top += RIBBON_FULL_H;
        } else {
            pane = pane.child(markdown_ribbon(s));
            menu_top += RIBBON_FULL_H;
        }
    }
    pane = pane
        .child(note_toolbar(s))
        .child(note_editor(s))
        .child(note_status_bar(s));
    if let Some(menu) = note_menu(s) {
        pane = pane.child(el().w_full().h_full().absolute(0.0, menu_top).child(menu));
    }
    pane
}

/// Context-aware Markdown ribbon bar shown when editing a note.
fn markdown_ribbon(s: &AppState) -> El {
    let source = s.note.source.is_some();
    row()
        .key("markdown-ribbon")
        .w_full()
        .h(RIBBON_FULL_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "Headings",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-h1", &icons::DOC_TEXT, "Heading 1", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Heading(1), tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-h2", &icons::DOC_TEXT, "Heading 2", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Heading(2), tx)),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-h3", &icons::DOC_TEXT, "Heading 3", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Heading(3), tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-body", &icons::ALIGN_LEFT, "Body Text", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Paragraph, tx)),
                        ),
                ),
        ))
        .child(ribbon_group(
            "Format",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-bold", &icons::DOC_TEXT, "Bold", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Bold, tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-italic", &icons::COMPOSE, "Italic", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Italic, tx)),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-code", &icons::COMPOSE, "Inline Code", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_mark(Mark::Code, tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-clear", &icons::ERASER, "Clear Style", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_clear_formatting(tx)),
                        ),
                ),
        ))
        .child(ribbon_group(
            "Blocks",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-ul", &icons::ALIGN_LEFT, "Bullet List", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Bullet(0), tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-ol", &icons::ALIGN_LEFT, "Number List", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Numbered(0), tx)),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-quote", &icons::DOC_TEXT, "Quote", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Quote, tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-codeblock", &icons::DOC_TEXT, "Code Block", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_set_block(Block::Code, tx)),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-table", &icons::COMPOSE, "Table", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_snippet(
                                        "\n| Column A | Column B |\n| --- | --- |\n| Value 1 | Value 2 |\n",
                                        "Markdown table",
                                        tx,
                                    );
                                }),
                        )
                        .child(
                            ribbon_small_btn("rb-md-task", &icons::COMPOSE, "Checklist", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_snippet(
                                        "\n- [ ] First task\n- [ ] Second task\n",
                                        "task checklist",
                                        tx,
                                    );
                                }),
                        ),
                )
                .child(
                    ribbon_large_btn("rb-md-img", &icons::UPLOAD, "Image", false)
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.note_pick_image(tx)),
                ),
        ))
        .child(ribbon_group(
            "Markdown",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn(
                        "rb-md-source",
                        &icons::DOC_TEXT,
                        if source { "Rich View" } else { "Source" },
                        source,
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.note_toggle_source(tx)),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-copy", &icons::COPY, "Copy MD", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| s.note_copy_markdown(tx)),
                        )
                        .child(
                            ribbon_small_btn("rb-md-export", &icons::DOWNLOAD, "Export .md", false)
                                .on_press(|s: &mut AppState| s.note_export()),
                        )
                        .child(
                            ribbon_small_btn("rb-md-html", &icons::PRINT, "Export HTML", false)
                                .on_press(|s: &mut AppState| s.note_export_html()),
                        )
                        .child(
                            ribbon_small_btn("rb-md-spell", &icons::DOC_TEXT, "Spell Check", false)
                                .on_press(|s: &mut AppState| s.spell_check_active()),
                        ),
                )
                .child(
                    ribbon_large_btn("rb-md-import", &icons::FOLDER, "Import .md", false)
                        .on_press(|s: &mut AppState| s.note_import()),
                ),
        ))
        .child(ribbon_group(
            "Barcodes",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-bc39", &icons::COMPOSE, "Code 39", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::Code39, "ABC-123", tx);
                                }),
                        )
                        .child(
                            ribbon_small_btn("rb-md-bc128", &icons::COMPOSE, "Code 128", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::Code128, "Omabinder-2026", tx);
                                }),
                        ),
                )
                .child(
                    ribbon_large_btn("rb-md-qr", &icons::SLIDES, "QR Code", false)
                        .on_press(|s: &mut AppState, tx: &mut Tx| {
                            s.note_insert_barcode(crate::barcode::BarcodeKind::QrCode, "https://wcoy7.github.io/omabinder/", tx);
                        }),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-ean", &icons::COMPOSE, "EAN-13", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::Ean13, "400638133393", tx);
                                }),
                        )
                        .child(
                            ribbon_small_btn("rb-md-upc", &icons::COMPOSE, "UPC-A", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::UpcA, "03600029145", tx);
                                }),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-itf", &icons::COMPOSE, "ITF-14", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::Itf14, "1001234567890", tx);
                                }),
                        )
                        .child(
                            ribbon_small_btn("rb-md-cb", &icons::COMPOSE, "Codabar", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::Codabar, "12345-67", tx);
                                }),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-md-dm", &icons::SLIDES, "Data Matrix", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::DataMatrix, "SN-1234", tx);
                                }),
                        )
                        .child(
                            ribbon_small_btn("rb-md-pdf", &icons::SLIDES, "PDF417", false)
                                .on_press(|s: &mut AppState, tx: &mut Tx| {
                                    s.note_insert_barcode(crate::barcode::BarcodeKind::Pdf417, "Omabinder", tx);
                                }),
                        ),
                )
                .child(
                    ribbon_small_btn("rb-md-aztec", &icons::SLIDES, "Aztec", false)
                        .on_press(|s: &mut AppState, tx: &mut Tx| {
                            s.note_insert_barcode(crate::barcode::BarcodeKind::Aztec, "PASS-42", tx);
                        }),
                ),
        ))
}
