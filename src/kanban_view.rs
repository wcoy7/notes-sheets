//! Kanban / Task Board workspace and context-aware ribbon.

use super::*;
use crate::kanban::KanbanStatus;

const KANBAN_RIBBON_H: f32 = 86.0;

pub(super) fn kanban_pane(s: &AppState) -> El {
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
            pane = pane.child(kanban_ribbon(s));
        }
    }

    let Some(board) = s.workbook.active().kanban.as_ref() else {
        return pane;
    };

    let mut cols_row = row()
        .key("kanban-columns")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .padding(18.0)
        .gap(14.0);

    for status in KanbanStatus::ALL {
        let st = *status;
        let mut cards_col = col().w_full().gap(8.0);
        let count = board.cards.iter().filter(|c| c.status == st).count();

        for card in board.cards.iter().filter(|c| c.status == st) {
            let cid = card.id;
            let selected = s.kanban_selected_id == Some(cid);
            let accent_opt = card.color.accent_rgb().map(Color::srgb);
            let mut actions = row().gap(3.0).items_center();
            actions = actions.child(
                el()
                    .key(format!("kb-colbtn-{cid}"))
                    .h(20.0)
                    .px(5.0)
                    .center()
                    .radius(4.0)
                    .hover(c_hover())
                    .label(format!("Color: {} (click to cycle)", card.color.label()))
                    .on_press(move |s: &mut AppState| s.kanban_cycle_color(cid))
                    .child(
                        text("●")
                            .font(ui_style(10.5, 700.0, false, false))
                            .color(accent_opt.unwrap_or_else(c_text_muted)),
                    ),
            );
            actions = actions.child(
                el()
                    .key(format!("kb-flag-{cid}"))
                    .h(20.0)
                    .px(5.0)
                    .center()
                    .radius(4.0)
                    .hover(c_hover())
                    .label(format!("Flag: {} (click to cycle)", card.flag.label()))
                    .on_press(move |s: &mut AppState| s.kanban_cycle_flag(cid))
                    .child(
                        text("⚑")
                            .font(ui_style(10.5, 700.0, false, false))
                            .color(card.flag.rgb().map(Color::srgb).unwrap_or_else(c_text_muted)),
                    ),
            );
            actions = actions.child(
                el()
                    .key(format!("kb-link-{cid}"))
                    .h(20.0)
                    .px(5.0)
                    .center()
                    .radius(4.0)
                    .hover(c_hover())
                    .label("Link to another binder document")
                    .on_press(move |s: &mut AppState| s.kanban_cycle_linked_doc(cid))
                    .child(text("↗").font(ui_style(10.5, 700.0, false, false)).color(c_text_secondary())),
            );
            actions = actions.child(
                el()
                    .key(format!("kb-assign-{cid}"))
                    .h(20.0)
                    .px(5.0)
                    .center()
                    .radius(4.0)
                    .hover(c_hover())
                    .label("Assign to self or Live Share peer")
                    .on_press(move |s: &mut AppState| s.kanban_cycle_assignee(cid))
                    .child(text("@").font(ui_style(10.5, 700.0, false, false)).color(c_text_secondary())),
            );
            actions = actions.child(
                el()
                    .key(format!("kb-edit-{cid}"))
                    .h(20.0)
                    .px(5.0)
                    .center()
                    .radius(4.0)
                    .fill(if selected { c_accent_pill() } else { Color::TRANSPARENT })
                    .hover(c_hover())
                    .label("Edit card")
                    .on_press(move |s: &mut AppState| s.kanban_select_card(cid))
                    .child(text("✎").font(ui_style(10.5, 650.0, false, false)).color(c_text_primary())),
            );
            if st != KanbanStatus::Todo {
                actions = actions.child(
                    el()
                        .key(format!("kb-left-{cid}"))
                        .h(20.0)
                        .px(5.0)
                        .center()
                        .radius(4.0)
                        .fill(c_hover())
                        .on_press(move |s: &mut AppState| s.kanban_move_card(cid, false))
                        .child(text("←").font(ui_style(10.5, 650.0, false, false)).color(c_text_primary())),
                );
            }
            if st != KanbanStatus::Done {
                actions = actions.child(
                    el()
                        .key(format!("kb-right-{cid}"))
                        .h(20.0)
                        .px(5.0)
                        .center()
                        .radius(4.0)
                        .fill(c_accent_pill())
                        .on_press(move |s: &mut AppState| s.kanban_move_card(cid, true))
                        .child(text("→").font(ui_style(10.5, 650.0, false, false)).color(c_accent_text())),
                );
            }
            actions = actions.child(
                el()
                    .key(format!("kb-del-{cid}"))
                    .h(20.0)
                    .px(5.0)
                    .center()
                    .radius(4.0)
                    .hover(c_hover())
                    .on_press(move |s: &mut AppState| s.kanban_delete_card(cid))
                    .child(text("×").font(ui_style(11.0, 650.0, false, false)).color(c_text_muted())),
            );

            let border_color = if selected {
                c_accent()
            } else {
                accent_opt.unwrap_or_else(c_border)
            };
            let mut card_ui = col()
                .key(format!("kb-card-{cid}"))
                .w_full()
                .padding(10.0)
                .gap(6.0)
                .radius(8.0)
                .fill(c_canvas_bg())
                .border_sides(
                    [1.0, 1.0, 1.0, if accent_opt.is_some() { 4.0 } else { 1.0 }],
                    border_color,
                )
                .on_press(move |s: &mut AppState| s.kanban_select_card(cid))
                .child(
                    text(card.title.clone())
                        .font(ui_style(12.5, 600.0, false, false))
                        .color(c_text_primary()),
                );
            if !card.summary.trim().is_empty() {
                card_ui = card_ui.child(
                    text(card.summary.trim().to_string())
                        .font(ui_style(11.0, 400.0, false, false))
                        .color(c_text_secondary()),
                );
            }
            let has_meta = !card.due.trim().is_empty()
                || !card.follow_up.trim().is_empty()
                || !card.assignee.trim().is_empty()
                || card.flag.rgb().is_some()
                || card.linked_doc_id.is_some();
            if has_meta {
                let mut meta = row().w_full().gap(5.0).items_center().wrap();
                if let Some(frgb) = card.flag.rgb() {
                    meta = meta.child(
                        el()
                            .px(6.0)
                            .py(2.0)
                            .radius(4.0)
                            .fill(Color::srgb(frgb))
                            .child(
                                text(format!("⚑ {}", card.flag.label()))
                                    .font(ui_style(9.4, 700.0, false, false))
                                    .color(Color::srgb(0xFFFFFF)),
                            ),
                    );
                }
                if !card.due.trim().is_empty() {
                    meta = meta.child(
                        text(format!("Due: {}", card.due))
                            .font(ui_style(10.0, 500.0, false, true))
                            .color(c_accent_text()),
                    );
                }
                if !card.follow_up.trim().is_empty() {
                    meta = meta.child(
                        text(format!("Follow-up: {}", card.follow_up))
                            .font(ui_style(10.0, 500.0, false, true))
                            .color(c_text_secondary()),
                    );
                }
                if !card.assignee.trim().is_empty() {
                    let badge_color = Color::srgb(crate::collab::color_for_user(&card.assignee));
                    meta = meta.child(
                        el()
                            .px(6.0)
                            .py(2.0)
                            .radius(4.0)
                            .fill(badge_color)
                            .child(
                                text(format!("@{}", card.assignee))
                                    .font(ui_style(9.6, 700.0, false, false))
                                    .color(Color::srgb(0xFFFFFF)),
                            ),
                    );
                }
                if let Some(doc_id) = card.linked_doc_id {
                    let dtitle = if card.linked_doc_title.is_empty() {
                        "Linked doc".to_string()
                    } else {
                        card.linked_doc_title.clone()
                    };
                    meta = meta.child(
                        el()
                            .key(format!("kb-open-doc-{cid}"))
                            .px(6.0)
                            .py(2.0)
                            .radius(4.0)
                            .fill(c_accent_pill())
                            .hover(c_hover())
                            .on_press(move |s: &mut AppState| s.kanban_open_linked_doc(doc_id))
                            .child(
                                text(format!("↗ {dtitle}"))
                                    .font(ui_style(9.6, 650.0, false, false))
                                    .color(c_accent_text()),
                            ),
                    );
                }
                card_ui = card_ui.child(meta);
            }
            card_ui = card_ui.child(row().w_full().justify_end().child(actions));
            cards_col = cards_col.child(card_ui);
        }

        cols_row = cols_row.child(
            col()
                .key(format!("kb-col-{}", st.label()))
                .grow(1.0)
                .h_full()
                .padding(12.0)
                .gap(10.0)
                .radius(10.0)
                .fill(c_ribbon_bg())
                .border(1.0, c_border())
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            text(format!("{} ({count})", st.label()))
                                .font(ui_style(12.6, 700.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            el()
                                .key(format!("kb-add-{}", st.label()))
                                .h(22.0)
                                .px(8.0)
                                .center()
                                .radius(5.0)
                                .fill(c_accent_pill())
                                .hover(c_hover())
                                .on_press(move |s: &mut AppState| s.kanban_add_card(st))
                                .child(
                                    text("+ Add")
                                        .font(ui_style(10.6, 600.0, false, false))
                                        .color(c_accent_text()),
                                ),
                        ),
                )
                .child(cards_col.scroll(ScrollSpec::default()).grow(1.0).w_full().min_h(0.0)),
        );
    }

    let backlinks = crate::links::backlinks_to(&s.workbook, &s.workbook.active().title);
    let status_bar = row()
        .key("kanban-status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            text(format!(
                "Kanban  ·  {}  ·  {} backlink(s)",
                board.preview_text(),
                backlinks.len()
            ))
            .font(ui_style(11.0, 500.0, false, false))
            .color(c_chrome_text()),
        );

    if let Some(sel_id) = s.kanban_selected_id {
        let editor_bar = col()
            .key("kanban-card-editor")
            .w_full()
            .px(18.0)
            .py(10.0)
            .gap(6.0)
            .fill(c_ribbon_bg())
            .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .child(
                        row()
                            .grow(1.0)
                            .h(28.0)
                            .px(8.0)
                            .items_center()
                            .radius(6.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .child(
                                text_input(&s.kanban_edit_title, ui_style(12.0, 600.0, false, false))
                                    .key("kb-ed-title-bottom")
                                    .single_line()
                                    .w_full()
                                    .color(c_text_primary())
                                    .placeholder("Card title…", c_text_muted())
                                    .label("Card title")
                                    .on_edit(|s: &mut AppState| &mut s.kanban_edit_title),
                            ),
                    )
                    .child(
                        row()
                            .w(118.0)
                            .h(28.0)
                            .px(8.0)
                            .items_center()
                            .radius(6.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .child(
                                text_input(&s.kanban_edit_due, ui_style(11.2, 450.0, false, true))
                                    .key("kb-ed-due-bottom")
                                    .single_line()
                                    .w_full()
                                    .color(c_text_primary())
                                    .placeholder("Due YYYY-MM-DD", c_text_muted())
                                    .label("Due date")
                                    .on_edit(|s: &mut AppState| &mut s.kanban_edit_due),
                            ),
                    )
                    .child(
                        row()
                            .w(128.0)
                            .h(28.0)
                            .px(8.0)
                            .items_center()
                            .radius(6.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .child(
                                text_input(&s.kanban_edit_follow_up, ui_style(11.2, 450.0, false, true))
                                    .key("kb-ed-followup-bottom")
                                    .single_line()
                                    .w_full()
                                    .color(c_text_primary())
                                    .placeholder("Follow-up date", c_text_muted())
                                    .label("Follow-up date")
                                    .on_edit(|s: &mut AppState| &mut s.kanban_edit_follow_up),
                            ),
                    )
                    .child(
                        el()
                            .key("kb-ed-flag")
                            .h(26.0)
                            .px(9.0)
                            .center()
                            .radius(5.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .on_press(move |s: &mut AppState| s.kanban_cycle_flag(sel_id))
                            .child(text("⚑ Flag").font(ui_style(11.0, 600.0, false, false)).color(c_text_primary())),
                    )
                    .child(
                        el()
                            .key("kb-ed-link")
                            .h(26.0)
                            .px(9.0)
                            .center()
                            .radius(5.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .on_press(move |s: &mut AppState| s.kanban_cycle_linked_doc(sel_id))
                            .child(text("↗ Link Doc").font(ui_style(11.0, 600.0, false, false)).color(c_text_primary())),
                    )
                    .child(
                        el()
                            .key("kb-ed-save")
                            .h(26.0)
                            .px(12.0)
                            .center()
                            .radius(5.0)
                            .fill(c_accent_pill())
                            .on_press(|s: &mut AppState| s.kanban_save_selected())
                            .child(text("Save").font(ui_style(11.2, 650.0, false, false)).color(c_accent_text())),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .h(54.0)
                    .px(10.0)
                    .py(6.0)
                    .radius(6.0)
                    .fill(c_canvas_bg())
                    .border(1.0, c_border())
                    .child(
                        text_input(&s.kanban_edit_summary, ui_style(11.8, 400.0, false, false))
                            .key("kb-ed-summary")
                            .w_full()
                            .h_full()
                            .color(c_text_primary())
                            .placeholder("Summary / rich notes (Markdown supported, e.g. [[Note Title]])…", c_text_muted())
                            .label("Card summary")
                            .on_edit(|s: &mut AppState| &mut s.kanban_edit_summary),
                    ),
            );
        pane = pane.child(cols_row).child(editor_bar).child(status_bar);
    } else {
        pane = pane.child(cols_row).child(status_bar);
    }
    pane
}

fn kanban_ribbon(s: &AppState) -> El {
    row()
        .key("kanban-ribbon")
        .w_full()
        .h(KANBAN_RIBBON_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "New Task",
            row()
                .gap(6.0)
                .items_center()
                .child(
                    row()
                        .w(210.0)
                        .h(30.0)
                        .px(9.0)
                        .items_center()
                        .radius(6.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .child(
                            text_input(&s.kanban_new_card, ui_style(12.0, 450.0, false, false))
                                .key("kanban-new-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder("Task title…", c_text_muted())
                                .label("New task title")
                                .on_edit(|s: &mut AppState| &mut s.kanban_new_card)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| {
                                    s.kanban_add_card(KanbanStatus::Todo);
                                }),
                        ),
                )
                .child(
                    ribbon_large_btn("rb-kb-add", &icons::COMPOSE, "Add Task", false)
                        .on_press(|s: &mut AppState| s.kanban_add_card(KanbanStatus::Todo)),
                ),
        ))
        .child(ribbon_group(
            "Edit Selected",
            if let Some(sel_id) = s.kanban_selected_id {
                row()
                    .gap(5.0)
                    .items_center()
                    .child(
                        row()
                            .w(165.0)
                            .h(28.0)
                            .px(8.0)
                            .items_center()
                            .radius(6.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .child(
                                text_input(&s.kanban_edit_title, ui_style(11.6, 450.0, false, false))
                                    .key("kanban-edit-title")
                                    .single_line()
                                    .w_full()
                                    .color(c_text_primary())
                                    .placeholder("Card title…", c_text_muted())
                                    .label("Selected card title")
                                    .on_edit(|s: &mut AppState| &mut s.kanban_edit_title)
                                    .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.kanban_save_selected()),
                            ),
                    )
                    .child(
                        row()
                            .w(96.0)
                            .h(28.0)
                            .px(7.0)
                            .items_center()
                            .radius(6.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_border())
                            .child(
                                text_input(&s.kanban_edit_due, ui_style(11.2, 450.0, false, true))
                                    .key("kanban-edit-due")
                                    .single_line()
                                    .w_full()
                                    .color(c_text_primary())
                                    .placeholder("YYYY-MM-DD", c_text_muted())
                                    .label("Due date")
                                    .on_edit(|s: &mut AppState| &mut s.kanban_edit_due)
                                    .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.kanban_save_selected()),
                            ),
                    )
                    .child(
                        ribbon_small_btn("rb-kb-save", &icons::SAVE, "Save", false)
                            .on_press(|s: &mut AppState| s.kanban_save_selected()),
                    )
                    .child(
                        ribbon_small_btn("rb-kb-color", &icons::PALETTE, "Color", false)
                            .on_press(move |s: &mut AppState| s.kanban_cycle_color(sel_id)),
                    )
                    .child(
                        ribbon_small_btn("rb-kb-assign", &icons::CHECK_CIRCLE, "Assign", false)
                            .on_press(move |s: &mut AppState| s.kanban_cycle_assignee(sel_id)),
                    )
            } else {
                row().items_center().child(
                    text("Click a card to edit, color, or assign")
                        .font(ui_style(11.0, 450.0, false, false))
                        .color(c_text_muted()),
                )
            },
        ))
        .child(ribbon_group(
            "Export",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-kb-md", &icons::DOWNLOAD, "Export .md", false)
                        .on_press(|s: &mut AppState| s.kanban_export_md()),
                )
                .child(
                    ribbon_large_btn("rb-kb-pdf", &icons::PRINT, "Export PDF", false)
                        .on_press(|s: &mut AppState| s.export_active_pdf()),
                ),
        ))
}
