//! Freeform Canvas / Whiteboard workspace and context-aware ribbon.

use super::*;
use crate::canvas::CanvasColor;

const CANVAS_RIBBON_H: f32 = 86.0;

pub(super) fn canvas_pane(s: &AppState) -> El {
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
            pane = pane.child(canvas_ribbon(s));
        }
    }

    let Some(board) = s.workbook.active().canvas.as_ref() else {
        return pane;
    };

    let mut stage = col()
        .key("canvas-stage")
        .w_full()
        .padding(24.0)
        .gap(12.0);

    let mut grid = row().w_full().gap(14.0).wrap();
    for node in &board.nodes {
        let nid = node.id;
        let bg = Color::srgb(node.color.rgb());
        let linked = node
            .connected_to
            .and_then(|tid| board.nodes.iter().find(|n| n.id == tid))
            .map(|t| format!("→ {}", t.text));

        let mut card = col()
            .key(format!("cv-node-{nid}"))
            .w(210.0)
            .min_h(118.0)
            .padding(12.0)
            .gap(8.0)
            .radius(10.0)
            .fill(bg)
            .border(1.0, Color::srgba_u8(0x0F, 0x17, 0x2A, 0x28))
            .justify_between()
            .child(
                text(node.text.clone())
                    .font(ui_style(12.8, 600.0, false, false))
                    .color(Color::srgb(0x0F172A)),
            );

        if let Some(link_label) = linked {
            card = card.child(
                text(link_label)
                    .font(ui_style(10.2, 500.0, false, false))
                    .color(Color::srgb(0x475569)),
            );
        }

        let controls = row()
            .w_full()
            .gap(4.0)
            .items_center()
            .justify_between()
            .child(
                text(format!("({:.0}, {:.0})", node.x, node.y))
                    .font(ui_style(9.6, 500.0, false, true))
                    .color(Color::srgb(0x475569)),
            )
            .child(
                row()
                    .gap(3.0)
                    .child(
                        el()
                            .key(format!("cv-left-{nid}"))
                            .px(5.0)
                            .h(20.0)
                            .center()
                            .radius(4.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x90))
                            .on_press(move |s: &mut AppState| s.canvas_move_node(nid, -24.0, 0.0))
                            .child(text("←").font(ui_style(10.0, 700.0, false, false)).color(Color::srgb(0x0F172A))),
                    )
                    .child(
                        el()
                            .key(format!("cv-right-{nid}"))
                            .px(5.0)
                            .h(20.0)
                            .center()
                            .radius(4.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x90))
                            .on_press(move |s: &mut AppState| s.canvas_move_node(nid, 24.0, 0.0))
                            .child(text("→").font(ui_style(10.0, 700.0, false, false)).color(Color::srgb(0x0F172A))),
                    )
                    .child(
                        el()
                            .key(format!("cv-col-{nid}"))
                            .px(5.0)
                            .h(20.0)
                            .center()
                            .radius(4.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x90))
                            .on_press(move |s: &mut AppState| s.canvas_cycle_color(nid))
                            .child(text("●").font(ui_style(10.0, 700.0, false, false)).color(Color::srgb(0x0F172A))),
                    )
                    .child(
                        el()
                            .key(format!("cv-del-{nid}"))
                            .px(5.0)
                            .h(20.0)
                            .center()
                            .radius(4.0)
                            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x90))
                            .on_press(move |s: &mut AppState| s.canvas_delete_node(nid))
                            .child(text("×").font(ui_style(10.5, 700.0, false, false)).color(Color::srgb(0x991B1B))),
                    ),
            );
        card = card.child(controls);
        grid = grid.child(card);
    }

    stage = stage.child(grid);

    let backlinks = crate::links::backlinks_to(&s.workbook, &s.workbook.active().title);
    let status_bar = row()
        .key("canvas-status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            text(format!(
                "Canvas  ·  {}  ·  {} backlink(s)",
                board.preview_text(),
                backlinks.len()
            ))
            .font(ui_style(11.0, 500.0, false, false))
            .color(c_chrome_text()),
        );

    pane.child(stage.scroll(ScrollSpec::default()).grow(1.0).w_full().min_h(0.0))
        .child(status_bar)
}

fn canvas_ribbon(s: &AppState) -> El {
    let mut color_row = row().gap(4.0).items_center();
    for c in CanvasColor::ALL {
        let cc = *c;
        color_row = color_row.child(
            el()
                .key(format!("rb-cv-add-{}", cc.label()))
                .w(24.0)
                .h(24.0)
                .radius(6.0)
                .fill(Color::srgb(cc.rgb()))
                .border(1.0, c_border())
                .label(format!("Add {} note", cc.label()))
                .on_press(move |s: &mut AppState| s.canvas_add_node(cc)),
        );
    }

    row()
        .key("canvas-ribbon")
        .w_full()
        .h(CANVAS_RIBBON_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "Sticky Note",
            row()
                .gap(6.0)
                .items_center()
                .child(
                    row()
                        .w(200.0)
                        .h(30.0)
                        .px(9.0)
                        .items_center()
                        .radius(6.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .child(
                            text_input(&s.canvas_new_note, ui_style(12.0, 450.0, false, false))
                                .key("canvas-new-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder("Idea text…", c_text_muted())
                                .label("Canvas card text")
                                .on_edit(|s: &mut AppState| &mut s.canvas_new_note)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| {
                                    s.canvas_add_node(CanvasColor::Sun);
                                }),
                        ),
                )
                .child(color_row),
        ))
        .child(ribbon_group(
            "Export",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-cv-svg", &icons::DOWNLOAD, "Export SVG", false)
                        .on_press(|s: &mut AppState| s.canvas_export_svg()),
                )
                .child(
                    ribbon_large_btn("rb-cv-pdf", &icons::PRINT, "Export PDF", false)
                        .on_press(|s: &mut AppState| s.export_active_pdf()),
                ),
        ))
}
