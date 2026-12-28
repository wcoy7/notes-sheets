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
            let mut actions = row().gap(4.0).items_center();
            if st != KanbanStatus::Todo {
                actions = actions.child(
                    el()
                        .key(format!("kb-left-{cid}"))
                        .h(20.0)
                        .px(6.0)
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
                        .px(6.0)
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
                    .px(6.0)
                    .center()
                    .radius(4.0)
                    .hover(c_hover())
                    .on_press(move |s: &mut AppState| s.kanban_delete_card(cid))
                    .child(text("×").font(ui_style(11.0, 650.0, false, false)).color(c_text_muted())),
            );

            let mut card_ui = col()
                .key(format!("kb-card-{cid}"))
                .w_full()
                .padding(10.0)
                .gap(6.0)
                .radius(8.0)
                .fill(c_canvas_bg())
                .border(1.0, c_border())
                .child(
                    text(card.title.clone())
                        .font(ui_style(12.5, 550.0, false, false))
                        .color(c_text_primary()),
                );
            if !card.due.trim().is_empty() {
                card_ui = card_ui.child(
                    text(format!("Due: {}", card.due))
                        .font(ui_style(10.4, 500.0, false, true))
                        .color(c_accent_text()),
                );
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

    pane.child(cols_row).child(status_bar)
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
