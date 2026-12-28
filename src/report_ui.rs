use rune::tok::{Family, OpticalSize, TextStyle};
use rune::{Color, El, Shape, canvas, col, el, icon, row, text, text_input};

use crate::datasource::DataSourceKind;
use crate::formula::{CellPos, col_to_letters};
use crate::icons;
use crate::model::{HAlign, Sheet};
use crate::page_setup::PageOrientation;
use crate::report::{
    BandKind, RenderedLine, ReportAgg, ReportChartKind, ReportControlKind,
    ReportDef, ReportTemplateKind, SpecialFieldKind, build_report_pages, eval_report_agg,
    format_report_num, translate_crystal_formula,
};
use crate::state::{AppState, ReportLeftTab, ReportMode, ReportRightTab};
use crate::syntax::{execute_sql_query, formula_expr_spans, sql_spans};

fn ui_style(size: f32, weight: f32, italic: bool, tnum: bool) -> TextStyle {
    TextStyle {
        size,
        weight,
        family: Family::Sans,
        line_height: size * 1.25,
        tracking: 0.0,
        variations: "",
        features: if tnum { "'tnum' 1" } else { "" },
        optical_size: OpticalSize::Auto,
        italic,
    }
}

pub fn report_writer_overlay(s: &AppState) -> El {
    let eff_sheet = s.effective_report_sheet_owned();
    let sheet = &eff_sheet;
    let Some(report) = s.active_report() else {
        return el().key("report-empty").w_full().h_full();
    };
    let rendered = build_report_pages(report, sheet, &s.report_find_edit.text, 14);
    let total_pages = rendered.pages.len().max(1);
    let p_idx = s.report_page_idx.min(total_pages - 1);
    let accent = Color::srgb(report.accent_color);
    let accent_soft = {
        let r = ((report.accent_color >> 16) & 0xFF) as u8;
        let g = ((report.accent_color >> 8) & 0xFF) as u8;
        let b = (report.accent_color & 0xFF) as u8;
        Color::srgba_u8(r, g, b, 0x1A)
    };

    // 1) Top Studio Toolbar
    let toolbar_left = row().gap(8.0).items_center()
        .child(
            row()
                .key("rw-back")
                .h(28.0)
                .px(9.0)
                .gap(4.0)
                .items_center()
                .radius(6.0)
                .fill(Color::srgba_u8(255, 255, 255, 0x26))
                .hover(Color::srgba_u8(255, 255, 255, 0x3D))
                .on_press(|s: &mut AppState| s.close_report_writer())
                .child(icon(&icons::CHEVRON_LEFT, 12.0).color(Color::srgb(0xFFFFFF)))
                .child(
                    text("Sheet")
                        .font(ui_style(11.4, 600.0, false, false))
                        .color(Color::srgb(0xFFFFFF)),
                ),
        )
        .child(
            row()
                .gap(2.0)
                .padding(2.0)
                .radius(6.0)
                .fill(Color::srgba_u8(0, 0, 0, 0x22))
                .child(mode_pill("rw-mode-design", "Design", s.report_mode == ReportMode::Design)
                    .on_press(|s: &mut AppState| s.report_mode = ReportMode::Design))
                .child(mode_pill("rw-mode-preview", "Preview", s.report_mode == ReportMode::Preview)
                    .on_press(|s: &mut AppState| s.report_mode = ReportMode::Preview))
                .child(mode_pill("rw-mode-sql", "SQL", s.report_mode == ReportMode::Sql)
                            .on_press(|s: &mut AppState| {
                                if s.report_sql_edit.text.trim().is_empty() {
                                    let q = crate::syntax::default_sql_for_sheet(s.workbook.active());
                                    s.report_sql_edit = rune::TextEdit::new(q);
                                }
                                s.report_mode = ReportMode::Sql;
                            })),
                )
                .child(
                    row()
                        .gap(3.0)
                        .items_center()
                        .children(ReportTemplateKind::ALL.iter().map(|&tk| {
                            let active = report.template == tk;
                            el()
                                .key(format!("rw-tpl-{}", tk.short_label()))
                                .h(24.0)
                                .px(7.0)
                                .center()
                                .radius(5.0)
                                .fill(if active {
                                    Color::srgb(0xFFFFFF)
                                } else {
                                    Color::srgba_u8(255, 255, 255, 0x1A)
                                })
                                .hover(if active {
                                    Color::srgb(0xFFFFFF)
                                } else {
                                    Color::srgba_u8(255, 255, 255, 0x32)
                                })
                                .on_press(move |s: &mut AppState| s.switch_report_template(tk))
                                .child(
                                    text(tk.short_label())
                                        .font(ui_style(10.5, if active { 700.0 } else { 500.0 }, false, false))
                                        .color(if active { accent } else { Color::srgb(0xFFFFFF) }),
                                )
                        })),
                );

    let toolbar = row()
        .key("rw-toolbar")
        .w_full()
        .h(46.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .fill(accent)
        .child(toolbar_left)
        .child(
            row()
                .gap(5.0)
                .items_center()
                .child(top_btn("rw-data-sources", "Data Sources")
                    .on_press(|s: &mut AppState| s.open_data_sources_modal()))
                .child(top_btn("rw-group", &report.group_by_col.map(|c| format!("Grp: {}", col_to_letters(c))).unwrap_or_else(|| "Group".into()))
                    .on_press(|s: &mut AppState| s.cycle_report_group_col()))
                .child(top_btn("rw-orient", match report.orientation {
                    PageOrientation::Portrait => "Portrait",
                    PageOrientation::Landscape => "Landscape",
                }).on_press(|s: &mut AppState| s.toggle_report_orientation()))
                .child(top_btn("rw-save-json", "Save .json")
                    .on_press(|s: &mut AppState| s.export_report_json()))
                .child(top_btn("rw-import-rpt", "Import .rpt")
                    .on_press(|s: &mut AppState| s.import_crystal_rpt_dialog()))
                .child(
                    el()
                        .key("rw-export-html")
                        .h(26.0)
                        .px(10.0)
                        .center()
                        .radius(5.0)
                        .fill(Color::srgb(0xFFFFFF))
                        .hover(Color::srgb(0xEDF4EE))
                        .on_press(|s: &mut AppState| s.export_active_report_html())
                        .child(
                            text("Export HTML")
                                .font(ui_style(10.8, 700.0, false, false))
                                .color(accent),
                        ),
                ),
        );

    // 2) Left Crystal-style Drawer (Groups / Parameters / Find)
    let left_pane = col()
        .key("rw-left")
        .w(188.0)
        .h_full()
        .fill(Color::srgb(0xF7F8F6))
        .border_sides([0.0, 1.0, 0.0, 0.0], Color::srgb(0xDDE1DE))
        .child(
            row()
                .w_full()
                .h(32.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgb(0xDDE1DE))
                .child(pane_tab("rw-lt-grp", "Groups", s.report_left_tab == ReportLeftTab::Groups, accent)
                    .on_press(|s: &mut AppState| s.report_left_tab = ReportLeftTab::Groups))
                .child(pane_tab("rw-lt-prm", "Params", s.report_left_tab == ReportLeftTab::Parameters, accent)
                    .on_press(|s: &mut AppState| s.report_left_tab = ReportLeftTab::Parameters))
                .child(pane_tab("rw-lt-fnd", "Find", s.report_left_tab == ReportLeftTab::Find, accent)
                    .on_press(|s: &mut AppState| s.report_left_tab = ReportLeftTab::Find)),
        )
        .child(
            col()
                .grow(1.0)
                .w_full()
                .padding(10.0)
                .gap(6.0)
                .child(match s.report_left_tab {
                    ReportLeftTab::Groups => {
                        let mut g = col().gap(3.0).w_full();
                        g = g.child(
                            row()
                                .gap(5.0)
                                .items_center()
                                .pb(4.0)
                                .child(icon(&icons::GROUP_ROWS, 12.5).color(accent))
                                .child(
                                    text(&report.title)
                                        .font(ui_style(10.6, 650.0, false, false))
                                        .color(Color::srgb(0x1F2320))
                                        .truncate(),
                                ),
                        );
                        if rendered.group_bookmarks.is_empty() {
                            g = g
                                .child(
                                    text("Ungrouped report.")
                                        .font(ui_style(10.0, 500.0, false, false))
                                        .color(Color::srgb(0x6B726D)),
                                )
                                .child(
                                    text("Click \"Group\" above to")
                                        .font(ui_style(9.6, 400.0, false, false))
                                        .color(Color::srgb(0x8D958F)),
                                )
                                .child(
                                    text("build a group tree.")
                                        .font(ui_style(9.6, 400.0, false, false))
                                        .color(Color::srgb(0x8D958F)),
                                );
                        } else {
                            for (i, bm) in rendered.group_bookmarks.iter().enumerate() {
                                let target_p = bm.page_idx;
                                let sub = bm
                                    .subtotal
                                    .map(|v| format!(" · {v:.0}"))
                                    .unwrap_or_default();
                                g = g.child(
                                    row()
                                        .key(format!("rw-bm-{i}"))
                                        .w_full()
                                        .px(8.0)
                                        .py(5.0)
                                        .items_center()
                                        .justify_between()
                                        .radius(5.0)
                                        .fill(if p_idx == target_p { accent_soft } else { Color::TRANSPARENT })
                                        .hover(accent_soft)
                                        .on_press(move |s: &mut AppState| s.report_page_idx = target_p)
                                        .child(
                                            text(format!("▸ {} ({})", bm.label, bm.row_count))
                                                .font(ui_style(10.4, if p_idx == target_p { 650.0 } else { 450.0 }, false, true))
                                                .color(Color::srgb(0x1F2320))
                                                .truncate(),
                                        )
                                        .child(
                                            text(format!("p.{}{sub}", target_p + 1))
                                                .font(ui_style(9.4, 500.0, false, true))
                                                .color(Color::srgb(0x6B726D)),
                                        ),
                                );
                            }
                        }
                        g
                    }
                    ReportLeftTab::Parameters => {
                        let mut p_col = col().gap(8.0).w_full();
                        p_col = p_col.child(
                            text("Runtime Filter")
                                .font(ui_style(10.6, 650.0, false, false))
                                .color(Color::srgb(0x1F2320)),
                        );
                        p_col = p_col.child(
                            row()
                                .w_full()
                                .h(26.0)
                                .px(7.0)
                                .items_center()
                                .radius(5.0)
                                .fill(Color::srgb(0xFFFFFF))
                                .border(1.0, Color::srgb(0xCFD5D0))
                                .child(
                                    text_input(&s.report_param_edit, ui_style(10.8, 400.0, false, false))
                                        .key("rw-param-input")
                                        .single_line()
                                        .grow(1.0)
                                        .color(Color::srgb(0x1F2320))
                                        .placeholder("Value contains…", Color::srgb(0x8D958F))
                                        .on_edit(|s: &mut AppState| &mut s.report_param_edit)
                                        .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.apply_report_param()),
                                ),
                        );
                        p_col = p_col.child(
                            row()
                                .gap(5.0)
                                .child(
                                    el()
                                        .key("rw-param-apply")
                                        .grow(1.0)
                                        .h(24.0)
                                        .center()
                                        .radius(5.0)
                                        .fill(accent)
                                        .on_press(|s: &mut AppState| s.apply_report_param())
                                        .child(text("Apply").font(ui_style(10.4, 650.0, false, false)).color(Color::srgb(0xFFFFFF))),
                                )
                                .child(
                                    el()
                                        .key("rw-param-clear")
                                        .h(24.0)
                                        .px(8.0)
                                        .center()
                                        .radius(5.0)
                                        .fill(Color::srgb(0xFFFFFF))
                                        .border(1.0, Color::srgb(0xCFD5D0))
                                        .on_press(|s: &mut AppState| s.clear_report_param())
                                        .child(text("Reset").font(ui_style(10.4, 500.0, false, false)).color(Color::srgb(0x4E5550))),
                                ),
                        );
                        p_col
                    }
                    ReportLeftTab::Find => {
                        col()
                            .gap(6.0)
                            .w_full()
                            .child(
                                text("Search Report Rows")
                                    .font(ui_style(10.6, 650.0, false, false))
                                    .color(Color::srgb(0x1F2320)),
                            )
                            .child(
                                row()
                                    .w_full()
                                    .h(26.0)
                                    .px(7.0)
                                    .items_center()
                                    .radius(5.0)
                                    .fill(Color::srgb(0xFFFFFF))
                                    .border(1.0, accent)
                                    .child(
                                        text_input(&s.report_find_edit, ui_style(10.8, 400.0, false, false))
                                            .key("rw-find-input")
                                            .single_line()
                                            .grow(1.0)
                                            .color(Color::srgb(0x1F2320))
                                            .placeholder("Find text…", Color::srgb(0x8D958F))
                                            .on_edit(|s: &mut AppState| &mut s.report_find_edit),
                                    ),
                            )
                            .child(
                                text(format!("{} matching rows", rendered.filtered_rows.len()))
                                    .font(ui_style(10.0, 500.0, false, true))
                                    .color(Color::srgb(0x6B726D)),
                            )
                    }
                }),
        );

    // 3) Right Crystal + DevExpress Inspector (Field Explorer / Report Explorer)
    let right_pane = col()
        .key("rw-right")
        .w(208.0)
        .h_full()
        .fill(Color::srgb(0xF7F8F6))
        .border_sides([0.0, 0.0, 0.0, 1.0], Color::srgb(0xDDE1DE))
        .child(
            row()
                .w_full()
                .h(32.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgb(0xDDE1DE))
                .child(pane_tab("rw-rt-fld", "Field Explorer", s.report_right_tab == ReportRightTab::FieldExplorer, accent)
                    .on_press(|s: &mut AppState| s.report_right_tab = ReportRightTab::FieldExplorer))
                .child(pane_tab("rw-rt-rep", "Report Explorer", s.report_right_tab == ReportRightTab::ReportExplorer, accent)
                    .on_press(|s: &mut AppState| s.report_right_tab = ReportRightTab::ReportExplorer)),
        )
        .child(
            col()
                .grow(1.0)
                .w_full()
                .padding(8.0)
                .gap(4.0)
                .child(match s.report_right_tab {
                    ReportRightTab::FieldExplorer => field_explorer_tree(s, sheet, accent, accent_soft),
                    ReportRightTab::ReportExplorer => report_explorer_tree(s, report, accent, accent_soft),
                }),
        );

    // 4) Center Workspace (Preview Paper, Banded Designer, or Syntax-Highlighted SQL Editor)
    let center = match s.report_mode {
        ReportMode::Preview => preview_canvas(s, report, sheet, &rendered, p_idx, total_pages, accent, accent_soft),
        ReportMode::Design => design_canvas(s, report, sheet, accent, accent_soft),
        ReportMode::Sql => sql_canvas(s, sheet, accent, accent_soft),
    };

    // 5) Bottom Status Bar (Crystal Reports style: Print Date | Records | Swatches | Page X of Y)
    let swatches: &[u32] = &[0x236B42, 0x2557A7, 0xB45309, 0x0F4C81, 0x6941C6];
    let status = row()
        .key("rw-status")
        .w_full()
        .h(30.0)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(Color::srgb(0xF1F3F1))
        .border_sides([1.0, 0.0, 0.0, 0.0], Color::srgb(0xD7DCD8))
        .child(
            row()
                .gap(12.0)
                .items_center()
                .child(text(&rendered.print_date).font(ui_style(10.2, 500.0, false, true)).color(Color::srgb(0x4E5550)))
                .child(text(format!("Records: {}", rendered.filtered_rows.len())).font(ui_style(10.2, 500.0, false, true)).color(Color::srgb(0x4E5550)))
                .child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .children(swatches.iter().map(|&hex| {
                            let active = report.accent_color == hex;
                            el()
                                .key(format!("rw-acc-{hex:x}"))
                                .size(13.0, 13.0)
                                .radius(7.0)
                                .fill(Color::srgb(hex))
                                .border(if active { 2.0 } else { 0.0 }, Color::srgb(0x1F2320))
                                .on_press(move |s: &mut AppState| s.set_report_accent(hex))
                        })),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(
                    el()
                        .key("rw-pg-prev")
                        .h(20.0)
                        .px(7.0)
                        .center()
                        .radius(4.0)
                        .fill(Color::srgb(0xFFFFFF))
                        .border(1.0, Color::srgb(0xCFD5D0))
                        .on_press(move |s: &mut AppState| s.report_page_step(-1, total_pages))
                        .child(icon(&icons::CHEVRON_LEFT, 10.0).color(Color::srgb(0x4E5550))),
                )
                .child(
                    text(format!("Page {} of {total_pages}", p_idx + 1))
                        .font(ui_style(10.6, 650.0, false, true))
                        .color(Color::srgb(0x1F2320)),
                )
                .child(
                    el()
                        .key("rw-pg-next")
                        .h(20.0)
                        .px(7.0)
                        .center()
                        .radius(4.0)
                        .fill(Color::srgb(0xFFFFFF))
                        .border(1.0, Color::srgb(0xCFD5D0))
                        .on_press(move |s: &mut AppState| s.report_page_step(1, total_pages))
                        .child(icon(&icons::CHEVRON_RIGHT, 10.0).color(Color::srgb(0x4E5550))),
                ),
        );

    let mut root = col()
        .key("report-writer-overlay")
        .w_full()
        .h_full()
        .fill(Color::srgb(0x525B58))
        .child(toolbar)
        .child(
            row()
                .grow(1.0)
                .w_full()
                .min_h(0.0)
                .child(left_pane)
                .child(center)
                .child(right_pane),
        )
        .child(status);

    if s.show_ds_modal {
        root = root.child(data_sources_modal(s, accent, accent_soft));
    }
    root
}

fn preview_canvas(
    _s: &AppState,
    report: &ReportDef,
    sheet: &Sheet,
    rendered: &crate::report::RenderedReport,
    p_idx: usize,
    total_pages: usize,
    accent: Color,
    accent_soft: Color,
) -> El {
    let page = &rendered.pages[p_idx];
    let paper_w = if report.orientation == PageOrientation::Landscape { 632.0 } else { 540.0 };
    let detail_cols: Vec<usize> = report
        .bands
        .iter()
        .find(|b| b.kind == BandKind::Detail)
        .map(|b| {
            b.controls
                .iter()
                .filter_map(|c| match c.kind {
                    ReportControlKind::Field { col } => Some(col),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_else(|| sheet.visible_cols().into_iter().take(6).collect());
    let n_cols = detail_cols.len().max(1);
    let inner_w = paper_w - 52.0;
    let cw = inner_w / n_cols as f32;

    let mut paper = col()
        .key("rw-paper")
        .w(paper_w)
        .min_h(560.0)
        .padding(26.0)
        .gap(9.0)
        .fill(Color::srgb(0xFFFFFF))
        .border(1.0, Color::srgb(0xCBD2CE));

    // Report Header
    if page.show_report_header {
        paper = paper.child(
            row()
                .w_full()
                .pb(7.0)
                .items_end()
                .justify_between()
                .border_sides([0.0, 0.0, 2.5, 0.0], accent)
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            text(&report.title)
                                .font(ui_style(15.5, 700.0, false, false))
                                .color(accent)
                                .truncate(),
                        )
                        .child(
                            text(&report.subtitle)
                                .font(ui_style(8.8, 450.0, false, false))
                                .color(Color::srgb(0x6B726D))
                                .truncate(),
                        ),
                )
                .child(
                    text(&rendered.print_date)
                        .font(ui_style(8.6, 500.0, false, true))
                        .color(Color::srgb(0x6B726D)),
                ),
        );

        if let Some(rh) = report.bands.iter().find(|b| b.kind == BandKind::ReportHeader && b.visible) {
            let mut kpis = Vec::new();
            let mut notes = Vec::new();
            let mut charts = Vec::new();
            let mut barcodes = Vec::new();
            let mut crosstabs = Vec::new();
            let mut subreports = Vec::new();
            for ctrl in &rh.controls {
                match &ctrl.kind {
                    ReportControlKind::SummaryBox { title, col, agg } => kpis.push((title, *col, *agg)),
                    ReportControlKind::NoteBox { title, body } => notes.push((title.clone(), vec![body.clone()])),
                    ReportControlKind::AddressBlock { title, lines } => notes.push((title.clone(), lines.clone())),
                    ReportControlKind::Chart { title, kind, label_col, value_col } => charts.push((title, *kind, *label_col, *value_col)),
                    ReportControlKind::Barcode { label, kind, value } => barcodes.push((label.clone(), *kind, value.clone())),
                    ReportControlKind::CrossTab { title, row_col, col_col, value_col, agg } => crosstabs.push((title.clone(), *row_col, *col_col, *value_col, *agg)),
                    ReportControlKind::Subreport { title, link_child_col, .. } => subreports.push((title.clone(), *link_child_col)),
                    _ => {}
                }
            }
            if !barcodes.is_empty() {
                let mut brow = row().w_full().gap(8.0);
                for (lbl, kind, value) in barcodes {
                    brow = brow.child(
                        col()
                            .padding(8.0)
                            .gap(4.0)
                            .radius(6.0)
                            .fill(Color::srgb(0xFFFFFF))
                            .border(1.0, Color::srgb(0xD5DDD8))
                            .items_center()
                            .child(
                                text(format!("{lbl} ({})", kind.label()))
                                    .font(ui_style(8.5, 650.0, false, false))
                                    .color(Color::srgb(0x3F4A43)),
                            )
                            .child(barcode_preview_el(kind, &value)),
                    );
                }
                paper = paper.child(brow);
            }
            if !kpis.is_empty() {
                let mut krow = row().w_full().gap(7.0);
                for (title, col_i, agg) in kpis {
                    let val = eval_report_agg(sheet, col_i, &rendered.filtered_rows, agg)
                        .map(|v| format_report_num(sheet, col_i, v, agg))
                        .unwrap_or_else(|| "—".into());
                    krow = krow.child(
                        col()
                            .grow(1.0)
                            .px(9.0)
                            .py(6.0)
                            .radius(5.0)
                            .fill(accent_soft)
                            .border_sides([0.0, 0.0, 0.0, 3.0], accent)
                            .child(text(title.to_ascii_uppercase()).font(ui_style(7.8, 650.0, false, false)).color(Color::srgb(0x6B726D)))
                            .child(text(val).font(ui_style(13.0, 700.0, false, true)).color(accent)),
                    );
                }
                paper = paper.child(krow);
            }
            if !notes.is_empty() {
                let mut nrow = row().w_full().gap(7.0);
                for (title, lines) in notes {
                    let mut box_el = col()
                        .grow(1.0)
                        .px(9.0)
                        .py(6.0)
                        .gap(1.0)
                        .radius(5.0)
                        .fill(Color::srgb(0xF8F9F8))
                        .border(1.0, Color::srgb(0xE1E5E2))
                        .child(text(title).font(ui_style(7.8, 700.0, false, false)).color(accent));
                    for l in lines {
                        box_el = box_el.child(text(l).font(ui_style(8.2, 400.0, false, false)).color(Color::srgb(0x4E5550)));
                    }
                    nrow = nrow.child(box_el);
                }
                paper = paper.child(nrow);
            }
            if !charts.is_empty() {
                let mut crow = row().w_full().gap(7.0);
                for (title, kind, lc, vc) in charts {
                    crow = crow.child(render_report_chart(title, kind, lc, vc, sheet, &rendered.filtered_rows, accent));
                }
                paper = paper.child(crow);
            }
            for (title, rc, cc, vc, agg) in crosstabs {
                let ct = crate::report_engine::compute_crosstab(sheet, &rendered.filtered_rows, rc, cc, vc, agg);
                let mut box_el = col()
                    .w_full()
                    .px(9.0)
                    .py(6.0)
                    .gap(3.0)
                    .radius(5.0)
                    .fill(Color::srgb(0xF8F9F8))
                    .border(1.0, Color::srgb(0xD5DDD8))
                    .child(text(format!("CROSS-TAB: {}", title.to_ascii_uppercase())).font(ui_style(7.8, 700.0, false, false)).color(accent));
                let mut hdr = row().w_full().gap(4.0).child(text("").w(72.0));
                for cl in ct.col_labels.iter().take(5) {
                    hdr = hdr.child(text(cl.clone()).grow(1.0).font(ui_style(7.8, 700.0, false, false)).color(Color::srgb(0x2F3A34)));
                }
                hdr = hdr.child(text("Total").w(54.0).font(ui_style(7.8, 700.0, false, true)).color(accent));
                box_el = box_el.child(hdr);
                for (ri, rl) in ct.row_labels.iter().take(6).enumerate() {
                    let mut r_el = row().w_full().gap(4.0).child(text(rl.clone()).w(72.0).font(ui_style(7.8, 600.0, false, false)).color(Color::srgb(0x1F2320)));
                    for ci in 0..ct.col_labels.len().min(5) {
                        r_el = r_el.child(text(format!("{:.1}", ct.matrix[ri][ci])).grow(1.0).font(ui_style(7.8, 450.0, false, true)).color(Color::srgb(0x3F4A43)));
                    }
                    r_el = r_el.child(text(format!("{:.1}", ct.row_totals[ri])).w(54.0).font(ui_style(7.8, 700.0, false, true)).color(accent));
                    box_el = box_el.child(r_el);
                }
                box_el = box_el.child(
                    text(format!("Grand Total: {:.2}", ct.grand_total))
                        .font(ui_style(8.2, 700.0, false, true))
                        .color(accent),
                );
                paper = paper.child(box_el);
            }
            for (title, link_col) in subreports {
                let key = rendered
                    .filtered_rows
                    .first()
                    .map(|&r| sheet.display_text(CellPos::new(link_col, r)))
                    .unwrap_or_default();
                let matched = crate::report_engine::filter_subreport_rows(sheet, link_col, &key);
                paper = paper.child(
                    col()
                        .w_full()
                        .px(9.0)
                        .py(6.0)
                        .radius(5.0)
                        .fill(Color::srgb(0xF5F6F4))
                        .border(1.0, Color::srgb(0xDCE1DD))
                        .child(text(format!("SUBREPORT: {title}")).font(ui_style(7.8, 700.0, false, false)).color(accent))
                        .child(text(format!("Linked key '{key}' · {} matching row(s)", matched.len())).font(ui_style(8.0, 450.0, false, false)).color(Color::srgb(0x4E5550))),
                );
            }
            if !report.running_totals.is_empty() {
                let mut rt_row = row().w_full().gap(7.0);
                for rt in &report.running_totals {
                    let vals = crate::report_engine::eval_running_totals(sheet, &rendered.filtered_rows, rt);
                    let last = vals.last().copied().unwrap_or(0.0);
                    rt_row = rt_row.child(
                        col()
                            .grow(1.0)
                            .px(8.0)
                            .py(5.0)
                            .radius(5.0)
                            .fill(accent_soft)
                            .border_sides([0.0, 0.0, 0.0, 3.0], accent)
                            .child(text(format!("RT {} ({})", rt.name, rt.agg.label())).font(ui_style(7.6, 650.0, false, false)).color(Color::srgb(0x6B726D)))
                            .child(text(format!("{last:.2}")).font(ui_style(11.5, 700.0, false, true)).color(accent)),
                    );
                }
                paper = paper.child(rt_row);
            }
            if !report.joins.is_empty() {
                let sql = crate::report_engine::build_joined_sql(&report.joins[0].left_table, &report.joins);
                paper = paper.child(
                    text(format!("SQL: {sql}"))
                        .font(ui_style(7.8, 500.0, false, true))
                        .color(Color::srgb(0x4E5550)),
                );
            }
        }
    }

    // Page Header Band (column headers)
    if let Some(ph) = report.bands.iter().find(|b| b.kind == BandKind::PageHeader && b.visible) {
        let mut hrow = row().w_full().h(21.0).fill(ph.bg.map(Color::srgb).unwrap_or(accent));
        for &c in &detail_cols {
            let h = sheet.display_text(CellPos::new(c, 0));
            let lbl = if h.trim().is_empty() { col_to_letters(c) } else { h };
            let al = if sheet.get_value(CellPos::new(c, 1)).to_number().is_ok() {
                HAlign::Right
            } else {
                HAlign::Left
            };
            let mut cell = el().w(cw).h(21.0).px(5.0).items_center();
            cell = match al {
                HAlign::Right => cell.justify_end(),
                HAlign::Center => cell.justify_center(),
                _ => cell.justify_start(),
            };
            hrow = hrow.child(cell.child(text(lbl).font(ui_style(8.4, 700.0, false, false)).color(Color::srgb(0xFFFFFF)).truncate()));
        }
        paper = paper.child(hrow);
    }

    // Detail + Group Bands
    let mut table = col().w_full();
    let mut zidx = 0usize;
    for line in &page.lines {
        match line {
            RenderedLine::GroupHeader { label, count } => {
                table = table.child(
                    row()
                        .w_full()
                        .h(19.0)
                        .px(6.0)
                        .items_center()
                        .justify_between()
                        .fill(accent_soft)
                        .border_sides([1.2, 0.0, 0.5, 0.0], accent)
                        .child(text(label).font(ui_style(8.6, 700.0, false, false)).color(accent))
                        .child(text(format!("{count} rows")).font(ui_style(7.8, 500.0, false, true)).color(Color::srgb(0x6B726D))),
                );
                zidx = 0;
            }
            RenderedLine::Detail { row_idx, .. } => {
                let bg = if zidx % 2 == 1 { Color::srgb(0xF7F9F7) } else { Color::srgb(0xFFFFFF) };
                let mut trow = row().w_full().h(17.5).fill(bg).border_sides([0.0, 0.0, 0.5, 0.0], Color::srgb(0xE8ECE9));
                for &c in &detail_cols {
                    let pos = CellPos::new(c, *row_idx);
                    let txt = sheet.display_text(pos);
                    let is_num = sheet.get_value(pos).to_number().is_ok();
                    let mut cell = el().w(cw).h(17.5).px(5.0).items_center();
                    cell = if is_num { cell.justify_end() } else { cell.justify_start() };
                    trow = trow.child(cell.child(text(txt).font(ui_style(8.3, 400.0, false, true)).color(Color::srgb(0x1F2320)).truncate()));
                }
                table = table.child(trow);
                zidx += 1;
            }
            RenderedLine::GroupFooter { label, count, agg_values } => {
                let sub = agg_values.first().map(|(_, v)| v.clone()).unwrap_or_default();
                table = table.child(
                    row()
                        .w_full()
                        .h(18.0)
                        .px(6.0)
                        .items_center()
                        .justify_between()
                        .fill(Color::srgb(0xF2F4F2))
                        .border_sides([0.8, 0.0, 1.0, 0.0], Color::srgb(0xCFD6D1))
                        .child(text(format!("Subtotal: {label} ({count})")).font(ui_style(8.1, 650.0, false, false)).color(Color::srgb(0x1F2320)))
                        .child(text(sub).font(ui_style(8.3, 700.0, false, true)).color(accent)),
                );
            }
        }
    }
    paper = paper.child(table);

    // Report Footer
    if page.show_report_footer && !rendered.col_grand_totals.is_empty() {
        let mut g_parts: Vec<String> = Vec::new();
        for &c in &detail_cols {
            if let Some(v) = rendered.col_grand_totals.get(&c) {
                let h = sheet.display_text(CellPos::new(c, 0));
                let lbl = if h.trim().is_empty() { col_to_letters(c) } else { h };
                g_parts.push(format!("{lbl}: {v}"));
            }
        }
        if !g_parts.is_empty() {
            paper = paper.child(
                row()
                    .w_full()
                    .px(8.0)
                    .py(6.0)
                    .radius(5.0)
                    .fill(accent_soft)
                    .border_sides([1.5, 0.0, 0.0, 0.0], accent)
                    .justify_between()
                    .items_center()
                    .child(text("GRAND TOTALS").font(ui_style(8.2, 700.0, false, false)).color(accent))
                    .child(text(g_parts.join("  ·  ")).font(ui_style(8.6, 700.0, false, true)).color(Color::srgb(0x1F2320)).truncate()),
            );
        }
    }

    // Page Footer
    paper = paper.child(
        row()
            .w_full()
            .pt(6.0)
            .mt(4.0)
            .border_sides([0.8, 0.0, 0.0, 0.0], Color::srgb(0xDCE1DD))
            .justify_between()
            .child(text(&rendered.print_date).font(ui_style(7.8, 450.0, false, true)).color(Color::srgb(0x6B726D)))
            .child(text(format!("Records: {}", rendered.filtered_rows.len())).font(ui_style(7.8, 450.0, false, true)).color(Color::srgb(0x6B726D)))
            .child(text(format!("Page {} of {total_pages}", page.page_num)).font(ui_style(7.8, 650.0, false, true)).color(Color::srgb(0x4E5550))),
    );

    col()
        .key("rw-preview-canvas")
        .grow(1.0)
        .h_full()
        .center()
        .padding(14.0)
        .child(paper)
}

fn render_report_chart(
    title: &str,
    kind: ReportChartKind,
    label_col: usize,
    value_col: usize,
    sheet: &Sheet,
    rows: &[usize],
    accent: Color,
) -> El {
    let pts: Vec<(String, f64)> = rows
        .iter()
        .take(6)
        .filter_map(|&r| {
            let v = sheet.get_value(CellPos::new(value_col, r)).to_number().ok()?.max(0.0);
            let l = sheet.display_text(CellPos::new(label_col, r));
            Some((l, v))
        })
        .collect();
    let max_v = pts.iter().map(|(_, v)| *v).fold(0.0_f64, f64::max).max(1.0);
    let palette: &[u32] = &[0x236B42, 0x2563EB, 0xD97706, 0x7C3AED, 0xDC2626, 0x0891B2];

    let body = match kind {
        ReportChartKind::HorizontalBar => {
            let mut list = col().gap(3.0).w_full();
            for (i, (lbl, v)) in pts.iter().enumerate() {
                let frac = (*v / max_v).clamp(0.05, 1.0) as f32;
                let bw = (118.0 * frac).max(6.0);
                list = list.child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .w_full()
                        .child(text(lbl).font(ui_style(7.2, 450.0, false, false)).color(Color::srgb(0x4E5550)).truncate())
                        .child(el().w(bw).h(7.5).radius(2.0).fill(Color::srgb(palette[i % palette.len()])))
                        .child(text(format!("{v:.0}")).font(ui_style(7.0, 600.0, false, true)).color(Color::srgb(0x1F2320))),
                );
            }
            list
        }
        ReportChartKind::Bar => {
            let mut bars = row().gap(5.0).items_end().h(64.0).w_full().justify_center();
            for (i, (_lbl, v)) in pts.iter().enumerate() {
                let bh = (52.0 * (*v / max_v)).max(4.0) as f32;
                bars = bars.child(
                    el()
                        .w(18.0)
                        .h(bh)
                        .radius(2.0)
                        .fill(if i == 0 { accent } else { Color::srgb(palette[i % palette.len()]) }),
                );
            }
            bars
        }
        ReportChartKind::Line => {
            let mut shp = Shape::new();
            let w = 180.0_f32;
            let h = 58.0_f32;
            if pts.len() >= 2 {
                let mut line_pts: Vec<[f32; 2]> = Vec::new();
                for (i, (_, v)) in pts.iter().enumerate() {
                    let x = 6.0 + (w - 12.0) * (i as f32 / (pts.len() - 1) as f32);
                    let y = h - 6.0 - (h - 14.0) * (*v / max_v) as f32;
                    line_pts.push([x, y]);
                }
                for &[px, py] in &line_pts {
                    let segs = 12usize;
                    let dot: Vec<[f32; 2]> = (0..segs)
                        .map(|k| {
                            let ang = (k as f32 / segs as f32) * std::f32::consts::TAU;
                            [px + ang.cos() * 2.8, py + ang.sin() * 2.8]
                        })
                        .collect();
                    shp = shp.fill(dot, accent);
                }
                shp = shp.stroke(line_pts, 2.0, accent);
            }
            el().w(w).h(h).child(canvas(shp).size(w, h))
        }
        ReportChartKind::Pie => {
            let sum: f64 = pts.iter().map(|(_, v)| *v).sum::<f64>().max(1.0);
            let mut shp = Shape::new();
            let mut start = -std::f32::consts::FRAC_PI_2;
            let cx = 36.0_f32;
            let cy = 32.0_f32;
            let r = 24.0_f32;
            for (i, (_, v)) in pts.iter().enumerate() {
                let sweep = ((*v / sum) as f32) * std::f32::consts::TAU;
                if sweep > 0.02 {
                    let steps = ((sweep / 0.14).ceil() as usize).max(4);
                    let mut wedge = Vec::with_capacity(steps + 2);
                    wedge.push([cx, cy]);
                    for k in 0..=steps {
                        let a = start + sweep * (k as f32 / steps as f32);
                        wedge.push([cx + a.cos() * r, cy + a.sin() * r]);
                    }
                    shp = shp.fill(wedge, Color::srgb(palette[i % palette.len()]));
                }
                start += sweep;
            }
            let mut legend = col().gap(1.5);
            for (i, (lbl, v)) in pts.iter().take(4).enumerate() {
                let pct = (*v / sum) * 100.0;
                legend = legend.child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(Color::srgb(palette[i % palette.len()])))
                        .child(text(format!("{lbl} {pct:.0}%")).font(ui_style(7.0, 450.0, false, true)).color(Color::srgb(0x4E5550)).truncate()),
                );
            }
            row().gap(6.0).items_center().child(canvas(shp).size(72.0, 64.0)).child(legend)
        }
    };

    col()
        .grow(1.0)
        .px(8.0)
        .py(6.0)
        .gap(4.0)
        .radius(5.0)
        .fill(Color::srgb(0xFFFFFF))
        .border(1.0, Color::srgb(0xE1E5E2))
        .child(text(title).font(ui_style(8.0, 700.0, false, false)).color(accent))
        .child(body)
}

fn design_canvas(
    s: &AppState,
    report: &ReportDef,
    _sheet: &Sheet,
    accent: Color,
    accent_soft: Color,
) -> El {
    let sel_band = s.report_sel_band;
    let sel_ctrl = s.report_sel_ctrl;
    let mut bands_col = col().w_full().gap(4.0);

    for band in &report.bands {
        let bid = band.id;
        let is_sel_b = sel_band == Some(bid);
        let mut strip = row()
            .w_full()
            .gap(4.0)
            .px(6.0)
            .py(6.0)
            .items_center()
            .radius(4.0)
            .fill(if band.visible { Color::srgb(0xFFFFFF) } else { Color::srgb(0xEEF0EE) })
            .border(if is_sel_b { 1.5 } else { 1.0 }, if is_sel_b { accent } else { Color::srgb(0xD5DAD6) });

        if band.controls.is_empty() {
            strip = strip.child(
                text(format!("{} — click a field on the right to drop it here", band.kind.label()))
                    .font(ui_style(9.4, 400.0, true, false))
                    .color(Color::srgb(0x8D958F)),
            );
        } else {
            for ctrl in band.controls.iter().take(6) {
                let cid = ctrl.id;
                let is_sel_c = sel_ctrl == Some((bid, cid));
                strip = strip.child(
                    el()
                        .key(format!("rw-dc-{bid}-{cid}"))
                        .px(7.0)
                        .py(4.0)
                        .radius(3.0)
                        .fill(if is_sel_c { accent_soft } else { Color::srgb(0xF5F7F5) })
                        .border(if is_sel_c { 1.5 } else { 1.0 }, if is_sel_c { Color::srgb(0x2563EB) } else { Color::srgb(0xCFD6D1) })
                        .on_press(move |s: &mut AppState| s.select_report_control(bid, cid))
                        .child(
                            text(ctrl.kind.short_label())
                                .font(ui_style(9.2, if ctrl.bold { 700.0 } else { 500.0 }, ctrl.italic, false))
                                .color(Color::srgb(0x1F2320))
                                .truncate(),
                        ),
                );
            }
        }

        bands_col = bands_col.child(
            row()
                .key(format!("rw-band-{bid}"))
                .w_full()
                .gap(6.0)
                .items_center()
                .on_press(move |s: &mut AppState| s.select_report_band(bid))
                .child(
                    row()
                        .w(68.0)
                        .h(30.0)
                        .px(6.0)
                        .items_center()
                        .justify_between()
                        .radius(4.0)
                        .fill(if is_sel_b { accent } else { Color::srgb(0xDCE1DE) })
                        .child(
                            text(band.kind.short_code())
                                .font(ui_style(9.6, 700.0, false, true))
                                .color(if is_sel_b { Color::srgb(0xFFFFFF) } else { Color::srgb(0x1F2320) }),
                        )
                        .child(
                            el()
                                .size(16.0, 16.0)
                                .center()
                                .radius(3.0)
                                .on_press(move |s: &mut AppState| s.toggle_report_band_visible(bid))
                                .child(
                                    icon(
                                        if band.visible { &icons::EYE_OFF } else { &icons::GRID },
                                        10.0,
                                    )
                                    .color(if is_sel_b { Color::srgb(0xFFFFFF) } else { Color::srgb(0x6B726D) }),
                                ),
                        ),
                )
                .child(strip.grow(1.0)),
        );
    }

    // Selected-band insert toolbar & Crystal Formula Translator bar
    let translated = translate_crystal_formula(&s.report_formula_edit.text);
    let insert_bar = row()
        .w_full()
        .gap(5.0)
        .items_center()
        .child(text("Add to band:").font(ui_style(9.8, 600.0, false, false)).color(Color::srgb(0xFFFFFF)))
        .child(top_btn("rw-add-lbl", "+ Label").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Label { text: "Heading".into() })))
        .child(top_btn("rw-add-rule", "+ Rule").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Rule)))
        .child(top_btn("rw-add-note", "+ Note").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::NoteBox { title: "NOTE".into(), body: "Custom report commentary.".into() })))
        .child(top_btn("rw-add-kpi", "+ KPI").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::SummaryBox { title: "Total".into(), col: s.active.col, agg: ReportAgg::Sum })))
        .child(top_btn("rw-add-chart", "+ Chart").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Chart { title: "Chart".into(), kind: ReportChartKind::Bar, label_col: 0, value_col: s.active.col.max(1) })))
        .child(top_btn("rw-add-bc39", "+ 3of9").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "Barcode".into(), kind: crate::barcode::BarcodeKind::Code39, value: "ABC-123".into() })))
        .child(top_btn("rw-add-bc128", "+ 128").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "Barcode".into(), kind: crate::barcode::BarcodeKind::Code128, value: "Omabinder-2026".into() })))
        .child(top_btn("rw-add-qr", "+ QR").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "QR Code".into(), kind: crate::barcode::BarcodeKind::QrCode, value: "https://wcoy7.github.io/omabinder/".into() })))
        .child(top_btn("rw-add-ean13", "+ EAN-13").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "EAN-13".into(), kind: crate::barcode::BarcodeKind::Ean13, value: "400638133393".into() })))
        .child(top_btn("rw-add-upca", "+ UPC-A").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "UPC-A".into(), kind: crate::barcode::BarcodeKind::UpcA, value: "03600029145".into() })))
        .child(top_btn("rw-add-itf14", "+ ITF-14").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "ITF-14".into(), kind: crate::barcode::BarcodeKind::Itf14, value: "1001234567890".into() })))
        .child(top_btn("rw-add-codabar", "+ Codabar").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "Codabar".into(), kind: crate::barcode::BarcodeKind::Codabar, value: "12345-67".into() })))
        .child(top_btn("rw-add-dm", "+ DM").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "Data Matrix".into(), kind: crate::barcode::BarcodeKind::DataMatrix, value: "SN-1234".into() })))
        .child(top_btn("rw-add-pdf417", "+ PDF417").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "PDF417".into(), kind: crate::barcode::BarcodeKind::Pdf417, value: "Omabinder".into() })))
        .child(top_btn("rw-add-aztec", "+ Aztec").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Barcode { label: "Aztec".into(), kind: crate::barcode::BarcodeKind::Aztec, value: "PASS-42".into() })))
        .child(top_btn("rw-add-crosstab", "+ CrossTab").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::CrossTab { title: "Cross-Tab".into(), row_col: 0, col_col: 1, value_col: s.active.col.max(1), agg: ReportAgg::Sum })))
        .child(top_btn("rw-add-subrep", "+ Subreport").on_press(|s: &mut AppState| s.add_report_control(ReportControlKind::Subreport { report_id: 1, title: "Subreport".into(), link_parent_col: 0, link_child_col: 0 })))
        .child(top_btn("rw-add-rt", "+ RunTotal").on_press(|s: &mut AppState| s.add_report_running_total()))
        .child(top_btn("rw-add-grp", "+ Group").on_press(|s: &mut AppState| s.add_nested_report_group()))
        .child(top_btn("rw-auto-join", "UDM Joins").on_press(|s: &mut AppState| s.suggest_report_joins_from_udm()))
        .child(top_btn("rw-snap-grid", "Snap Grid").on_press(|s: &mut AppState| s.toggle_report_snap_grid()))
        .child(top_btn("rw-pos-l", "←").on_press(|s: &mut AppState| s.nudge_selected_report_control(-8.0, 0.0, 0.0, 0.0)))
        .child(top_btn("rw-pos-r", "→").on_press(|s: &mut AppState| s.nudge_selected_report_control(8.0, 0.0, 0.0, 0.0)))
        .child(top_btn("rw-pos-u", "↑").on_press(|s: &mut AppState| s.nudge_selected_report_control(0.0, -8.0, 0.0, 0.0)))
        .child(top_btn("rw-pos-d", "↓").on_press(|s: &mut AppState| s.nudge_selected_report_control(0.0, 8.0, 0.0, 0.0)))
        .child(top_btn("rw-sz-w-", "W−").on_press(|s: &mut AppState| s.nudge_selected_report_control(0.0, 0.0, -16.0, 0.0)))
        .child(top_btn("rw-sz-w+", "W+").on_press(|s: &mut AppState| s.nudge_selected_report_control(0.0, 0.0, 16.0, 0.0)))
        .child(top_btn("rw-vec-pdf", "Vector PDF").on_press(|s: &mut AppState| s.export_report_vector_pdf()))
        .child(top_btn("rw-bc-fmt", "Barcode Format").on_press(|s: &mut AppState| s.cycle_selected_barcode_kind()))
        .child(top_btn("rw-bc-val", "Set BC Value").on_press(|s: &mut AppState| s.update_selected_barcode_value()))
        .child(top_btn("rw-del-ctrl", "Remove Sel").on_press(|s: &mut AppState| s.delete_selected_report_control()));

    let translator_bar = col()
        .w_full()
        .padding(8.0)
        .gap(4.0)
        .radius(6.0)
        .fill(Color::srgb(0xFFFFFF))
        .border(1.0, Color::srgb(0xCFD5D0))
        .child(
            text("Crystal Formula Translator → Omabinder")
                .font(ui_style(9.8, 700.0, false, false))
                .color(accent),
        )
        .child(
            row()
                .w_full()
                .h(26.0)
                .px(7.0)
                .items_center()
                .radius(4.0)
                .fill(Color::srgb(0xF6F7F5))
                .border(1.0, Color::srgb(0xDCE1DD))
                .child(
                    text_input(&s.report_formula_edit, ui_style(10.2, 500.0, false, false))
                        .key("rw-fx-input")
                        .single_line()
                        .grow(1.0)
                        .color(Color::srgb(0x1F2320))
                        .spans(formula_expr_spans(&s.report_formula_edit.text, false))
                        .placeholder(r#"e.g. if {Cost} > 100 then "High" else "Low""#, Color::srgb(0x8D958F))
                        .label("Crystal formula input")
                        .on_edit(|s: &mut AppState| &mut s.report_formula_edit),
                ),
        )
        .child(
            text(if translated.is_empty() {
                "Result appears here live".into()
            } else {
                format!("→ {translated}")
            })
            .font(ui_style(10.0, 600.0, false, true))
            .color(accent),
        );

    col()
        .key("rw-design-canvas")
        .grow(1.0)
        .h_full()
        .padding(14.0)
        .gap(10.0)
        .child(insert_bar)
        .child(
            col()
                .w_full()
                .padding(12.0)
                .gap(6.0)
                .radius(8.0)
                .fill(Color::srgb(0xF1F3F1))
                .border(1.0, Color::srgb(0xCFD5D0))
                .child(
                    text(format!("{} — Banded Designer", report.title))
                        .font(ui_style(11.4, 700.0, false, false))
                        .color(Color::srgb(0x1F2320)),
                )
                .child(bands_col),
        )
        .child(translator_bar)
}

fn sql_canvas(s: &AppState, sheet: &Sheet, accent: Color, accent_soft: Color) -> El {
    let dark_editor = true;
    let spans = sql_spans(&s.report_sql_edit.text, dark_editor);
    let src_name = s.active_ds_name();
    let (columns, rows, message, error) = if s.active_data_source_id.is_some() {
        if let Some(ds) = &s.active_ext_dataset {
            (ds.columns.clone(), ds.rows.clone(), ds.message.clone(), ds.error.clone())
        } else {
            (Vec::new(), Vec::new(), "Click \"Run Query\" to execute against the connected database.".into(), None)
        }
    } else {
        let r = execute_sql_query(&s.report_sql_edit.text, sheet);
        (r.columns, r.rows, r.message, r.error)
    };

    let mono = TextStyle {
        size: 12.2,
        weight: 450.0,
        family: Family::Mono,
        line_height: 18.0,
        tracking: 0.0,
        variations: "",
        features: "'tnum' 1",
        optical_size: OpticalSize::Auto,
        italic: false,
    };

    let preset_bar = row()
        .w_full()
        .gap(5.0)
        .items_center()
        .justify_between()
        .child(
            row()
                .gap(5.0)
                .items_center()
                .child(top_btn("rw-sql-src", &src_name).on_press(|s: &mut AppState| s.open_data_sources_modal()))
                .child(top_btn("rw-sql-all", "SELECT *").on_press(|s: &mut AppState| s.set_sql_preset("all")))
                .child(top_btn("rw-sql-top5", "Top 5").on_press(|s: &mut AppState| s.set_sql_preset("top5")))
                .child(top_btn("rw-sql-agg", "Summary").on_press(|s: &mut AppState| s.set_sql_preset("agg")))
                .child(
                    el()
                        .key("rw-sql-run")
                        .h(26.0)
                        .px(10.0)
                        .center()
                        .radius(5.0)
                        .fill(accent)
                        .hover(Color::srgb(0x165332))
                        .on_press(|s: &mut AppState| s.run_report_sql_query())
                        .child(text("▶ Run Query").font(ui_style(10.4, 700.0, false, false)).color(Color::srgb(0xFFFFFF))),
                )
                .child(top_btn("rw-sql-to-sheet", "→ Sheet").on_press(|s: &mut AppState| s.import_ext_dataset_to_sheet())),
        )
        .child(
            text(if let Some(err) = &error {
                err.clone()
            } else {
                message.clone()
            })
            .font(ui_style(9.6, 600.0, false, true))
            .color(if error.is_some() { Color::srgb(0xFCA5A5) } else { Color::srgb(0xBBF7D0) })
            .truncate(),
        );

    let editor_box = col()
        .key("rw-sql-editor")
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(8.0)
        .fill(Color::srgb(0x181C1A))
        .border(1.0, Color::srgb(0x313834))
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text("RAW SQL QUERY EDITOR · LIVE SYNTAX HIGHLIGHTING")
                        .font(ui_style(8.6, 700.0, false, false))
                        .color(Color::srgb(0x9AA39D)),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(text("Keywords").font(ui_style(8.4, 600.0, false, false)).color(Color::srgb(0x60A5FA)))
                        .child(text("Functions").font(ui_style(8.4, 600.0, false, false)).color(Color::srgb(0xC084FC)))
                        .child(text("Strings").font(ui_style(8.4, 600.0, false, false)).color(Color::srgb(0x4ADE80)))
                        .child(text("Numbers").font(ui_style(8.4, 600.0, false, false)).color(Color::srgb(0xFBBF24)))
                        .child(text("Fields").font(ui_style(8.4, 600.0, false, false)).color(Color::srgb(0x2DD4BF))),
                ),
        )
        .child(
            el()
                .w_full()
                .min_h(136.0)
                .padding(10.0)
                .radius(6.0)
                .fill(Color::srgb(0x101311))
                .border(1.0, Color::srgb(0x29302C))
                .child(
                    text_input(&s.report_sql_edit, mono)
                        .key("rw-sql-input")
                        .w_full()
                        .min_h(116.0)
                        .color(Color::srgb(0xE6ECE8))
                        .spans(spans)
                        .placeholder("SELECT * FROM table LIMIT 200", Color::srgb(0x6B726D))
                        .label("Raw SQL query editor")
                        .on_edit(|s: &mut AppState| &mut s.report_sql_edit),
                ),
        );

    let mut table_card = col()
        .key("rw-sql-results")
        .grow(1.0)
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(8.0)
        .fill(Color::srgb(0xFFFFFF))
        .border(1.0, Color::srgb(0xCFD5D0))
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(text("Live Query Results").font(ui_style(11.0, 700.0, false, false)).color(accent))
                .child(text(format!("{} column(s) · {} row(s)", columns.len(), rows.len())).font(ui_style(9.6, 500.0, false, true)).color(Color::srgb(0x6B726D))),
        );

    if let Some(err) = error {
        table_card = table_card.child(
            el()
                .w_full()
                .padding(10.0)
                .radius(6.0)
                .fill(Color::srgb(0xFEF2F2))
                .child(text(err).font(ui_style(10.4, 500.0, false, false)).color(Color::srgb(0xB91C1C))),
        );
    } else if !columns.is_empty() {
        let cw = (590.0 / columns.len().max(1) as f32).max(60.0);
        let mut hrow = row().w_full().h(24.0).fill(accent).radius(3.0);
        for col_name in &columns {
            hrow = hrow.child(
                el()
                    .w(cw)
                    .h(24.0)
                    .px(7.0)
                    .items_center()
                    .child(text(col_name).font(ui_style(9.6, 700.0, false, false)).color(Color::srgb(0xFFFFFF)).truncate()),
            );
        }
        table_card = table_card.child(hrow);
        for (i, rvals) in rows.iter().take(12).enumerate() {
            let mut trow = row()
                .w_full()
                .h(22.0)
                .fill(if i % 2 == 1 { Color::srgb(0xF6F8F6) } else { Color::srgb(0xFFFFFF) })
                .border_sides([0.0, 0.0, 0.5, 0.0], Color::srgb(0xE5E9E6));
            for val in rvals {
                trow = trow.child(
                    el()
                        .w(cw)
                        .h(22.0)
                        .px(7.0)
                        .items_center()
                        .child(text(val).font(ui_style(9.4, 450.0, false, true)).color(Color::srgb(0x1F2320)).truncate()),
                );
            }
            table_card = table_card.child(trow);
        }
        if rows.is_empty() {
            table_card = table_card.child(
                el()
                    .w_full()
                    .padding(10.0)
                    .radius(5.0)
                    .fill(accent_soft)
                    .child(text("Query succeeded with 0 matching rows.").font(ui_style(10.2, 500.0, false, false)).color(accent)),
            );
        }
    }

    col()
        .key("rw-sql-canvas")
        .grow(1.0)
        .h_full()
        .padding(14.0)
        .gap(10.0)
        .child(preset_bar)
        .child(editor_box)
        .child(table_card)
}

fn data_sources_modal(s: &AppState, accent: Color, accent_soft: Color) -> El {
    let mut left_list = col().w(190.0).h_full().gap(4.0).padding(10.0).fill(Color::srgb(0xF6F7F5)).border_sides([0.0, 1.0, 0.0, 0.0], Color::srgb(0xDDE1DE));
    left_list = left_list.child(text("SAVED SOURCES").font(ui_style(8.6, 700.0, false, false)).color(Color::srgb(0x6B726D)));
    let sheet_active = s.active_data_source_id.is_none();
    left_list = left_list.child(
        row()
            .key("ds-use-sheet")
            .w_full()
            .px(8.0)
            .py(6.0)
            .items_center()
            .justify_between()
            .radius(5.0)
            .fill(if sheet_active { accent_soft } else { Color::TRANSPARENT })
            .hover(accent_soft)
            .on_press(|s: &mut AppState| {
                s.bind_active_sheet_to_report();
                s.close_data_sources_modal();
            })
            .child(text("Active Sheet").font(ui_style(10.6, 650.0, false, false)).color(Color::srgb(0x1F2320)))
            .child(text(if sheet_active { "●" } else { "" }).font(ui_style(9.0, 700.0, false, false)).color(accent)),
    );
    for cfg in &s.data_sources {
        let id = cfg.id;
        let sel = s.ds_selected_id == Some(id);
        let bound = s.active_data_source_id == Some(id);
        left_list = left_list.child(
            row()
                .key(format!("ds-prof-{id}"))
                .w_full()
                .px(8.0)
                .py(5.0)
                .items_center()
                .justify_between()
                .radius(5.0)
                .fill(if sel { Color::srgb(0xFFFFFF) } else { Color::TRANSPARENT })
                .border(if sel { 1.0 } else { 0.0 }, accent)
                .hover(accent_soft)
                .on_press(move |s: &mut AppState| s.select_ds_profile(id))
                .child(
                    col()
                        .gap(1.0)
                        .child(text(&cfg.name).font(ui_style(10.4, 600.0, false, false)).color(Color::srgb(0x1F2320)).truncate())
                        .child(text(cfg.kind.label()).font(ui_style(8.6, 500.0, false, false)).color(Color::srgb(0x6B726D))),
                )
                .child(text(if bound { "●" } else { "" }).font(ui_style(9.0, 700.0, false, false)).color(accent)),
        );
    }
    left_list = left_list.child(el().grow(1.0)).child(
        row()
            .gap(4.0)
            .child(
                el()
                    .key("ds-new-btn")
                    .grow(1.0)
                    .h(26.0)
                    .center()
                    .radius(5.0)
                    .fill(accent)
                    .on_press(|s: &mut AppState| {
                        let k = s.ds_kind;
                        s.new_ds_profile(k);
                    })
                    .child(text("+ New").font(ui_style(10.4, 650.0, false, false)).color(Color::srgb(0xFFFFFF))),
            )
            .child(
                el()
                    .key("ds-del-btn")
                    .h(26.0)
                    .px(8.0)
                    .center()
                    .radius(5.0)
                    .fill(Color::srgb(0xFFFFFF))
                    .border(1.0, Color::srgb(0xCFD5D0))
                    .on_press(|s: &mut AppState| s.delete_selected_ds())
                    .child(text("Del").font(ui_style(10.2, 500.0, false, false)).color(Color::srgb(0xB91C1C))),
            ),
    );

    let mut kind_row = row().w_full().gap(4.0);
    for &k in DataSourceKind::ALL {
        let active = s.ds_kind == k;
        kind_row = kind_row.child(
            el()
                .key(format!("ds-kind-{}", k.label()))
                .h(24.0)
                .px(7.0)
                .center()
                .radius(4.0)
                .fill(if active { accent } else { Color::srgb(0xF1F3F1) })
                .border(1.0, if active { accent } else { Color::srgb(0xD5DAD6) })
                .on_press(move |s: &mut AppState| s.set_ds_draft_kind(k))
                .child(text(k.label()).font(ui_style(9.6, if active { 700.0 } else { 500.0 }, false, false)).color(if active { Color::srgb(0xFFFFFF) } else { Color::srgb(0x1F2320) })),
        );
    }

    let form_field = |key: &'static str, lbl: &'static str, te: &rune::TextEdit, ph: &'static str, on_edit: fn(&mut AppState) -> &mut rune::TextEdit| {
        col()
            .w_full()
            .min_w(0.0)
            .gap(2.0)
            .child(text(lbl).font(ui_style(9.2, 650.0, false, false)).color(Color::srgb(0x4E5550)))
            .child(
                row()
                    .w_full()
                    .min_w(0.0)
                    .h(26.0)
                    .px(8.0)
                    .items_center()
                    .radius(5.0)
                    .fill(Color::srgb(0xFFFFFF))
                    .border(1.0, Color::srgb(0xCFD5D0))
                    .child(
                        text_input(te, ui_style(10.8, 400.0, false, false))
                            .key(key)
                            .single_line()
                            .grow(1.0)
                            .min_w(0.0)
                            .color(Color::srgb(0x1F2320))
                            .placeholder(ph, Color::srgb(0x8D958F))
                            .label(lbl)
                            .on_edit(on_edit),
                    ),
            )
    };

    let show_browse = matches!(s.ds_kind, DataSourceKind::Sqlite | DataSourceKind::RestJsonCsv);
    let mut form = col()
        .w(590.0)
        .h_full()
        .padding(16.0)
        .gap(9.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(text("Database Expert / Data Sources").font(ui_style(14.0, 700.0, false, false)).color(Color::srgb(0x1F2320)))
                .child(
                    el()
                        .key("ds-close")
                        .size(24.0, 24.0)
                        .center()
                        .radius(4.0)
                        .hover(Color::srgb(0xF1F3F1))
                        .on_press(|s: &mut AppState| s.close_data_sources_modal())
                        .child(icon(&icons::CLOSE, 12.0).color(Color::srgb(0x6B726D))),
                ),
        )
        .child(kind_row)
        .child(form_field("ds-name", "Connection Name", &s.ds_name_edit, "e.g. Production Sales DB", |s| &mut s.ds_name_edit))
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(6.0)
                .items_end()
                .child(
                    col()
                        .w(if show_browse { 478.0 } else { 558.0 })
                        .min_w(0.0)
                        .child(form_field("ds-target", "File Path / Host:Port / DSN / URL", &s.ds_target_edit, s.ds_kind.target_hint(), |s| &mut s.ds_target_edit)),
                )
                .child(if show_browse {
                    el()
                        .key("ds-browse")
                        .w(74.0)
                        .h(26.0)
                        .center()
                        .radius(5.0)
                        .fill(Color::srgb(0xF1F3F1))
                        .border(1.0, Color::srgb(0xCFD5D0))
                        .on_press(|s: &mut AppState| s.pick_ds_file_dialog())
                        .child(text("Browse…").font(ui_style(10.2, 600.0, false, false)).color(Color::srgb(0x1F2320)))
                } else {
                    el().w(0.0).h(0.0)
                }),
        );

    if s.ds_kind.needs_auth() {
        form = form.child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(col().w(180.0).child(form_field("ds-db", "Database", &s.ds_db_edit, "e.g. analytics", |s| &mut s.ds_db_edit)))
                .child(col().w(180.0).child(form_field("ds-user", "Username", &s.ds_user_edit, "e.g. sa / postgres", |s| &mut s.ds_user_edit)))
                .child(col().w(182.0).child(form_field("ds-pass", "Password (RAM only)", &s.ds_pass_edit, "Never saved", |s| &mut s.ds_pass_edit))),
        );
    }

    form = form.child(
        col()
            .gap(1.0)
            .child(
                text("Security: Passwords stay in memory for this session only and are never written to disk.")
                    .font(ui_style(8.9, 450.0, false, false))
                    .color(Color::srgb(0x6B726D)),
            )
            .child(
                text("Write statements (DROP / DELETE / UPDATE / INSERT / ALTER) are blocked automatically.")
                    .font(ui_style(8.9, 450.0, false, false))
                    .color(Color::srgb(0x6B726D)),
            ),
    );

    if let Some(msg) = &s.ds_status_msg {
        form = form.child(
            el()
                .w_full()
                .px(10.0)
                .py(6.0)
                .radius(5.0)
                .fill(if s.ds_status_err { Color::srgb(0xFEF2F2) } else { accent_soft })
                .child(text(msg).font(ui_style(10.2, 600.0, false, false)).color(if s.ds_status_err { Color::srgb(0xB91C1C) } else { accent })),
        );
    }

    form = form.child(el().grow(1.0)).child(
        row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .child(
                el()
                    .key("ds-test")
                    .h(30.0)
                    .px(12.0)
                    .center()
                    .radius(6.0)
                    .fill(Color::srgb(0xF1F3F1))
                    .border(1.0, Color::srgb(0xCFD5D0))
                    .on_press(|s: &mut AppState| s.test_ds_draft())
                    .child(text("Test Connection").font(ui_style(10.8, 600.0, false, false)).color(Color::srgb(0x1F2320))),
            )
            .child(
                el()
                    .key("ds-connect")
                    .h(30.0)
                    .px(14.0)
                    .center()
                    .radius(6.0)
                    .fill(accent)
                    .on_press(|s: &mut AppState| s.connect_and_bind_ds())
                    .child(text("Connect & Use in Report").font(ui_style(10.8, 700.0, false, false)).color(Color::srgb(0xFFFFFF))),
            ),
    );

    el()
        .key("ds-modal-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x70))
        .on_press(|s: &mut AppState| s.close_data_sources_modal())
        .child(
            row()
                .key("ds-modal")
                .w(780.0)
                .h(410.0)
                .radius(10.0)
                .fill(Color::srgb(0xFFFFFF))
                .border(1.0, Color::srgb(0xCBD2CE))
                .on_press(|_s: &mut AppState| {})
                .child(left_list)
                .child(form),
        )
}

fn field_explorer_tree(s: &AppState, sheet: &Sheet, accent: Color, accent_soft: Color) -> El {
    let mut tree = col().w_full().gap(2.0);
    if !s.active_ext_tables.is_empty() {
        tree = tree.child(
            text("DATABASE TABLES")
                .font(ui_style(8.6, 700.0, false, false))
                .color(accent),
        );
        for tbl in s.active_ext_tables.iter().take(6) {
            let tname = tbl.name.clone();
            tree = tree.child(
                row()
                    .key(format!("rw-tbl-{tname}"))
                    .w_full()
                    .h(21.0)
                    .px(6.0)
                    .gap(4.0)
                    .items_center()
                    .radius(4.0)
                    .hover(accent_soft)
                    .on_press(move |s: &mut AppState| s.load_ds_table_to_report(tname.clone()))
                    .child(text("▤").font(ui_style(9.4, 700.0, false, false)).color(accent))
                    .child(text(&tbl.name).font(ui_style(9.8, 550.0, false, false)).color(Color::srgb(0x1F2320)).truncate()),
            );
        }
        tree = tree.child(el().h(5.0));
    }
    tree = tree.child(
        text("SHEET / DATABASE FIELDS")
            .font(ui_style(8.6, 700.0, false, false))
            .color(accent),
    );
    for c in 0..sheet.col_count.min(8) {
        if !sheet.col_has_any_data(c) {
            continue;
        }
        let h = sheet.display_text(CellPos::new(c, 0));
        let lbl = if h.trim().is_empty() {
            col_to_letters(c)
        } else {
            format!("{} · {}", col_to_letters(c), h.trim())
        };
        tree = tree.child(
            row()
                .key(format!("rw-fld-{c}"))
                .w_full()
                .h(22.0)
                .px(6.0)
                .gap(5.0)
                .items_center()
                .radius(4.0)
                .hover(accent_soft)
                .on_press(move |s: &mut AppState| s.add_report_control(ReportControlKind::Field { col: c }))
                .child(text("•").font(ui_style(10.0, 700.0, false, false)).color(accent))
                .child(text(lbl).font(ui_style(10.2, 450.0, false, false)).color(Color::srgb(0x1F2320)).truncate()),
        );
    }

    tree = tree.child(el().h(6.0)).child(
        text("SPECIAL FIELDS")
            .font(ui_style(8.6, 700.0, false, false))
            .color(accent),
    );
    for &sk in SpecialFieldKind::ALL.iter().take(6) {
        tree = tree.child(
            row()
                .key(format!("rw-sf-{}", sk.label()))
                .w_full()
                .h(21.0)
                .px(6.0)
                .items_center()
                .radius(4.0)
                .hover(accent_soft)
                .on_press(move |s: &mut AppState| s.add_report_control(ReportControlKind::SpecialField(sk)))
                .child(text(sk.label()).font(ui_style(10.0, 450.0, false, false)).color(Color::srgb(0x4E5550)).truncate()),
        );
    }

    tree
}

fn report_explorer_tree(s: &AppState, report: &ReportDef, _accent: Color, accent_soft: Color) -> El {
    let mut tree = col().w_full().gap(2.0);
    for band in &report.bands {
        let bid = band.id;
        let active = s.report_sel_band == Some(bid);
        tree = tree.child(
            row()
                .key(format!("rw-re-b-{bid}"))
                .w_full()
                .h(22.0)
                .px(6.0)
                .items_center()
                .justify_between()
                .radius(4.0)
                .fill(if active { accent_soft } else { Color::TRANSPARENT })
                .hover(accent_soft)
                .on_press(move |s: &mut AppState| s.select_report_band(bid))
                .child(text(band.kind.label()).font(ui_style(10.2, 650.0, false, false)).color(Color::srgb(0x1F2320)).truncate())
                .child(text(format!("{}", band.controls.len())).font(ui_style(9.2, 500.0, false, true)).color(Color::srgb(0x6B726D))),
        );
        for ctrl in band.controls.iter().take(3) {
            let cid = ctrl.id;
            let cs = s.report_sel_ctrl == Some((bid, cid));
            tree = tree.child(
                row()
                    .key(format!("rw-re-c-{bid}-{cid}"))
                    .w_full()
                    .h(19.0)
                    .pl(16.0)
                    .pr(6.0)
                    .items_center()
                    .radius(3.0)
                    .fill(if cs { accent_soft } else { Color::TRANSPARENT })
                    .on_press(move |s: &mut AppState| s.select_report_control(bid, cid))
                    .child(text(ctrl.kind.short_label()).font(ui_style(9.2, 400.0, false, false)).color(Color::srgb(0x4E5550)).truncate()),
            );
        }
    }
    tree
}

fn mode_pill(key: &'static str, label: &'static str, active: bool) -> El {
    el()
        .key(key)
        .h(22.0)
        .px(10.0)
        .center()
        .radius(4.0)
        .fill(if active { Color::srgb(0xFFFFFF) } else { Color::TRANSPARENT })
        .child(
            text(label)
                .font(ui_style(10.6, if active { 700.0 } else { 500.0 }, false, false))
                .color(if active { Color::srgb(0x1F2320) } else { Color::srgb(0xFFFFFF) }),
        )
}

fn barcode_preview_el(kind: crate::barcode::BarcodeKind, value: &str) -> El {
    let mut stripes = row().h(34.0).px(6.0).py(4.0).items_center().fill(Color::srgb(0xFFFFFF));
    match kind {
        crate::barcode::BarcodeKind::Code39 => {
            if let Ok(mods) = crate::barcode::encode_code39(value) {
                for dark in mods.into_iter().take(120) {
                    stripes = stripes.child(el().w(1.5).h_full().fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                }
            }
        }
        crate::barcode::BarcodeKind::Code128 => {
            if let Ok(mods) = crate::barcode::encode_code128(value) {
                for dark in mods.into_iter().take(120) {
                    stripes = stripes.child(el().w(1.5).h_full().fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                }
            }
        }
        crate::barcode::BarcodeKind::Ean13 => {
            if let Ok((mods, _)) = crate::barcode::encode_ean13(value) {
                for dark in mods {
                    stripes = stripes.child(el().w(1.5).h_full().fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                }
            }
        }
        crate::barcode::BarcodeKind::UpcA => {
            if let Ok((mods, _)) = crate::barcode::encode_upca(value) {
                for dark in mods {
                    stripes = stripes.child(el().w(1.5).h_full().fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                }
            }
        }
        crate::barcode::BarcodeKind::Itf14 => {
            if let Ok((mods, _)) = crate::barcode::encode_itf14(value) {
                for dark in mods.into_iter().take(120) {
                    stripes = stripes.child(el().w(1.5).h_full().fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                }
            }
        }
        crate::barcode::BarcodeKind::Codabar => {
            if let Ok((mods, _)) = crate::barcode::encode_codabar(value) {
                for dark in mods.into_iter().take(120) {
                    stripes = stripes.child(el().w(1.5).h_full().fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                }
            }
        }
        _ => {
            let matrix = match kind {
                crate::barcode::BarcodeKind::QrCode => crate::barcode::encode_qr(value).ok(),
                crate::barcode::BarcodeKind::DataMatrix => crate::barcode::encode_datamatrix(value).ok(),
                crate::barcode::BarcodeKind::Pdf417 => crate::barcode::encode_pdf417(value).ok(),
                crate::barcode::BarcodeKind::Aztec => crate::barcode::encode_aztec(value).ok(),
                _ => None,
            };
            if let Some(m) = matrix {
                let mut grid = col().padding(3.0).fill(Color::srgb(0xFFFFFF));
                for r in m.into_iter().take(25) {
                    let mut line = row();
                    for dark in r.into_iter().take(25) {
                        line = line.child(el().size(2.0, 2.0).fill(if dark { Color::srgb(0x111111) } else { Color::srgb(0xFFFFFF) }));
                    }
                    grid = grid.child(line);
                }
                return col()
                    .items_center()
                    .gap(2.0)
                    .child(grid)
                    .child(text(value.to_string()).font(ui_style(8.0, 500.0, false, true)).color(Color::srgb(0x3F4A43)));
            }
        }
    }
    col()
        .items_center()
        .gap(2.0)
        .child(stripes)
        .child(text(value.to_string()).font(ui_style(8.0, 500.0, false, true)).color(Color::srgb(0x3F4A43)))
}

fn top_btn(key: &'static str, label: &str) -> El {
    el()
        .key(key)
        .h(26.0)
        .px(8.0)
        .center()
        .radius(5.0)
        .fill(Color::srgba_u8(255, 255, 255, 0x20))
        .hover(Color::srgba_u8(255, 255, 255, 0x36))
        .child(
            text(label)
                .font(ui_style(10.5, 600.0, false, false))
                .color(Color::srgb(0xFFFFFF)),
        )
}

fn pane_tab(key: &'static str, label: &'static str, active: bool, accent: Color) -> El {
    el()
        .key(key)
        .grow(1.0)
        .h_full()
        .center()
        .fill(if active { Color::srgb(0xFFFFFF) } else { Color::TRANSPARENT })
        .border_sides([0.0, 0.0, if active { 2.0 } else { 0.0 }, 0.0], accent)
        .child(
            text(label)
                .font(ui_style(10.0, if active { 700.0 } else { 500.0 }, false, false))
                .color(if active { accent } else { Color::srgb(0x6B726D) })
                .truncate(),
        )
}
