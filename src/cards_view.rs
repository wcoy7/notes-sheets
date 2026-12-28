//! Flash Cards editor, context-aware ribbon, and interactive shuffle/flip study view.

use super::*;

const CARDS_RIBBON_H: f32 = 86.0;

pub(super) fn cards_pane(s: &AppState) -> El {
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
            pane = pane.child(cards_ribbon(s));
        }
    }

    let Some(deck) = s.workbook.active().cards.as_ref() else {
        return pane;
    };

    let active_idx = deck.active_card.min(deck.cards.len().saturating_sub(1));
    let total = deck.cards.len();

    let workspace = if s.cards.studying {
        study_stage(s, deck)
    } else {
        edit_workspace(s, deck, active_idx)
    };

    let status_text = if s.cards.studying {
        format!(
            "Study Mode  ·  Card {} of {}  ·  {}  ·  Got it: {}  ·  Again: {}",
            s.cards.study_pos + 1,
            total,
            if s.cards.showing_back { "Back" } else { "Front" },
            s.cards.got_it,
            s.cards.again
        )
    } else {
        format!("Editing Card {} of {}  ·  {} total", active_idx + 1, total, total)
    };

    let status_bar = row()
        .key("cards-status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            text(status_text)
                .font(ui_style(11.0, 500.0, false, false))
                .color(c_chrome_text()),
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    el()
                        .key("cards-status-shuffle")
                        .h(19.0)
                        .px(8.0)
                        .center()
                        .radius(4.0)
                        .hover(c_chrome_hover())
                        .on_press(|s: &mut AppState| s.cards_shuffle())
                        .child(
                            text("Shuffle")
                                .font(ui_style(10.8, 500.0, false, false))
                                .color(c_chrome_text()),
                        ),
                )
                .child(
                    el()
                        .key("cards-status-mode")
                        .h(19.0)
                        .px(9.0)
                        .center()
                        .radius(4.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| {
                            if s.cards.studying {
                                s.cards_stop_study();
                            } else {
                                s.cards_start_study();
                            }
                        })
                        .child(
                            text(if s.cards.studying { "Edit Cards" } else { "Study" })
                                .font(ui_style(10.8, 650.0, false, false))
                                .color(c_canvas_bg()),
                        ),
                ),
        );

    pane.child(workspace).child(status_bar)
}

fn edit_workspace(s: &AppState, deck: &crate::cards::FlashCardDeck, active_idx: usize) -> El {
    let mut list = col().w_full().gap(6.0);
    for (i, card) in deck.cards.iter().enumerate() {
        let selected = i == active_idx;
        let label = if card.front.trim().is_empty() {
            "Empty front"
        } else {
            card.front.trim()
        };
        list = list.child(
            row()
                .key(format!("cards-item-{i}"))
                .w_full()
                .padding(8.0)
                .gap(8.0)
                .items_start()
                .radius(7.0)
                .fill(if selected { c_accent_pill() } else { c_canvas_bg() })
                .border(1.0, if selected { c_accent() } else { c_border() })
                .hover(c_accent_pill())
                .on_press(move |s: &mut AppState| s.cards_select(i))
                .child(
                    text(format!("{}", i + 1))
                        .w(18.0)
                        .font(ui_style(10.8, 650.0, false, true))
                        .color(if selected { c_accent_text() } else { c_text_muted() }),
                )
                .child(
                    text(label.to_string())
                        .grow(1.0)
                        .font(ui_style(11.8, if selected { 600.0 } else { 450.0 }, false, false))
                        .color(c_text_primary())
                        .truncate(),
                ),
        );
    }

    let rail = col()
        .key("cards-list-rail")
        .w(212.0)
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
                    text("FLASH CARDS")
                        .font(ui_style(10.2, 700.0, false, false))
                        .color(c_text_muted()),
                )
                .child(
                    el()
                        .key("cards-rail-add")
                        .h(22.0)
                        .px(7.0)
                        .center()
                        .radius(5.0)
                        .fill(c_accent_pill())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.cards_add())
                        .child(
                            text("+ Card")
                                .font(ui_style(10.5, 600.0, false, false))
                                .color(c_accent_text()),
                        ),
                ),
        )
        .child(list.scroll(ScrollSpec::default()).grow(1.0).w_full().min_h(0.0));

    let editor = col()
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .padding(28.0)
        .gap(18.0)
        .center()
        .fill(c_canvas_bg())
        .child(
            col()
                .w_full()
                .max_w(680.0)
                .gap(16.0)
                .child(
                    col()
                        .key("card-front-editor")
                        .w_full()
                        .min_h(160.0)
                        .padding(20.0)
                        .gap(8.0)
                        .radius(12.0)
                        .fill(c_ribbon_bg())
                        .border(1.5, c_accent())
                        .child(
                            text("FRONT (Question / Prompt)")
                                .font(ui_style(10.6, 700.0, false, false))
                                .color(c_accent_text()),
                        )
                        .child(
                            text_input(&s.cards.front_edit, ui_style(16.5, 500.0, false, false))
                                .key("cards-front-input")
                                .w_full()
                                .grow(1.0)
                                .min_h(96.0)
                                .color(c_text_primary())
                                .placeholder("Enter the front side of the card…", c_text_muted())
                                .label("Flash card front")
                                .on_edit(|s: &mut AppState| {
                                    s.cards_mark_dirty();
                                    &mut s.cards.front_edit
                                }),
                        ),
                )
                .child(
                    col()
                        .key("card-back-editor")
                        .w_full()
                        .min_h(160.0)
                        .padding(20.0)
                        .gap(8.0)
                        .radius(12.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .child(
                            text("BACK (Answer)")
                                .font(ui_style(10.6, 700.0, false, false))
                                .color(c_text_muted()),
                        )
                        .child(
                            text_input(&s.cards.back_edit, ui_style(15.5, 450.0, false, false))
                                .key("cards-back-input")
                                .w_full()
                                .grow(1.0)
                                .min_h(96.0)
                                .color(c_text_primary())
                                .placeholder("Enter the back side of the card…", c_text_muted())
                                .label("Flash card back")
                                .on_edit(|s: &mut AppState| {
                                    s.cards_mark_dirty();
                                    &mut s.cards.back_edit
                                }),
                        ),
                ),
        );

    row().grow(1.0).w_full().min_h(0.0).child(rail).child(editor)
}

fn study_stage(s: &AppState, deck: &crate::cards::FlashCardDeck) -> El {
    let total = deck.cards.len();
    let card_idx = s
        .cards
        .study_order
        .get(s.cards.study_pos)
        .copied()
        .unwrap_or(0)
        .min(total.saturating_sub(1));
    let showing_back = s.cards.showing_back;
    let card = deck.cards.get(card_idx);
    let side_text = match card {
        Some(c) if showing_back => {
            if c.back.trim().is_empty() {
                "(Empty back)"
            } else {
                c.back.trim()
            }
        }
        Some(c) => {
            if c.front.trim().is_empty() {
                "(Empty front)"
            } else {
                c.front.trim()
            }
        }
        None => "(No card)",
    };

    col()
        .key("cards-study-stage")
        .grow(1.0)
        .w_full()
        .h_full()
        .padding(32.0)
        .gap(20.0)
        .center()
        .fill(c_canvas_bg())
        .child(
            col()
                .key("cards-study-card")
                .w_full()
                .max_w(640.0)
                .min_h(300.0)
                .padding(36.0)
                .gap(16.0)
                .center()
                .radius(16.0)
                .fill(if showing_back { c_accent_pill() } else { c_ribbon_bg() })
                .border(2.0, if showing_back { c_accent() } else { c_border() })
                .hover(c_accent_pill())
                .on_press(|s: &mut AppState| s.cards_flip())
                .child(
                    text(if showing_back { "BACK" } else { "FRONT" })
                        .font(ui_style(11.0, 700.0, false, false))
                        .color(if showing_back { c_accent_text() } else { c_text_muted() }),
                )
                .child(
                    text(side_text.to_string())
                        .font(ui_style(26.0, 650.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    text("Click card or press Space to flip")
                        .font(ui_style(11.2, 400.0, false, false))
                        .color(c_text_muted()),
                ),
        )
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(
                    el()
                        .key("study-prev")
                        .h(32.0)
                        .px(16.0)
                        .center()
                        .radius(7.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.cards_prev())
                        .child(text("Prev").font(ui_style(12.5, 600.0, false, false)).color(c_text_primary())),
                )
                .child(
                    el()
                        .key("study-flip")
                        .h(32.0)
                        .px(18.0)
                        .center()
                        .radius(7.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| s.cards_flip())
                        .child(
                            text(if showing_back { "Show Front" } else { "Flip Card" })
                                .font(ui_style(12.5, 650.0, false, false))
                                .color(c_canvas_bg()),
                        ),
                )
                .child(
                    el()
                        .key("study-next")
                        .h(32.0)
                        .px(16.0)
                        .center()
                        .radius(7.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.cards_next())
                        .child(text("Next").font(ui_style(12.5, 600.0, false, false)).color(c_text_primary())),
                )
                .child(
                    el()
                        .key("study-again")
                        .h(32.0)
                        .px(12.0)
                        .center()
                        .radius(7.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.cards_mark_result(false))
                        .child(text("Again").font(ui_style(12.2, 600.0, false, false)).color(c_text_primary())),
                )
                .child(
                    el()
                        .key("study-got-it")
                        .h(32.0)
                        .px(12.0)
                        .center()
                        .radius(7.0)
                        .fill(c_accent_pill())
                        .border(1.0, c_accent())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.cards_mark_result(true))
                        .child(text("Got It").font(ui_style(12.2, 650.0, false, false)).color(c_accent_text())),
                )
                .child(
                    el()
                        .key("study-shuffle")
                        .h(32.0)
                        .px(14.0)
                        .center()
                        .radius(7.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.cards_shuffle())
                        .child(text("Shuffle").font(ui_style(12.5, 600.0, false, false)).color(c_text_primary())),
                ),
        )
}

fn cards_ribbon(s: &AppState) -> El {
    let studying = s.cards.studying;
    row()
        .key("cards-ribbon")
        .w_full()
        .h(CARDS_RIBBON_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "Cards",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-cards-new", &icons::COMPOSE, "New Card", false)
                        .on_press(|s: &mut AppState| s.cards_add()),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-cards-dup", &icons::COPY, "Duplicate", false)
                                .on_press(|s: &mut AppState| s.cards_duplicate()),
                        )
                        .child(
                            ribbon_small_btn("rb-cards-del", &icons::TRASH, "Delete", false)
                                .on_press(|s: &mut AppState| s.cards_delete()),
                        ),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-cards-up", &icons::CHEVRON_UP, "Move Up", false)
                                .on_press(|s: &mut AppState| s.cards_move(-1)),
                        )
                        .child(
                            ribbon_small_btn("rb-cards-down", &icons::CHEVRON_DOWN, "Move Down", false)
                                .on_press(|s: &mut AppState| s.cards_move(1)),
                        ),
                ),
        ))
        .child(ribbon_group(
            "Import / Export",
            col()
                .gap(3.0)
                .child(
                    ribbon_small_btn("rb-cards-import", &icons::UPLOAD, "Import CSV", false)
                        .on_press(|s: &mut AppState| s.cards_import_csv()),
                )
                .child(
                    ribbon_small_btn("rb-cards-export", &icons::DOWNLOAD, "Export CSV", false)
                        .on_press(|s: &mut AppState| s.cards_export_csv()),
                ),
        ))
        .child(ribbon_group(
            "Study",
            row()
                .gap(6.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-cards-shuffle", &icons::REFRESH, "Shuffle", false)
                        .on_press(|s: &mut AppState| s.cards_shuffle()),
                )
                .child(
                    ribbon_large_btn(
                        "rb-cards-study",
                        &icons::PLAY,
                        if studying { "Edit Cards" } else { "Study" },
                        studying,
                    )
                    .on_press(|s: &mut AppState| {
                        if s.cards.studying {
                            s.cards_stop_study();
                        } else {
                            s.cards_start_study();
                        }
                    }),
                )
                .child(
                    ribbon_large_btn("rb-cards-flip", &icons::DOC_TEXT, "Flip", s.cards.showing_back)
                        .on_press(|s: &mut AppState| {
                            if !s.cards.studying {
                                s.cards_start_study();
                            }
                            s.cards_flip();
                        }),
                ),
        ))
}
