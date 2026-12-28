//! Slide deck (presentation) editor view, ribbon, and full-screen presenter overlay.

use super::*;
use crate::deck::{DeckTheme, SlideLayout};

const DECK_RIBBON_H: f32 = 86.0;

pub(super) fn deck_pane(s: &AppState) -> El {
    let mut pane = col()
        .key("main-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(c_canvas_bg())
        .child(qat_bar(s))
        .child(ribbon_tab_bar(s));

    if s.ribbon_mode != RibbonMode::Hidden {
        if s.active_tab_id == "file" {
            pane = pane.child(ribbon_full_body(s));
        } else {
            pane = pane.child(deck_ribbon(s));
        }
    }

    let Some(deck) = s.workbook.active().deck.as_ref() else {
        return pane;
    };

    let (bg_hex, title_hex, body_hex, accent_hex) = deck.theme.palette();
    let slide_bg = Color::srgb(bg_hex);
    let slide_title = Color::srgb(title_hex);
    let slide_body = Color::srgb(body_hex);
    let slide_accent = Color::srgb(accent_hex);
    let active_idx = deck.active_slide.min(deck.slides.len().saturating_sub(1));
    let total = deck.slides.len();
    let active_layout = deck.slides.get(active_idx).map(|sl| sl.layout).unwrap_or_default();

    // Left slide thumbnail rail
    let mut thumbs = col().w_full().gap(8.0);
    for (i, sl) in deck.slides.iter().enumerate() {
        let selected = i == active_idx;
        let thumb_title = if sl.title.trim().is_empty() { "Untitled slide" } else { sl.title.trim() };
        thumbs = thumbs.child(
            row()
                .key(format!("deck-thumb-{i}"))
                .w_full()
                .gap(6.0)
                .items_start()
                .on_press(move |s: &mut AppState| s.deck_select_slide(i))
                .child(
                    text(format!("{}", i + 1))
                        .w(18.0)
                        .font(ui_style(10.8, 600.0, false, true))
                        .color(if selected { c_accent_text() } else { c_text_muted() }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .h(78.0)
                        .padding(8.0)
                        .gap(4.0)
                        .radius(7.0)
                        .fill(slide_bg)
                        .border(if selected { 2.0 } else { 1.0 }, if selected { slide_accent } else { c_border() })
                        .child(
                            text(thumb_title.to_string())
                                .font(ui_style(10.2, 650.0, false, false))
                                .color(slide_title)
                                .truncate(),
                        )
                        .child(
                            text(sl.body.lines().next().unwrap_or("").to_string())
                                .font(ui_style(8.6, 400.0, false, false))
                                .color(slide_body)
                                .truncate(),
                        ),
                ),
        );
    }

    let thumb_rail = col()
        .key("deck-thumb-rail")
        .w(188.0)
        .h_full()
        .padding(10.0)
        .gap(8.0)
        .fill(c_ribbon_bg())
        .border_sides([0.0, 1.0, 0.0, 0.0], c_border())
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    text("SLIDES")
                        .font(ui_style(10.2, 700.0, false, false))
                        .color(c_text_muted()),
                )
                .child(
                    el()
                        .key("deck-rail-add")
                        .h(22.0)
                        .px(7.0)
                        .center()
                        .radius(5.0)
                        .fill(c_accent_pill())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.deck_add_slide(SlideLayout::TitleAndBullets))
                        .child(
                            text("+ Slide")
                                .font(ui_style(10.5, 600.0, false, false))
                                .color(c_accent_text()),
                        ),
                ),
        )
        .child(thumbs.scroll(ScrollSpec::default()).grow(1.0).w_full().min_h(0.0));

    // Main slide editor canvas
    let slide_card = col()
        .key("deck-slide-canvas")
        .w_full()
        .max_w(820.0)
        .min_h(400.0)
        .padding(36.0)
        .gap(18.0)
        .radius(14.0)
        .fill(slide_bg)
        .border(1.0, c_border())
        .child(el().w(48.0).h(4.0).radius(2.0).fill(slide_accent))
        .child(
            text_input(
                &s.deck.title_edit,
                ui_style(
                    if active_layout == SlideLayout::Title { 32.0 } else { 24.0 },
                    700.0,
                    false,
                    false,
                ),
            )
            .key("deck-title-input")
            .single_line()
            .w_full()
            .color(slide_title)
            .placeholder("Slide title", slide_body)
            .label("Slide title")
            .on_edit(|s: &mut AppState| {
                s.deck_mark_dirty();
                &mut s.deck.title_edit
            }),
        )
        .child(
            text_input(
                &s.deck.body_edit,
                ui_style(
                    if active_layout == SlideLayout::Title { 18.0 } else { 15.5 },
                    400.0,
                    false,
                    false,
                ),
            )
            .key("deck-body-input")
            .w_full()
            .grow(1.0)
            .min_h(220.0)
            .color(slide_body)
            .placeholder(
                match active_layout {
                    SlideLayout::Title => "Subtitle or presenter",
                    SlideLayout::TwoColumn => "Left column text\n---\nRight column text",
                    SlideLayout::Blank => "Optional slide text",
                    SlideLayout::TitleAndBullets => "• First point\n• Second point\n• Third point",
                },
                slide_body,
            )
            .label("Slide body")
            .on_edit(|s: &mut AppState| {
                s.deck_mark_dirty();
                &mut s.deck.body_edit
            }),
        );

    let mut stage = col()
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .padding(24.0)
        .center()
        .fill(c_canvas_bg())
        .child(slide_card);

    if let Some(img_path) = s
        .workbook
        .active()
        .deck
        .as_ref()
        .and_then(|d| d.active())
        .and_then(|sl| sl.image_path.as_deref())
    {
        let fname = std::path::Path::new(img_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(img_path);
        stage = stage.child(
            row()
                .key("deck-slide-image-badge")
                .mt(8.0)
                .px(10.0)
                .h(24.0)
                .gap(6.0)
                .items_center()
                .radius(6.0)
                .fill(c_accent_pill())
                .child(
                    text(format!("Attached image: {fname}"))
                        .font(ui_style(11.0, 600.0, false, false))
                        .color(c_accent_text()),
                ),
        );
    }

    if s.deck.show_notes {
        stage = stage.child(
            col()
                .key("deck-speaker-notes")
                .w_full()
                .max_w(820.0)
                .h(112.0)
                .mt(12.0)
                .padding(10.0)
                .gap(4.0)
                .radius(8.0)
                .fill(c_ribbon_bg())
                .border(1.0, c_border())
                .child(
                    text("SPEAKER NOTES")
                        .font(ui_style(10.0, 700.0, false, false))
                        .color(c_text_muted()),
                )
                .child(
                    text_input(&s.deck.notes_edit, ui_style(12.2, 400.0, false, false))
                        .key("deck-notes-input")
                        .w_full()
                        .grow(1.0)
                        .color(c_text_primary())
                        .placeholder("Presenter notes (not shown on slide)…", c_text_muted())
                        .label("Speaker notes")
                        .on_edit(|s: &mut AppState| {
                            s.deck_mark_dirty();
                            &mut s.deck.notes_edit
                        }),
                ),
        );
    }

    let workspace = row()
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(thumb_rail)
        .child(stage);

    let status_bar = row()
        .key("deck-status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            text(format!(
                "Slide {} of {}  ·  {}  ·  {}",
                active_idx + 1,
                total,
                active_layout.label(),
                deck.theme.label()
            ))
            .font(ui_style(11.0, 500.0, false, false))
            .color(c_chrome_text()),
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    el()
                        .key("deck-status-notes")
                        .h(19.0)
                        .px(8.0)
                        .center()
                        .radius(4.0)
                        .fill(if s.deck.show_notes { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(c_chrome_hover())
                        .on_press(|s: &mut AppState| s.deck_toggle_notes())
                        .child(
                            text("Notes")
                                .font(ui_style(10.8, 500.0, false, false))
                                .color(if s.deck.show_notes { c_accent_text() } else { c_chrome_text() }),
                        ),
                )
                .child(
                    el()
                        .key("deck-status-present")
                        .h(19.0)
                        .px(9.0)
                        .center()
                        .radius(4.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| s.deck_start_present())
                        .child(
                            text("Present")
                                .font(ui_style(10.8, 650.0, false, false))
                                .color(c_canvas_bg()),
                        ),
                ),
        );

    pane.child(workspace).child(status_bar)
}

fn deck_ribbon(s: &AppState) -> El {
    let Some(deck) = s.workbook.active().deck.as_ref() else {
        return el();
    };
    let active_layout = deck.active().map(|sl| sl.layout).unwrap_or_default();
    let active_theme = deck.theme;

    let mut layout_btns = row().gap(4.0).items_center();
    for layout in SlideLayout::ALL {
        let l = *layout;
        let active = active_layout == l;
        layout_btns = layout_btns.child(
            el()
                .key(format!("rb-deck-layout-{}", l.label()))
                .h(26.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
                .border(1.0, if active { c_accent() } else { c_border() })
                .hover(c_accent_pill())
                .on_press(move |s: &mut AppState| s.deck_set_layout(l))
                .child(
                    text(l.label())
                        .font(ui_style(11.0, if active { 650.0 } else { 500.0 }, false, false))
                        .color(if active { c_accent_text() } else { c_text_primary() }),
                ),
        );
    }

    let mut theme_swatches = row().gap(6.0).items_center();
    for theme in DeckTheme::ALL {
        let t = *theme;
        let active = active_theme == t;
        theme_swatches = theme_swatches.child(
            el()
                .key(format!("rb-deck-theme-{}", t.label()))
                .size(22.0, 22.0)
                .radius(11.0)
                .fill(Color::srgb(t.swatch()))
                .border(if active { 2.5 } else { 1.0 }, if active { c_accent() } else { c_border() })
                .help(t.label())
                .on_press(move |s: &mut AppState| s.deck_set_theme(t)),
        );
    }

    row()
        .key("deck-ribbon")
        .w_full()
        .h(DECK_RIBBON_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "Slides",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-deck-new", &icons::COMPOSE, "New Slide", false)
                        .on_press(|s: &mut AppState| s.deck_add_slide(SlideLayout::TitleAndBullets)),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-deck-dup", &icons::COPY, "Duplicate", false)
                                .on_press(|s: &mut AppState| s.deck_duplicate_slide()),
                        )
                        .child(
                            ribbon_small_btn("rb-deck-del", &icons::TRASH, "Delete", false)
                                .on_press(|s: &mut AppState| s.deck_delete_slide()),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-deck-up", &icons::CHEVRON_UP, "Move Up", false)
                                .on_press(|s: &mut AppState| s.deck_move_slide(-1)),
                        )
                        .child(
                            ribbon_small_btn("rb-deck-down", &icons::CHEVRON_DOWN, "Move Down", false)
                                .on_press(|s: &mut AppState| s.deck_move_slide(1)),
                        ),
                ),
        ))
        .child(ribbon_group("Layout", layout_btns))
        .child(ribbon_group("Theme", theme_swatches))
        .child(ribbon_group(
            "Show",
            row()
                .gap(6.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-deck-notes", &icons::DOC_TEXT, "Notes", s.deck.show_notes)
                        .on_press(|s: &mut AppState| s.deck_toggle_notes()),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-deck-img", &icons::COMPOSE, "Attach Image", false)
                                .on_press(|s: &mut AppState| s.deck_attach_image()),
                        )
                        .child(
                            ribbon_small_btn("rb-deck-img-clr", &icons::TRASH, "Clear Image", false)
                                .on_press(|s: &mut AppState| s.deck_clear_image()),
                        ),
                )
                .child(
                    ribbon_large_btn("rb-deck-export", &icons::DOWNLOAD, "Export HTML", false)
                        .on_press(|s: &mut AppState| s.deck_export_html()),
                )
                .child(
                    ribbon_large_btn("rb-deck-present", &icons::PLAY, "Full Screen", false)
                        .on_press(|s: &mut AppState| s.deck_start_present()),
                ),
        ))
}

pub(super) fn deck_present_overlay(s: &AppState) -> El {
    let Some(deck) = s.workbook.active().deck.as_ref() else {
        return el();
    };
    let (bg_hex, title_hex, body_hex, accent_hex) = deck.theme.palette();
    let slide_bg = Color::srgb(bg_hex);
    let slide_title = Color::srgb(title_hex);
    let slide_body = Color::srgb(body_hex);
    let slide_accent = Color::srgb(accent_hex);
    let idx = deck.active_slide.min(deck.slides.len().saturating_sub(1));
    let total = deck.slides.len();
    let Some(slide) = deck.slides.get(idx) else {
        return el();
    };

    let body_view = if slide.layout == SlideLayout::TwoColumn && slide.body.contains("---") {
        let mut split = slide.body.splitn(2, "---");
        let left = split.next().unwrap_or("").trim().to_string();
        let right = split.next().unwrap_or("").trim().to_string();
        row()
            .w_full()
            .gap(40.0)
            .child(
                text(left)
                    .grow(1.0)
                    .font(ui_style(22.0, 400.0, false, false))
                    .color(slide_body),
            )
            .child(
                text(right)
                    .grow(1.0)
                    .font(ui_style(22.0, 400.0, false, false))
                    .color(slide_body),
            )
    } else {
        row().w_full().child(
            text(slide.body.clone())
                .w_full()
                .font(ui_style(
                    if slide.layout == SlideLayout::Title { 26.0 } else { 22.0 },
                    400.0,
                    false,
                    false,
                ))
                .color(slide_body),
        )
    };

    let mut content = col()
        .grow(1.0)
        .w_full()
        .max_w(1080.0)
        .gap(26.0)
        .justify_center()
        .child(
            text(slide.title.clone())
                .font(ui_style(
                    if slide.layout == SlideLayout::Title { 52.0 } else { 38.0 },
                    750.0,
                    false,
                    false,
                ))
                .color(slide_title),
        )
        .child(body_view);

    if let Some(img_path) = slide.image_path.as_deref() {
        let fname = std::path::Path::new(img_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(img_path);
        content = content.child(
            row()
                .px(12.0)
                .py(6.0)
                .radius(6.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .child(
                    text(format!("Image: {fname}"))
                        .font(ui_style(13.0, 500.0, false, false))
                        .color(slide_accent),
                ),
        );
    }

    col()
        .key("deck-present-overlay")
        .w_full()
        .h_full()
        .padding(56.0)
        .justify_between()
        .fill(slide_bg)
        .child(el().w(72.0).h(5.0).radius(2.5).fill(slide_accent))
        .child(content)
        .child(
            col()
                .w_full()
                .gap(10.0)
                .child(if s.deck.show_notes && !slide.notes.trim().is_empty() {
                    text(format!("Notes: {}", slide.notes.trim()))
                        .font(ui_style(12.5, 400.0, false, false))
                        .color(slide_body)
                } else {
                    el()
                })
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            text(format!("{} / {}", idx + 1, total))
                                .font(ui_style(13.0, 500.0, false, true))
                                .color(slide_body),
                        )
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            el()
                                .key("present-prev")
                                .h(30.0)
                                .px(14.0)
                                .center()
                                .radius(6.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
                                .on_press(|s: &mut AppState| s.deck_prev_slide())
                                .child(
                                    text("Prev")
                                        .font(ui_style(12.5, 600.0, false, false))
                                        .color(slide_title),
                                ),
                        )
                        .child(
                            el()
                                .key("present-next")
                                .h(30.0)
                                .px(14.0)
                                .center()
                                .radius(6.0)
                                .fill(slide_accent)
                                .on_press(|s: &mut AppState| s.deck_next_slide())
                                .child(
                                    text("Next")
                                        .font(ui_style(12.5, 650.0, false, false))
                                        .color(slide_bg),
                                ),
                        )
                        .child(
                            el()
                                .key("present-exit")
                                .h(30.0)
                                .px(14.0)
                                .center()
                                .radius(6.0)
                                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
                                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
                                .on_press(|s: &mut AppState| s.deck_stop_present())
                                .child(
                                    text("Exit (Esc)")
                                        .font(ui_style(12.5, 600.0, false, false))
                                        .color(slide_title),
                                ),
                        ),
                ),
                ),
        )
}
