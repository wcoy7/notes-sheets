//! Visual UDM (Unified Data Model / ER Diagram) workspace and context-aware ribbon.

use super::*;

const UDM_RIBBON_H: f32 = 86.0;

pub(super) fn udm_pane(s: &AppState) -> El {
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
            pane = pane.child(udm_ribbon());
        }
    }

    let Some(diagram) = s.workbook.active().udm.as_ref() else {
        return pane;
    };

    let mut cards_grid = row().w_full().gap(16.0);
    for (ti, tbl) in diagram.tables.iter().enumerate() {
        let mut cols_ui = col().w_full().gap(4.0).padding(10.0);
        for c in &tbl.columns {
            let badge = if c.is_pk {
                "PK"
            } else if c.is_fk {
                "FK"
            } else {
                "  "
            };
            cols_ui = cols_ui.child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .child(
                        row()
                            .gap(6.0)
                            .items_center()
                            .child(
                                text(badge)
                                    .w(18.0)
                                    .font(ui_style(9.6, 700.0, false, true))
                                    .color(if c.is_pk { c_accent_text() } else { c_text_muted() }),
                            )
                            .child(
                                text(c.name.clone())
                                    .font(ui_style(12.0, if c.is_pk { 650.0 } else { 450.0 }, false, false))
                                    .color(c_text_primary()),
                            ),
                    )
                    .child(
                        text(c.data_type.clone())
                            .font(ui_style(10.4, 500.0, false, true))
                            .color(c_text_muted()),
                    ),
            );
        }

        cards_grid = cards_grid.child(
            col()
                .key(format!("udm-table-{ti}"))
                .w(232.0)
                .radius(10.0)
                .fill(c_ribbon_bg())
                .border(1.2, c_border())
                .child(
                    row()
                        .w_full()
                        .h(32.0)
                        .px(12.0)
                        .items_center()
                        .radius(8.0)
                        .fill(c_accent())
                        .child(
                            text(tbl.name.clone())
                                .font(ui_style(12.8, 700.0, false, false))
                                .color(c_canvas_bg())
                                .truncate(),
                        ),
                )
                .child(cols_ui),
        );
    }

    let mut rel_bar = row().w_full().gap(8.0).items_center();
    if diagram.relations.is_empty() {
        rel_bar = rel_bar.child(
            text("No foreign-key relationships yet. Scan a SQLite DB, SQL schema, or CSV with *_id columns.")
                .font(ui_style(11.4, 400.0, false, false))
                .color(c_text_muted()),
        );
    } else {
        for r in &diagram.relations {
            rel_bar = rel_bar.child(
                el()
                    .px(8.0)
                    .py(3.0)
                    .radius(5.0)
                    .fill(c_accent_pill())
                    .border(1.0, c_accent())
                    .child(
                        text(format!("{}.{} → {}.{}", r.from_table, r.from_col, r.to_table, r.to_col))
                            .font(ui_style(11.0, 600.0, false, true))
                            .color(c_accent_text()),
                    ),
            );
        }
    }

    let workspace = col()
        .key("udm-canvas")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .padding(20.0)
        .gap(16.0)
        .scroll(ScrollSpec::default())
        .child(
            text("RELATIONS")
                .font(ui_style(10.0, 700.0, false, false))
                .color(c_text_muted()),
        )
        .child(rel_bar)
        .child(
            text("ENTITIES")
                .font(ui_style(10.0, 700.0, false, false))
                .color(c_text_muted()),
        )
        .child(cards_grid.scroll(ScrollSpec::default()));

    let status_bar = row()
        .key("udm-status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            text(format!(
                "UDM  ·  {} tables  ·  {} relations  ·  {}",
                diagram.tables.len(),
                diagram.relations.len(),
                diagram.source_label
            ))
            .font(ui_style(11.0, 500.0, false, false))
            .color(c_chrome_text()),
        );

    pane.child(workspace).child(status_bar)
}

fn udm_ribbon() -> El {
    row()
        .key("udm-ribbon")
        .w_full()
        .h(UDM_RIBBON_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "Scan Source",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-udm-sqlite", &icons::UPLOAD, "SQLite DB", false)
                        .on_press(|s: &mut AppState| s.udm_scan_sqlite_file()),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-udm-sql", &icons::DOC_TEXT, "SQL Schema", false)
                                .on_press(|s: &mut AppState| s.udm_scan_sql_file()),
                        )
                        .child(
                            ribbon_small_btn("rb-udm-csv", &icons::CSV_FILE, "Add CSV Table", false)
                                .on_press(|s: &mut AppState| s.udm_scan_csv_file()),
                        ),
                ),
        ))
        .child(ribbon_group(
            "Model",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-udm-add", &icons::COMPOSE, "Add Table", false)
                        .on_press(|s: &mut AppState| s.udm_add_table()),
                )
                .child(
                    ribbon_large_btn("rb-udm-layout", &icons::REFRESH, "Auto Layout", false)
                        .on_press(|s: &mut AppState| s.udm_auto_layout()),
                ),
        ))
        .child(ribbon_group(
            "Export",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-udm-svg", &icons::DOWNLOAD, "Export SVG", false)
                        .on_press(|s: &mut AppState| s.udm_export_svg()),
                )
                .child(
                    ribbon_large_btn("rb-udm-mmd", &icons::COPY, "Mermaid", false)
                        .on_press(|s: &mut AppState| s.udm_export_mermaid()),
                ),
        ))
}
