use crate::formula::{CellPos, col_to_letters};
use crate::icons;
use crate::model::{ChartKind, ChartSpec, CustomTemplate, FILL_COLORS, HAlign, NumberFormat, TEXT_COLORS};
use crate::state::{AppState, PopoverKind};
use rune::tok::{Family, OpticalSize, TextStyle};
use rune::{Color, Cx, El, LineCap, Path, ScrollSpec, Shape, canvas, col, el, icon, row, text, text_input};

// Palette matching the uploaded Apple Notes–inspired mockup
fn c_sidebar_bg() -> Color { Color::srgb(0xF3F4F2) }
fn c_sidebar_selected() -> Color { Color::srgb(0xDCECE0) }
fn c_search_bg() -> Color { Color::srgb(0xE6E8E5) }
fn c_canvas_bg() -> Color { Color::srgb(0xFFFFFF) }
fn c_border() -> Color { Color::srgb(0xE5E7E4) }
fn c_grid_line() -> Color { Color::srgb(0xE8EAE7) }
fn c_header_bg() -> Color { Color::srgb(0xF7F8F6) }
fn c_header_active_bg() -> Color { Color::srgb(0xE2EFE4) }
fn c_accent() -> Color { Color::srgb(0x2E7D4F) }
fn c_accent_text() -> Color { Color::srgb(0x246A3E) }
fn c_accent_pill() -> Color { Color::srgb(0xDCECE0) }
fn c_selection_wash() -> Color { Color::srgba_u8(0x2E, 0x7D, 0x4F, 0x1A) }
fn c_ref_highlight() -> Color { Color::srgb(0x3B82F6) }
fn c_text_primary() -> Color { Color::srgb(0x1B1F1C) }
fn c_text_secondary() -> Color { Color::srgb(0x4E5550) }
fn c_text_muted() -> Color { Color::srgb(0x747C76) }
fn c_toolbar_icon() -> Color { Color::srgb(0x444B46) }
fn c_hover() -> Color { Color::srgba_u8(0x00, 0x00, 0x00, 0x0A) }
fn c_popover_border() -> Color { Color::srgba_u8(0x00, 0x00, 0x00, 0x18) }
fn c_error_text() -> Color { Color::srgb(0xB42318) }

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

const SIDEBAR_WIDTH: f32 = 236.0;
const TOP_BAR_H: f32 = 50.0;
const FORMULA_BAR_H: f32 = 34.0;
const ROW_HDR_W: f32 = 42.0;
const COL_HDR_H: f32 = 26.0;
const ROW_H: f32 = 27.0;

pub fn view(s: &AppState, _cx: &mut Cx<AppState>) -> El {
    let mut root = row()
        .key("root")
        .w_full()
        .h_full()
        .fill(c_canvas_bg());

    if s.sidebar_open {
        root = root.child(sidebar(s));
    }

    root = root.child(main_pane(s));

    if s.popover != PopoverKind::None {
        root = root.child(popover_overlay(s));
    }

    if s.show_new_folder_modal {
        root = root.child(new_folder_modal(s));
    }

    if s.show_templates_modal {
        root = root.child(templates_modal(s));
    }

    root
}

fn sidebar(s: &AppState) -> El {
    let header = row()
        .key("sidebar-header")
        .w_full()
        .h(TOP_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .child(
            if cfg!(target_os = "macos") {
                // Empty space for the native macOS window traffic lights
                el().w(64.0).h(1.0)
            } else {
                row().items_center().pl(4.0).child(
                    text("Notes Sheets")
                        .font(ui_style(13.0, 650.0, false, false))
                        .color(c_text_primary())
                )
            }
        )
        .child(
            row().gap(4.0).items_center()
                .child(
                    icon_btn("btn-sidebar-toggle", &icons::SIDEBAR, 17.0, false, "Toggle sidebar")
                        .on_press(|s: &mut AppState| s.sidebar_open = !s.sidebar_open)
                )
                .child(
                    icon_btn("btn-new-folder", &icons::FOLDER_PLUS, 16.5, false, "New folder")
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_new_folder_modal(tx))
                )
                .child(
                    icon_btn("btn-new-sheet", &icons::COMPOSE, 16.5, false, "New sheet")
                        .on_press(|s: &mut AppState| s.new_sheet())
                )
        );

    let search = row()
        .key("sidebar-search")
        .w_full()
        .h(30.0)
        .px(9.0)
        .gap(6.0)
        .items_center()
        .radius(7.0)
        .fill(c_search_bg())
        .child(icon(&icons::SEARCH, 13.5).color(c_text_muted()))
        .child(
            text_input(&s.search_edit, ui_style(12.5, 400.0, false, false))
                .key("search-input")
                .single_line()
                .grow(1.0)
                .color(c_text_primary())
                .placeholder("Search", c_text_muted())
                .label("Search sheets")
                .on_edit(|s: &mut AppState| &mut s.search_edit)
        );

    let query = s.search_edit.text.clone();
    let temp_tpl_sheet_id = s.editing_template_sheet_id;
    let folder_count = |fid: Option<u64>| -> usize {
        s.workbook
            .sheets
            .iter()
            .filter(|sh| Some(sh.id) != temp_tpl_sheet_id && s.workbook.sheet_matches_folder(sh, fid))
            .count()
    };
    let mut folders_col = col().key("folder-list").w_full().gap(2.0);
    folders_col = folders_col.child(folder_row(
        "folder-all".into(),
        "All Sheets",
        &icons::ALL_SHEETS,
        folder_count(None),
        s.workbook.active_folder.is_none(),
        None,
    ));
    for folder in &s.workbook.folders {
        let fid = folder.id;
        let is_sel = s.workbook.active_folder == Some(fid);
        let ic = if folder.is_smart { &icons::FOLDER_SMART } else { &icons::FOLDER };
        let count = folder_count(Some(fid));
        folders_col = folders_col.child(folder_row(
            format!("folder-{fid}"),
            &folder.name,
            ic,
            count,
            is_sel,
            Some(fid),
        ));
    }

    let mut cards = col().key("sheet-list").w_full().gap(4.0);

    // Pinned first, then others
    let mut indices: Vec<usize> = (0..s.workbook.sheets.len()).collect();
    indices.sort_by_key(|&i| !s.workbook.sheets[i].pinned);

    let mut visible_count = 0usize;
    for idx in indices {
        let sheet = &s.workbook.sheets[idx];
        if Some(sheet.id) == s.editing_template_sheet_id {
            continue;
        }
        if !s.workbook.sheet_matches_folder(sheet, s.workbook.active_folder) {
            continue;
        }
        if !sheet.matches_search(&query) {
            continue;
        }
        visible_count += 1;
        let id = sheet.id;
        let is_active = id == s.workbook.active_id;
        let preview = sheet.preview_text();
        let subtitle = format!("{}  {}", sheet.time_label, preview);

        let card = col()
            .key(format!("sheet-card-{id}"))
            .w_full()
            .px(11.0)
            .py(9.0)
            .gap(2.0)
            .radius(8.0)
            .fill(if is_active { c_sidebar_selected() } else { Color::TRANSPARENT })
            .hover(if is_active { c_sidebar_selected() } else { c_hover() })
            .on_press(move |s: &mut AppState| s.switch_sheet(id))
            .child(
                text(sheet.title.clone())
                    .font(ui_style(13.0, 600.0, false, false))
                    .color(c_text_primary())
                    .truncate()
            )
            .child(
                text(subtitle)
                    .font(ui_style(11.2, 400.0, false, false))
                    .color(if is_active { Color::srgb(0x455347) } else { c_text_muted() })
                    .truncate()
            );

        cards = cards.child(card);
    }

    if visible_count == 0 {
        cards = cards.child(
            el()
                .w_full()
                .py(18.0)
                .center()
                .child(
                    text("No sheets in this folder")
                        .font(ui_style(12.0, 400.0, false, false))
                        .color(c_text_muted())
                )
        );
    }

    let sync_active = s.sync_config.dir.is_some();
    let sync_has_trouble = s.sync_trouble.is_some();
    let sync_label = s.sync_place_label();
    let sync_dot = if sync_has_trouble {
        Some(Color::srgb(0xD97706))
    } else if sync_active {
        Some(c_accent())
    } else {
        None
    };

    let mut sync_btn = row()
        .key("btn-sync")
        .h(26.0)
        .px(7.0)
        .gap(5.0)
        .items_center()
        .radius(6.0)
        .hover(c_hover())
        .on_press(|s: &mut AppState| s.open_sync_menu())
        .child(icon(&icons::CLOUD, 13.0).color(if sync_active { c_accent() } else { c_text_muted() }));
    if let Some(dot) = sync_dot {
        sync_btn = sync_btn.child(el().size(5.5, 5.5).radius(3.0).fill(dot));
    }
    sync_btn = sync_btn.child(
        text(sync_label)
            .font(ui_style(11.4, 500.0, false, false))
            .color(if sync_has_trouble { Color::srgb(0xB45309) } else if sync_active { c_accent_text() } else { c_text_muted() })
    );

    let new_folder_footer = row()
        .key("sidebar-footer")
        .w_full()
        .h(38.0)
        .px(10.0)
        .items_center()
        .justify_between()
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            row()
                .key("btn-templates")
                .h(26.0)
                .px(7.0)
                .gap(5.0)
                .items_center()
                .radius(6.0)
                .hover(c_hover())
                .on_press(|s: &mut AppState| s.open_templates_modal())
                .child(icon(&icons::TEMPLATES, 13.5).color(c_accent()))
                .child(
                    text("Templates")
                        .font(ui_style(12.0, 500.0, false, false))
                        .color(c_accent_text())
                )
        )
        .child(sync_btn);

    col()
        .key("sidebar")
        .w(SIDEBAR_WIDTH)
        .h_full()
        .fill(c_sidebar_bg())
        .border_sides([0.0, 1.0, 0.0, 0.0], c_border())
        .child(header)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(10.0)
                .gap(10.0)
                .child(search)
                .child(folders_col)
                .child(el().w_full().h(1.0).fill(c_border()))
                .child(cards.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
        )
        .child(new_folder_footer)
}

fn main_pane(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let active_style = sheet.get_style(s.active);
    let eff_align = sheet.effective_align(s.active);

    // Top toolbar
    let mut left_header = row().gap(8.0).items_center().grow(1.0).min_w(0.0);
    if !s.sidebar_open {
        if cfg!(target_os = "macos") {
            left_header = left_header.child(el().w(68.0).h(1.0));
        }
        left_header = left_header
            .child(
                icon_btn("btn-sidebar-reopen", &icons::SIDEBAR, 17.0, false, "Show sidebar")
                    .on_press(|s: &mut AppState| s.sidebar_open = true)
            )
            .child(
                icon_btn("btn-new-sheet-collapsed", &icons::COMPOSE, 16.5, false, "New sheet")
                    .on_press(|s: &mut AppState| s.new_sheet())
            )
            .child(el().w(1.0).h(18.0).mx(4.0).fill(c_border()));
    }
    left_header = left_header.child(
        text_input(&s.title_edit, ui_style(14.5, 600.0, false, false))
            .key("sheet-title-input")
            .single_line()
            .grow(1.0)
            .color(c_text_primary())
            .placeholder("Untitled Sheet", c_text_muted())
            .label("Sheet title")
            .on_edit(|s: &mut AppState| &mut s.title_edit)
            .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.sync_title_to_model())
    );

    let format_btn = row()
        .key("btn-format")
        .h(28.0)
        .px(9.0)
        .gap(5.0)
        .items_center()
        .radius(6.0)
        .fill(if s.popover == PopoverKind::FormatMenu { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(c_hover())
        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FormatMenu))
        .child(
            text(active_style.format.label())
                .font(ui_style(12.2, 450.0, false, false))
                .color(c_text_secondary())
        )
        .child(icon(&icons::CHEVRON_DOWN, 12.0).color(c_text_muted()));

    let bold_btn = el()
        .key("btn-bold")
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .fill(if active_style.bold { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active_style.bold { c_accent_pill() } else { c_hover() })
        .label("Bold")
        .on_press(|s: &mut AppState| s.toggle_bold())
        .child(
            text("B")
                .font(ui_style(13.5, 650.0, false, false))
                .color(if active_style.bold { c_accent_text() } else { c_toolbar_icon() })
        );

    let italic_btn = el()
        .key("btn-italic")
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .fill(if active_style.italic { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active_style.italic { c_accent_pill() } else { c_hover() })
        .label("Italic")
        .on_press(|s: &mut AppState| s.toggle_italic())
        .child(
            text("I")
                .font(ui_style(13.5, 450.0, true, false))
                .color(if active_style.italic { c_accent_text() } else { c_toolbar_icon() })
        );

    let tc_color = active_style.text_color.map(Color::srgb).unwrap_or_else(c_text_primary);
    let text_color_btn = col()
        .key("btn-text-color")
        .size(28.0, 28.0)
        .items_center()
        .justify_center()
        .gap(1.0)
        .radius(6.0)
        .fill(if s.popover == PopoverKind::TextColor { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(c_hover())
        .label("Text color")
        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::TextColor))
        .child(text("A").font(ui_style(12.2, 550.0, false, false)).color(c_toolbar_icon()))
        .child(el().w(12.0).h(2.0).radius(1.0).fill(tc_color));

    let fill_btn = icon_btn(
        "btn-fill-color",
        &icons::FILL_BUCKET,
        15.0,
        s.popover == PopoverKind::FillColor,
        "Fill color",
    )
    .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FillColor));

    let align_l = icon_btn(
        "btn-align-left",
        &icons::ALIGN_LEFT,
        15.0,
        eff_align == HAlign::Left,
        "Align left",
    )
    .on_press(|s: &mut AppState| s.set_align(HAlign::Left));

    let align_c = icon_btn(
        "btn-align-center",
        &icons::ALIGN_CENTER,
        15.0,
        eff_align == HAlign::Center,
        "Align center",
    )
    .on_press(|s: &mut AppState| s.set_align(HAlign::Center));

    let align_r = icon_btn(
        "btn-align-right",
        &icons::ALIGN_RIGHT,
        15.0,
        eff_align == HAlign::Right,
        "Align right",
    )
    .on_press(|s: &mut AppState| s.set_align(HAlign::Right));

    let sigma_btn = icon_btn(
        "btn-functions",
        &icons::SIGMA,
        14.5,
        s.popover == PopoverKind::FunctionsMenu,
        "Insert formula",
    )
    .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FunctionsMenu));

    let chart_btn = icon_btn(
        "btn-charts",
        &icons::BAR_CHART,
        15.0,
        s.show_charts,
        "Toggle charts",
    )
    .on_press(|s: &mut AppState| {
        if s.workbook.active().charts.is_empty() && !s.show_charts {
            s.add_chart_from_selection();
        } else {
            s.toggle_charts();
        }
    });

    let more_btn = icon_btn(
        "btn-more",
        &icons::MORE_CIRCLE,
        17.0,
        s.popover == PopoverKind::MoreMenu,
        "More actions",
    )
    .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::MoreMenu));

    let toolbar = row()
        .key("toolbar")
        .w_full()
        .h(TOP_BAR_H)
        .px(16.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(left_header)
        .child(
            row()
                .gap(4.0)
                .items_center()
                .child(format_btn)
                .child(toolbar_spacer())
                .child(bold_btn)
                .child(italic_btn)
                .child(text_color_btn)
                .child(fill_btn)
                .child(toolbar_spacer())
                .child(align_l)
                .child(align_c)
                .child(align_r)
                .child(toolbar_spacer())
                .child(sigma_btn)
                .child(chart_btn)
                .child(more_btn)
        );

    // Formula bar
    let formula_bar = row()
        .key("formula-bar")
        .w_full()
        .h(FORMULA_BAR_H)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(
            el()
                .w(ROW_HDR_W + 18.0)
                .h_full()
                .center()
                .border_sides([0.0, 1.0, 0.0, 0.0], c_border())
                .child(
                    text(s.active.a1())
                        .font(ui_style(12.0, 500.0, false, true))
                        .color(c_text_secondary())
                )
        )
        .child(
            row()
                .grow(1.0)
                .h_full()
                .px(12.0)
                .items_center()
                .child(
                    text_input(&s.formula_edit, ui_style(12.5, 400.0, false, true))
                        .key("formula-input")
                        .single_line()
                        .w_full()
                        .color(c_text_primary())
                        .placeholder("Type a value or =formula", c_text_muted())
                        .label("Formula bar")
                        .on_edit(|s: &mut AppState| &mut s.formula_edit)
                        .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| {
                            s.commit_formula_edit();
                            s.move_active(0, 1, false);
                        })
                )
        );

    // Grid
    let grid = spreadsheet_grid(s);

    let mut pane = col()
        .key("main-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(c_canvas_bg())
        .child(toolbar);

    if s.editing_template_id.is_some() {
        pane = pane.child(
            row()
                .key("template-edit-banner")
                .w_full()
                .h(34.0)
                .px(14.0)
                .items_center()
                .justify_between()
                .fill(c_accent_pill())
                .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(icon(&icons::TEMPLATES, 14.0).color(c_accent_text()))
                        .child(
                            text(format!(
                                "Editing template \"{}\" — changes become defaults for new sheets",
                                sheet.title
                            ))
                            .font(ui_style(12.0, 500.0, false, false))
                            .color(c_accent_text())
                            .truncate()
                        )
                )
                .child(
                    el()
                        .key("btn-template-done")
                        .h(22.0)
                        .px(10.0)
                        .center()
                        .radius(6.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| s.finish_editing_template(true))
                        .child(
                            text("Done Editing")
                                .font(ui_style(11.4, 600.0, false, false))
                                .color(c_canvas_bg())
                        )
                )
        );
    }

    pane = pane
        .child(formula_bar)
        .child(grid);

    if s.show_charts && !sheet.charts.is_empty() {
        pane = pane.child(charts_panel(s));
    }

    // Subtle status pill only when a multi-cell range is selected or a toast is active
    let (sel_a, sel_b) = s.selected_bounds();
    if sel_a != sel_b {
        let stats = sheet.selection_stats(sel_a, sel_b);
        let mut parts = Vec::new();
        if stats.num_count > 0 {
            parts.push(format!("Sum: {:.2}", stats.sum));
            if let Some(avg) = stats.avg {
                parts.push(format!("Avg: {:.2}", avg));
            }
        }
        parts.push(format!("Count: {}", stats.count));
        pane = pane.child(
            row()
                .key("stats-bar")
                .w_full()
                .h(26.0)
                .px(14.0)
                .items_center()
                .justify_end()
                .gap(12.0)
                .fill(c_header_bg())
                .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
                .child(
                    text(parts.join("   ·   "))
                        .font(ui_style(11.5, 500.0, false, true))
                        .color(c_text_secondary())
                )
        );
    } else if let Some(msg) = &s.status_toast {
        pane = pane.child(
            row()
                .key("toast-bar")
                .w_full()
                .h(26.0)
                .px(14.0)
                .items_center()
                .justify_between()
                .fill(c_accent_pill())
                .child(text(msg.clone()).font(ui_style(11.5, 500.0, false, false)).color(c_accent_text()))
                .child(
                    icon_btn("btn-close-toast", &icons::CLOSE, 12.0, false, "Dismiss")
                        .on_press(|s: &mut AppState| s.status_toast = None)
                )
        );
    }

    pane
}

fn toolbar_spacer() -> El {
    el().w(6.0).h(1.0)
}

fn icon_btn(key: &'static str, ic: &'static rune::Icon, sz: f32, active: bool, label: &'static str) -> El {
    el()
        .key(key)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .label(label)
        .child(icon(ic, sz).color(if active { c_accent_text() } else { c_toolbar_icon() }))
}

fn spreadsheet_grid(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let (sel_a, sel_b) = s.selected_bounds();
    let ref_ranges = s.formula_refs_for_active();

    // Column header row
    let mut hdr_row = row()
        .key("col-headers")
        .h(COL_HDR_H)
        .fill(c_header_bg())
        .child(
            el()
                .w(ROW_HDR_W)
                .h(COL_HDR_H)
                .fill(c_header_bg())
                .border_sides([0.0, 1.0, 1.0, 0.0], c_grid_line())
        );

    for c in 0..sheet.col_count {
        let w = sheet.col_width(c);
        let is_sel_col = c >= sel_a.col && c <= sel_b.col;
        let hdr = el()
            .key(format!("col-hdr-{c}"))
            .w(w)
            .h(COL_HDR_H)
            .center()
            .fill(if is_sel_col { c_header_active_bg() } else { c_header_bg() })
            .border_sides(
                [0.0, 1.0, if is_sel_col { 1.5 } else { 1.0 }, 0.0],
                if is_sel_col { c_accent() } else { c_grid_line() },
            )
            .on_press(move |s: &mut AppState| {
                let last_row = s.workbook.active().row_count.saturating_sub(1);
                s.active = CellPos::new(c, 0);
                s.sel_end = CellPos::new(c, last_row);
                s.formula_edit = rune::TextEdit::new(s.workbook.active().get_raw(s.active).to_string());
            })
            .child(
                text(col_to_letters(c))
                    .font(ui_style(11.5, if is_sel_col { 600.0 } else { 500.0 }, false, false))
                    .color(if is_sel_col { c_accent_text() } else { c_text_muted() })
            );
        hdr_row = hdr_row.child(hdr);
    }

    let mut rows_col = col().key("grid-rows").child(hdr_row);

    // Show up to 28 visible rows comfortably with full scroll support for all rows
    for r in 0..sheet.row_count {
        let is_sel_row = r >= sel_a.row && r <= sel_b.row;
        let row_hdr = el()
            .key(format!("row-hdr-{r}"))
            .w(ROW_HDR_W)
            .h(ROW_H)
            .center()
            .fill(if is_sel_row { c_header_active_bg() } else { c_canvas_bg() })
            .border_sides(
                [0.0, 1.0, 1.0, 0.0],
                if is_sel_row { c_accent() } else { c_grid_line() },
            )
            .on_press(move |s: &mut AppState| {
                let last_col = s.workbook.active().col_count.saturating_sub(1);
                s.active = CellPos::new(0, r);
                s.sel_end = CellPos::new(last_col, r);
                s.formula_edit = rune::TextEdit::new(s.workbook.active().get_raw(s.active).to_string());
            })
            .child(
                text((r + 1).to_string())
                    .font(ui_style(11.2, if is_sel_row { 600.0 } else { 400.0 }, false, true))
                    .color(if is_sel_row { c_accent_text() } else { c_text_muted() })
            );

        let mut grid_row = row().key(format!("row-{r}")).h(ROW_H).child(row_hdr);

        for c in 0..sheet.col_count {
            let pos = CellPos::new(c, r);
            let w = sheet.col_width(c);
            let style = sheet.get_style(pos);
            let display = sheet.display_text(pos);
            let eff_align = sheet.effective_align(pos);
            let is_active = pos == s.active;
            let in_sel = c >= sel_a.col && c <= sel_b.col && r >= sel_a.row && r <= sel_b.row;
            let in_ref = ref_ranges.iter().any(|(a, b)| c >= a.col && c <= b.col && r >= a.row && r <= b.row);
            let is_err = matches!(sheet.get_value(pos), crate::formula::Value::Error(_));

            let bg = if let Some(hex) = style.fill_color {
                Color::srgb(hex)
            } else if in_sel && !is_active {
                c_selection_wash()
            } else {
                c_canvas_bg()
            };

            let fg = if is_err {
                c_error_text()
            } else if let Some(hex) = style.text_color {
                Color::srgb(hex)
            } else {
                c_text_primary()
            };

            let mut cell_box = el()
                .key(format!("cell-{c}-{r}"))
                .w(w)
                .h(ROW_H)
                .px(8.0)
                .items_center()
                .fill(bg)
                .border_sides([0.0, 1.0, 1.0, 0.0], c_grid_line())
                .on_press(move |s: &mut AppState| s.select_cell(pos, false))
                .on_double_press(move |s: &mut AppState, tx: &mut rune::Tx| s.start_cell_edit(pos, tx));

            cell_box = match eff_align {
                HAlign::Right => cell_box.justify_end(),
                HAlign::Center => cell_box.justify_center(),
                _ => cell_box.justify_start(),
            };

            if is_active {
                cell_box = cell_box.border(1.8, c_accent());
                // Fill handle dot on bottom-right corner
                cell_box = cell_box.child(
                    el()
                        .key("fill-handle")
                        .size(6.0, 6.0)
                        .radius(1.0)
                        .fill(c_accent())
                        .absolute(w - 3.5, ROW_H - 3.5)
                );
            } else if in_ref {
                cell_box = cell_box.border(1.2, c_ref_highlight());
            }

            if !display.is_empty() {
                cell_box = cell_box.child(
                    text(display)
                        .font(ui_style(12.2, if style.bold { 600.0 } else { 400.0 }, style.italic, true))
                        .color(fg)
                        .truncate()
                );
            }

            grid_row = grid_row.child(cell_box);
        }

        rows_col = rows_col.child(grid_row);
    }

    el()
        .key("grid-viewport")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .min_w(0.0)
        .fill(c_canvas_bg())
        .scroll(ScrollSpec::default())
        .child(rows_col)
}

fn popover_overlay(s: &AppState) -> El {
    let menu = match s.popover {
        PopoverKind::FormatMenu => {
            let cur = s.workbook.active().get_style(s.active).format;
            let mut m = menu_card("format-menu", 160.0);
            for &fmt in NumberFormat::ALL {
                let active = fmt == cur;
                m = m.child(
                    menu_item(format!("fmt-{}", fmt.label()), fmt.label(), active)
                        .on_press(move |s: &mut AppState| s.set_format(fmt))
                );
            }
            m
        }
        PopoverKind::TextColor => {
            let mut m = menu_card("text-color-menu", 150.0);
            for &(name, col_opt) in TEXT_COLORS {
                let swatch = col_opt.map(Color::srgb).unwrap_or_else(c_text_primary);
                m = m.child(
                    row()
                        .key(format!("tc-{name}"))
                        .w_full()
                        .h(28.0)
                        .px(10.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .hover(c_hover())
                        .on_press(move |s: &mut AppState| s.set_text_color(col_opt))
                        .child(el().size(14.0, 14.0).radius(4.0).fill(swatch).border(0.5, c_popover_border()))
                        .child(text(name).font(ui_style(12.2, 450.0, false, false)).color(c_text_primary()))
                );
            }
            m
        }
        PopoverKind::FillColor => {
            let mut m = menu_card("fill-color-menu", 156.0);
            for &(name, col_opt) in FILL_COLORS {
                let swatch = col_opt.map(Color::srgb).unwrap_or_else(c_canvas_bg);
                m = m.child(
                    row()
                        .key(format!("fc-{name}"))
                        .w_full()
                        .h(28.0)
                        .px(10.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .hover(c_hover())
                        .on_press(move |s: &mut AppState| s.set_fill_color(col_opt))
                        .child(el().size(14.0, 14.0).radius(4.0).fill(swatch).border(0.5, c_popover_border()))
                        .child(text(name).font(ui_style(12.2, 450.0, false, false)).color(c_text_primary()))
                );
            }
            m
        }
        PopoverKind::FunctionsMenu => {
            let fns = [
                ("SUM", "=SUM(D2:D8)"),
                ("AVERAGE", "=AVERAGE(D2:D8)"),
                ("COUNT", "=COUNT(D2:D8)"),
                ("MIN", "=MIN(D2:D8)"),
                ("MAX", "=MAX(D2:D8)"),
                ("IF", "=IF(D2>100, \"High\", \"Low\")"),
                ("COUNTIF", "=COUNTIF(E2:E8, \"Booked\")"),
                ("SUMIF", "=SUMIF(E2:E8, \"Booked\", D2:D8)"),
                ("AVERAGEIFS", "=AVERAGEIFS(D2:D8, E2:E8, \"Booked\")"),
                ("MAXIFS", "=MAXIFS(D2:D8, E2:E8, \"Booked\")"),
                ("RANK", "=RANK(D2, D2:D8)"),
                ("MODE", "=MODE(D2:D8)"),
                ("TODAY", "=TODAY()"),
                ("DATE", "=DATE(2026, 12, 24)"),
                ("DAYS", "=DAYS(\"Apr 18, 2027\", \"Apr 10, 2027\")"),
                ("NETWORKDAYS", "=NETWORKDAYS(TODAY(), TODAY()+14)"),
                ("TEXT", "=TEXT(TODAY(), \"mmm d, yyyy\")"),
                ("VLOOKUP", "=VLOOKUP(\"Booked\", E2:E8, 1, FALSE)"),
                ("ROUND", "=ROUND(D9/9, 2)"),
            ];
            let mut m = menu_card("fn-menu", 188.0);
            for (name, snippet) in fns {
                m = m.child(
                    menu_item(format!("fn-{name}"), name, false)
                        .on_press(move |s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet(snippet, tx))
                );
            }
            m
        }
        PopoverKind::MoreMenu => {
            let mut m = menu_card("more-menu", 196.0)
                .child(menu_item("m-undo", "Undo", false).on_press(|s: &mut AppState| { s.undo(); s.popover = PopoverKind::None; }))
                .child(menu_item("m-redo", "Redo", false).on_press(|s: &mut AppState| { s.redo(); s.popover = PopoverKind::None; }))
                .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                .child(menu_item("m-ins-row", "Insert Row Above", false).on_press(|s: &mut AppState| {
                    s.push_undo();
                    s.workbook.active_mut().insert_row(s.active.row);
                    s.persist();
                    s.popover = PopoverKind::None;
                }))
                .child(menu_item("m-del-row", "Delete Row", false).on_press(|s: &mut AppState| {
                    s.push_undo();
                    s.workbook.active_mut().delete_row(s.active.row);
                    s.persist();
                    s.popover = PopoverKind::None;
                }))
                .child(menu_item("m-ins-col", "Insert Column Left", false).on_press(|s: &mut AppState| {
                    s.push_undo();
                    s.workbook.active_mut().insert_col(s.active.col);
                    s.persist();
                    s.popover = PopoverKind::None;
                }))
                .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                .child(menu_item("m-add-chart", "Add Chart from Selection", false).on_press(|s: &mut AppState| s.add_chart_from_selection()))
                .child(menu_item("m-templates", "New from Template…", false).on_press(|s: &mut AppState| s.open_templates_modal()))
                .child(menu_item("m-save-tpl", "Save Sheet as Template", false).on_press(|s: &mut AppState| s.save_active_as_template()))
                .child(menu_item("m-new-folder", "New Folder…", false).on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_new_folder_modal(tx)));

            let cur_fid = s.workbook.active().folder_id;
            for folder in s.workbook.folders.iter().filter(|f| !f.is_smart) {
                let fid = folder.id;
                let label = format!("Move to {}", folder.name);
                m = m.child(
                    menu_item_owned(format!("m-mv-{fid}"), label, cur_fid == Some(fid))
                        .on_press(move |s: &mut AppState| s.move_active_sheet_to_folder(Some(fid)))
                );
            }
            if cur_fid.is_some() {
                m = m.child(
                    menu_item("m-mv-none", "Remove from Folder", false)
                        .on_press(|s: &mut AppState| s.move_active_sheet_to_folder(None))
                );
            }
            if s.workbook.active_folder.is_some() {
                m = m.child(
                    menu_item("m-del-folder", "Delete Current Folder", false)
                        .on_press(|s: &mut AppState| s.delete_active_folder())
                );
            }

            m.child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                .child(menu_item("m-clear-fmt", "Clear Formatting", false).on_press(|s: &mut AppState| {
                    s.push_undo();
                    s.workbook.active_mut().clear_formatting(s.active);
                    s.persist();
                    s.popover = PopoverKind::None;
                }))
                .child(menu_item("m-dup", "Duplicate Sheet", false).on_press(|s: &mut AppState| s.duplicate_active_sheet()))
                .child(menu_item("m-qfx", "Import QFX / OFX…", false).on_press(|s: &mut AppState| s.import_qfx_dialog()))
                .child(menu_item("m-csv", "Export CSV", false).on_press(|s: &mut AppState| s.export_active_csv()))
                .child(menu_item("m-del-sheet", "Delete Sheet", false).on_press(|s: &mut AppState| s.delete_active_sheet()))
        }
        PopoverKind::SyncMenu => {
            let active_dir = s.sync_config.dir.as_deref();
            let mut m = menu_card("sync-menu", 224.0)
                .child(
                    el()
                        .px(10.0)
                        .py(4.0)
                        .child(
                            text("Sync Sheets Folder")
                                .font(ui_style(10.8, 600.0, false, false))
                                .color(c_text_muted())
                        )
                )
                .child(
                    menu_item("sync-local", "On This Device Only", active_dir.is_none())
                        .on_press(|s: &mut AppState| s.set_sync_folder(None))
                );

            if !s.sync_drives.is_empty() {
                m = m.child(el().w_full().h(1.0).my(3.0).fill(c_border()));
                for (i, (label, path)) in s.sync_drives.iter().enumerate() {
                    let is_active = active_dir.is_some_and(|d| d.starts_with(path));
                    let p = path.clone();
                    m = m.child(
                        menu_item_owned(format!("sync-drive-{i}"), label.clone(), is_active)
                            .on_press(move |s: &mut AppState| s.choose_sync_drive(p.clone()))
                    );
                }
            }

            m = m.child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                .child(
                    menu_item("sync-choose", "Choose Folder…", false)
                        .on_press(|s: &mut AppState| s.choose_sync_folder_dialog())
                );

            if active_dir.is_some() {
                m = m
                    .child(
                        menu_item("sync-now", "Sync Now", false)
                            .on_press(|s: &mut AppState| s.sync_now())
                    )
                    .child(
                        menu_item("sync-show", "Show Folder", false)
                            .on_press(|s: &mut AppState| s.open_sync_folder())
                    );
            }
            if let Some(err) = &s.sync_trouble {
                m = m.child(
                    el()
                        .px(10.0)
                        .py(4.0)
                        .child(
                            text(err.clone())
                                .font(ui_style(10.5, 450.0, false, false))
                                .color(c_error_text())
                        )
                );
            }
            m
        }
        PopoverKind::None => el(),
    };

    if s.popover == PopoverKind::SyncMenu {
        return el()
            .key("popover-backdrop")
            .w_full()
            .h_full()
            .absolute(0.0, 0.0)
            .on_press(|s: &mut AppState| s.popover = PopoverKind::None)
            .child(
                col()
                    .w_full()
                    .h_full()
                    .justify_end()
                    .items_start()
                    .pb(44.0)
                    .pl(12.0)
                    .child(menu)
            );
    }

    let right_offset = match s.popover {
        PopoverKind::FormatMenu => 290.0,
        PopoverKind::TextColor => 212.0,
        PopoverKind::FillColor => 182.0,
        PopoverKind::FunctionsMenu => 48.0,
        PopoverKind::MoreMenu => 16.0,
        PopoverKind::SyncMenu | PopoverKind::None => 0.0,
    };

    el()
        .key("popover-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .on_press(|s: &mut AppState| s.popover = PopoverKind::None)
        .child(
            row()
                .w_full()
                .justify_end()
                .pt(TOP_BAR_H - 4.0)
                .pr(right_offset)
                .child(menu)
        )
}

fn menu_card(key: &'static str, width: f32) -> El {
    col()
        .key(key)
        .w(width)
        .padding(5.0)
        .gap(1.0)
        .radius(10.0)
        .fill(c_canvas_bg())
        .border(1.0, c_popover_border())
}

fn folder_row(
    key: String,
    name: &str,
    ic: &'static rune::Icon,
    count: usize,
    active: bool,
    folder_id: Option<u64>,
) -> El {
    row()
        .key(key)
        .w_full()
        .h(27.0)
        .px(8.0)
        .gap(7.0)
        .items_center()
        .radius(6.0)
        .fill(if active { c_sidebar_selected() } else { Color::TRANSPARENT })
        .hover(if active { c_sidebar_selected() } else { c_hover() })
        .on_press(move |s: &mut AppState| s.select_folder(folder_id))
        .child(icon(ic, 14.0).color(if active { c_accent_text() } else { c_accent() }))
        .child(
            text(name.to_string())
                .font(ui_style(12.3, if active { 600.0 } else { 450.0 }, false, false))
                .color(if active { c_text_primary() } else { c_text_secondary() })
                .grow(1.0)
                .truncate()
        )
        .child(
            text(count.to_string())
                .font(ui_style(11.2, 450.0, false, true))
                .color(if active { c_accent_text() } else { c_text_muted() })
        )
}

fn menu_item(key: impl Into<String>, label: &'static str, active: bool) -> El {
    menu_item_owned(key, label.to_string(), active)
}

fn menu_item_owned(key: impl Into<String>, label: String, active: bool) -> El {
    row()
        .key(key.into())
        .w_full()
        .h(28.0)
        .px(10.0)
        .items_center()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .child(
            text(label)
                .font(ui_style(12.2, if active { 600.0 } else { 450.0 }, false, false))
                .color(if active { c_accent_text() } else { c_text_primary() })
                .truncate()
        )
}

fn new_folder_modal(s: &AppState) -> El {
    let mut card = col()
        .key("new-folder-modal")
        .w(360.0)
        .padding(20.0)
        .gap(14.0)
        .radius(14.0)
        .fill(c_canvas_bg())
        .border(1.0, c_popover_border())
        .on_press(|_s: &mut AppState| {})
        .child(
            text("New Folder")
                .font(ui_style(14.5, 650.0, false, false))
                .color(c_text_primary())
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    text("Name:")
                        .font(ui_style(12.8, 450.0, false, false))
                        .color(c_text_primary())
                        .w(46.0)
                )
                .child(
                    el()
                        .grow(1.0)
                        .h(32.0)
                        .px(10.0)
                        .items_center()
                        .radius(7.0)
                        .fill(c_canvas_bg())
                        .border(2.0, Color::srgba_u8(0x2E, 0x7D, 0x4F, 0x88))
                        .child(
                            text_input(&s.new_folder_name, ui_style(12.8, 450.0, false, false))
                                .key("new-folder-name-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder("Folder name", c_text_muted())
                                .label("New folder name")
                                .on_edit(|s: &mut AppState| &mut s.new_folder_name)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.confirm_new_folder())
                        )
                )
        )
        .child(
            row()
                .key("new-folder-smart-toggle")
                .w_full()
                .gap(10.0)
                .items_start()
                .on_press(|s: &mut AppState| s.new_folder_smart = !s.new_folder_smart)
                .child(
                    el()
                        .size(16.0, 16.0)
                        .mt(1.0)
                        .radius(4.0)
                        .center()
                        .fill(if s.new_folder_smart { c_accent() } else { Color::srgb(0xECEEEA) })
                        .border(1.0, if s.new_folder_smart { c_accent() } else { c_popover_border() })
                        .child(
                            if s.new_folder_smart {
                                icon(&icons::CHECK, 11.0).color(c_canvas_bg())
                            } else {
                                el()
                            }
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Make into Smart Folder")
                                .font(ui_style(12.6, 500.0, false, false))
                                .color(c_text_primary())
                        )
                        .child(
                            text("Organize using tags and other filters.")
                                .font(ui_style(11.4, 400.0, false, false))
                                .color(c_text_muted())
                        )
                )
        );

    if s.new_folder_smart {
        card = card.child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    text("Filter:")
                        .font(ui_style(12.5, 450.0, false, false))
                        .color(c_text_secondary())
                        .w(46.0)
                )
                .child(
                    el()
                        .grow(1.0)
                        .h(30.0)
                        .px(10.0)
                        .items_center()
                        .radius(7.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .child(
                            text_input(&s.new_folder_filter, ui_style(12.2, 400.0, false, false))
                                .key("new-folder-filter-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder("e.g. Lisbon, Booked, #travel", c_text_muted())
                                .label("Smart folder filter")
                                .on_edit(|s: &mut AppState| &mut s.new_folder_filter)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.confirm_new_folder())
                        )
                )
        );
    }

    card = card
        .child(el().w_full().h(1.0).fill(c_border()))
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(
                    el()
                        .key("btn-folder-cancel")
                        .w(74.0)
                        .h(28.0)
                        .center()
                        .radius(7.0)
                        .fill(Color::srgb(0xEAECE9))
                        .hover(Color::srgb(0xDFE2DD))
                        .on_press(|s: &mut AppState| s.close_new_folder_modal())
                        .child(
                            text("Cancel")
                                .font(ui_style(12.5, 500.0, false, false))
                                .color(c_text_primary())
                        )
                )
                .child(
                    el()
                        .key("btn-folder-ok")
                        .w(68.0)
                        .h(28.0)
                        .center()
                        .radius(7.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| s.confirm_new_folder())
                        .child(
                            text("OK")
                                .font(ui_style(12.5, 600.0, false, false))
                                .color(c_canvas_bg())
                        )
                )
        );

    el()
        .key("new-folder-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x38))
        .on_press(|s: &mut AppState| s.close_new_folder_modal())
        .child(card)
}

fn charts_panel(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let mut cards_row = row().key("charts-cards").w_full().gap(12.0).items_stretch();

    for (idx, spec) in sheet.charts.iter().enumerate() {
        cards_row = cards_row.child(chart_card(sheet, idx, spec));
    }

    col()
        .key("charts-panel")
        .w_full()
        .h(228.0)
        .px(14.0)
        .py(10.0)
        .gap(8.0)
        .fill(Color::srgb(0xF8F9F7))
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(icon(&icons::BAR_CHART, 14.0).color(c_accent()))
                        .child(
                            text("Charts")
                                .font(ui_style(12.2, 600.0, false, false))
                                .color(c_text_primary())
                        )
                        .child(
                            text("·  Live formula data")
                                .font(ui_style(11.0, 400.0, false, false))
                                .color(c_text_muted())
                        )
                )
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(
                            el()
                                .key("btn-add-chart")
                                .h(22.0)
                                .px(8.0)
                                .center()
                                .radius(5.0)
                                .fill(c_accent_pill())
                                .hover(Color::srgb(0xCFE4D4))
                                .on_press(|s: &mut AppState| s.add_chart_from_selection())
                                .child(
                                    text("+ Add Chart")
                                        .font(ui_style(11.2, 600.0, false, false))
                                        .color(c_accent_text())
                                )
                        )
                        .child(
                            icon_btn("btn-close-charts", &icons::CLOSE, 12.0, false, "Hide charts")
                                .on_press(|s: &mut AppState| s.toggle_charts())
                        )
                )
        )
        .child(cards_row.grow(1.0).min_h(0.0))
}

const CHART_PALETTE: &[u32] = &[
    0x2E7D4F, 0x3B73C6, 0xC48A1D, 0x6941C6, 0x0F8B8D, 0xC4493A, 0x6B726D,
];

fn chart_card(sheet: &crate::model::Sheet, idx: usize, spec: &ChartSpec) -> El {
    let series = sheet.chart_series(spec);
    let accent = Color::srgb(spec.color);

    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(6.0)
        .child(
            text(spec.title.clone())
                .font(ui_style(12.2, 600.0, false, false))
                .color(c_text_primary())
                .truncate()
        )
        .child(
            row()
                .gap(4.0)
                .items_center()
                .child(
                    el()
                        .key(format!("chart-kind-{idx}"))
                        .h(20.0)
                        .px(7.0)
                        .center()
                        .radius(5.0)
                        .fill(Color::srgb(0xEDF0EC))
                        .hover(c_accent_pill())
                        .on_press(move |s: &mut AppState| s.cycle_chart_kind(idx))
                        .child(
                            text(spec.kind.label())
                                .font(ui_style(10.5, 600.0, false, false))
                                .color(c_text_secondary())
                        )
                )
                .child(
                    el()
                        .key(format!("chart-del-{idx}"))
                        .size(20.0, 20.0)
                        .center()
                        .radius(5.0)
                        .hover(c_hover())
                        .label("Remove chart")
                        .on_press(move |s: &mut AppState| s.delete_chart(idx))
                        .child(icon(&icons::CLOSE, 10.5).color(c_text_muted()))
                )
        );

    let body = match spec.kind {
        ChartKind::GroupedBar => {
            let gseries = sheet.chart_grouped_series(spec);
            let names = spec
                .series_names
                .clone()
                .unwrap_or_else(|| ("Budget".into(), "Actual".into()));
            if gseries.is_empty() {
                el().grow(1.0).w_full().center().child(
                    text("No numeric data in range")
                        .font(ui_style(11.5, 400.0, false, false))
                        .color(c_text_muted())
                )
            } else {
                render_grouped_bar_chart(&gseries, &names.0, &names.1)
            }
        }
        ChartKind::Donut => {
            if series.is_empty() {
                el().grow(1.0).w_full().center().child(
                    text("No numeric data in range")
                        .font(ui_style(11.5, 400.0, false, false))
                        .color(c_text_muted())
                )
            } else {
                render_donut_chart(&series)
            }
        }
        other => {
            if series.is_empty() {
                el().grow(1.0).w_full().center().child(
                    text("No numeric data in range")
                        .font(ui_style(11.5, 400.0, false, false))
                        .color(c_text_muted())
                )
            } else {
                match other {
                    ChartKind::Bar => render_bar_chart(&series, accent),
                    ChartKind::HorizontalBar => render_hbar_chart(&series, accent),
                    ChartKind::Line => render_line_chart(&series, accent),
                    ChartKind::Breakdown => render_breakdown_chart(&series),
                    _ => unreachable!(),
                }
            }
        }
    };

    col()
        .key(format!("chart-card-{idx}"))
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(c_canvas_bg())
        .border(1.0, c_border())
        .child(header)
        .child(body)
}

fn compact_num(v: f64) -> String {
    let av = v.abs();
    if av >= 1_000_000.0 {
        format!("{:.1}M", v / 1_000_000.0)
    } else if av >= 1_000.0 {
        format!("{:.1}k", v / 1_000.0)
    } else if (v - v.round()).abs() < 0.01 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v)
    }
}

fn render_bar_chart(series: &[(String, f64)], accent: Color) -> El {
    let max_v = series.iter().map(|(_, v)| v.max(0.0)).fold(0.0_f64, f64::max).max(1.0);
    let max_bar_h = 84.0_f32;
    let mut bars = row().w_full().grow(1.0).min_h(0.0).gap(8.0).items_end().justify_around();

    for (label, val) in series.iter().take(8) {
        let frac = ((*val).max(0.0) / max_v) as f32;
        let bh = (frac * max_bar_h).max(if *val > 0.0 { 4.0 } else { 1.0 });
        let short_lbl: String = label.chars().take(10).collect();

        bars = bars.child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .justify_end()
                .gap(3.0)
                .child(
                    text(compact_num(*val))
                        .font(ui_style(9.8, 500.0, false, true))
                        .color(c_text_muted())
                )
                .child(
                    el()
                        .w(28.0)
                        .h(bh)
                        .radius(4.0)
                        .fill(accent)
                )
                .child(
                    text(short_lbl)
                        .font(ui_style(10.0, 450.0, false, false))
                        .color(c_text_secondary())
                        .truncate()
                )
        );
    }

    bars.pt(4.0).border_sides([0.0, 0.0, 1.0, 0.0], c_grid_line())
}

fn render_hbar_chart(series: &[(String, f64)], accent: Color) -> El {
    let max_v = series.iter().map(|(_, v)| v.max(0.0)).fold(0.0_f64, f64::max).max(1.0);
    let mut rows = col().w_full().grow(1.0).min_h(0.0).gap(5.0).justify_center();

    for (label, val) in series.iter().take(6) {
        let frac = ((*val).max(0.0) / max_v).clamp(0.0, 1.0) as f32;
        let lead = (frac * 100.0).max(1.0);
        let trail = ((1.0 - frac) * 100.0).max(0.001);

        rows = rows.child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    text(label.clone())
                        .font(ui_style(10.5, 450.0, false, false))
                        .color(c_text_secondary())
                        .w(92.0)
                        .truncate()
                )
                .child(
                    row()
                        .grow(1.0)
                        .min_w(0.0)
                        .h(10.0)
                        .radius(4.0)
                        .fill(Color::srgb(0xEEF0ED))
                        .child(el().grow(lead).h_full().radius(4.0).fill(accent))
                        .child(el().grow(trail).h_full())
                )
                .child(
                    text(compact_num(*val))
                        .font(ui_style(10.2, 500.0, false, true))
                        .color(c_text_primary())
                        .w(42.0)
                        .justify_end()
                )
        );
    }

    rows
}

fn render_line_chart(series: &[(String, f64)], accent: Color) -> El {
    let max_v = series.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max);
    let min_v = series.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min).min(0.0);
    let span = (max_v - min_v).max(1.0);
    let plot_h = 84.0_f32;
    let mut cols = row().w_full().grow(1.0).min_h(0.0).gap(6.0).items_end().justify_around();

    for (label, val) in series.iter().take(8) {
        let frac = ((*val - min_v) / span).clamp(0.0, 1.0) as f32;
        let dot_y = (frac * plot_h).max(4.0);
        let short_lbl: String = label.chars().take(10).collect();

        cols = cols.child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .justify_end()
                .gap(3.0)
                .child(
                    text(compact_num(*val))
                        .font(ui_style(9.6, 500.0, false, true))
                        .color(c_text_muted())
                )
                .child(
                    col()
                        .h(dot_y)
                        .items_center()
                        .justify_start()
                        .child(el().size(9.0, 9.0).radius(4.5).fill(accent).border(1.5, c_canvas_bg()))
                        .child(el().w(2.0).grow(1.0).fill(accent.alpha(0.28)))
                )
                .child(
                    text(short_lbl)
                        .font(ui_style(10.0, 450.0, false, false))
                        .color(c_text_secondary())
                        .truncate()
                )
        );
    }

    cols.pt(4.0).border_sides([0.0, 0.0, 1.0, 0.0], c_grid_line())
}

fn render_breakdown_chart(series: &[(String, f64)]) -> El {
    let total: f64 = series.iter().map(|(_, v)| v.max(0.0)).sum();
    let safe_total = if total <= 0.0 { 1.0 } else { total };

    let mut seg_bar = row().w_full().h(20.0).radius(6.0).gap(2.0).items_center();
    let mut legend = col().w_full().gap(4.0);

    for (i, (label, val)) in series.iter().take(6).enumerate() {
        let color = Color::srgb(CHART_PALETTE[i % CHART_PALETTE.len()]);
        let frac = ((*val).max(0.0) / safe_total) as f32;
        if frac > 0.005 {
            seg_bar = seg_bar.child(el().grow(frac * 100.0).h_full().radius(3.0).fill(color));
        }
        let pct = frac * 100.0;
        legend = legend.child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(el().size(8.0, 8.0).radius(2.5).fill(color))
                        .child(
                            text(label.clone())
                                .font(ui_style(10.8, 450.0, false, false))
                                .color(c_text_secondary())
                                .truncate()
                        )
                )
                .child(
                    text(format!("{pct:.1}%"))
                        .font(ui_style(10.8, 600.0, false, true))
                        .color(c_text_primary())
                )
        );
    }

    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(10.0)
        .justify_center()
        .child(seg_bar)
        .child(legend.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

const APPLE_CHART_COLORS: &[u32] = &[
    0x0095FF, // Blue (Mortgage / Budget)
    0x5BD43F, // Green (Actual / PG&E)
    0xF4B400, // Amber
    0xD43188, // Magenta (Other / Paycheck)
    0xEE3B2B, // Red
    0x8E9599, // Gray
    0x58B8F0, // Sky
    0xFF6B35, // Orange
    0x6941C6, // Purple
    0x0F8B8D, // Teal
    0xC4493A, // Crimson
    0x2E7D4F, // Forest
];

fn render_donut_chart(series: &[(String, f64)]) -> El {
    let items: Vec<(String, f64, u32)> = series
        .iter()
        .enumerate()
        .filter(|(_, (_, v))| v.abs() > 0.001)
        .map(|(i, (lbl, v))| (lbl.clone(), v.abs(), APPLE_CHART_COLORS[i % APPLE_CHART_COLORS.len()]))
        .collect();

    let total: f64 = items.iter().map(|(_, v, _)| *v).sum();
    let safe_total = if total <= 0.0 { 1.0 } else { total };

    let size = 128.0_f32;
    let center = [size * 0.5, size * 0.5];
    let outer_r = 56.0_f32;
    let inner_r = 38.0_f32;

    let mut shape = Shape::new();
    if items.is_empty() {
        let p = Path::arc(center, (outer_r + inner_r) * 0.5, 0.0, std::f32::consts::TAU);
        shape = shape.stroke_path(&p, outer_r - inner_r, LineCap::Butt, Color::srgb(0xE8EAE7));
    } else {
        let mut angle = -std::f32::consts::FRAC_PI_2;
        for (_, val, hex) in &items {
            let sweep = ((*val / safe_total) as f32 * std::f32::consts::TAU).max(0.012);
            let a0 = angle;
            let a1 = angle + sweep;
            let steps = ((sweep / 0.06).ceil() as usize).max(2);
            let mut pts = Vec::with_capacity((steps + 1) * 2);
            for s_idx in 0..=steps {
                let a = a0 + (a1 - a0) * (s_idx as f32 / steps as f32);
                pts.push([center[0] + outer_r * a.cos(), center[1] + outer_r * a.sin()]);
            }
            for s_idx in (0..=steps).rev() {
                let a = a0 + (a1 - a0) * (s_idx as f32 / steps as f32);
                pts.push([center[0] + inner_r * a.cos(), center[1] + inner_r * a.sin()]);
            }
            shape = shape.fill(pts, Color::srgb(*hex));
            angle += sweep;
        }
    }

    let donut = el()
        .size(size, size)
        .center()
        .child(canvas(shape).size(size, size))
        .child(
            col()
                .size(56.0, 56.0)
                .center()
                .absolute((size - 56.0) * 0.5, (size - 56.0) * 0.5)
                .child(
                    text(compact_num(total))
                        .font(ui_style(12.0, 650.0, false, true))
                        .color(c_text_primary())
                )
                .child(
                    text("Total")
                        .font(ui_style(9.2, 450.0, false, false))
                        .color(c_text_muted())
                )
        );

    let mut legend = col().grow(1.0).min_w(0.0).min_h(0.0).gap(3.0).justify_start();
    for (lbl, val, hex) in items.iter().take(12) {
        let pct = (*val / safe_total) * 100.0;
        let short_lbl: String = lbl.chars().take(16).collect();
        legend = legend.child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(6.0)
                .child(
                    row()
                        .gap(5.0)
                        .items_center()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(el().size(7.5, 7.5).radius(4.0).fill(Color::srgb(*hex)))
                        .child(
                            text(short_lbl)
                                .font(ui_style(10.0, 450.0, false, false))
                                .color(c_text_secondary())
                                .truncate()
                        )
                )
                .child(
                    text(format!("{pct:.0}%"))
                        .font(ui_style(9.8, 600.0, false, true))
                        .color(c_text_primary())
                )
        );
    }

    row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .items_center()
        .child(donut)
        .child(legend.scroll(ScrollSpec::default()).h_full())
}

fn render_grouped_bar_chart(series: &[(String, f64, f64)], name1: &str, name2: &str) -> El {
    let color1 = Color::srgb(0x0095FF); // Budget Blue
    let color2 = Color::srgb(0x5BD43F); // Actual Green

    let max_pos = series
        .iter()
        .flat_map(|(_, a, b)| [a.max(0.0), b.max(0.0)])
        .fold(0.0_f64, f64::max);
    let max_neg = series
        .iter()
        .flat_map(|(_, a, b)| [(-a).max(0.0), (-b).max(0.0)])
        .fold(0.0_f64, f64::max);
    let span = (max_pos + max_neg).max(1.0);

    let total_h = 84.0_f32;
    let pos_h = if max_pos > 0.0 {
        ((max_pos / span) as f32 * total_h).max(16.0)
    } else {
        8.0
    };
    let neg_h = (total_h - pos_h).max(0.0);

    let mut cols = row().w_full().h(total_h + 18.0).gap(4.0).items_start();

    for (label, v1, v2) in series.iter().take(12) {
        let p1 = if *v1 > 0.0 && max_pos > 0.0 { ((*v1 / max_pos) as f32 * pos_h).max(2.0) } else { 0.0 };
        let p2 = if *v2 > 0.0 && max_pos > 0.0 { ((*v2 / max_pos) as f32 * pos_h).max(2.0) } else { 0.0 };
        let n1 = if *v1 < 0.0 && max_neg > 0.0 { (((-*v1) / max_neg) as f32 * neg_h).max(2.0) } else { 0.0 };
        let n2 = if *v2 < 0.0 && max_neg > 0.0 { (((-*v2) / max_neg) as f32 * neg_h).max(2.0) } else { 0.0 };
        let short_lbl: String = label.chars().take(6).collect();

        let pos_part = row()
            .h(pos_h)
            .w_full()
            .gap(1.5)
            .items_end()
            .justify_center()
            .border_sides([0.0, 0.0, 1.0, 0.0], Color::srgb(0x9BA39D))
            .child(el().w(7.0).h(p1).radius(2.0).fill(color1))
            .child(el().w(7.0).h(p2).radius(2.0).fill(color2));

        let neg_part = if max_neg > 0.0 {
            row()
                .h(neg_h)
                .w_full()
                .gap(1.5)
                .items_start()
                .justify_center()
                .child(el().w(7.0).h(n1).radius(2.0).fill(color1))
                .child(el().w(7.0).h(n2).radius(2.0).fill(color2))
        } else {
            el().h(0.0)
        };

        cols = cols.child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .child(pos_part)
                .child(neg_part)
                .child(
                    text(short_lbl)
                        .font(ui_style(8.6, 450.0, false, false))
                        .color(c_text_muted())
                        .pt(2.0)
                        .truncate()
                )
        );
    }

    let legend = row()
        .w_full()
        .justify_center()
        .gap(14.0)
        .pt(6.0)
        .child(
            row().gap(5.0).items_center()
                .child(el().size(8.0, 8.0).radius(2.0).fill(color1))
                .child(text(name1.to_string()).font(ui_style(10.0, 500.0, false, false)).color(c_text_secondary()))
        )
        .child(
            row().gap(5.0).items_center()
                .child(el().size(8.0, 8.0).radius(2.0).fill(color2))
                .child(text(name2.to_string()).font(ui_style(10.0, 500.0, false, false)).color(c_text_secondary()))
        );

    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .justify_between()
        .child(cols)
        .child(legend)
}

fn templates_modal(s: &AppState) -> El {
    let icon_for = |name: &str, category: &str| -> &'static rune::Icon {
        match name {
            "Monthly Budget" => &icons::WALLET,
            "Biweekly Budget" => &icons::WALLET,
            "Savings Plan" => &icons::TARGET,
            "Investment Monitoring" => &icons::CHART_UP,
            "Recipes" => &icons::RECIPE,
            "Trip Planner" => &icons::PLANE,
            "Debt Payoff" => &icons::CARD,
            "Net Worth" => &icons::SCALE,
            "Subscriptions" => &icons::REPEAT,
            "Freelance Invoice" => &icons::DOC_TEXT,
            "Habit Tracker" => &icons::CHECK_CIRCLE,
            "Project Tracker" => &icons::KANBAN,
            "Fitness & Macros" => &icons::FLAME,
            "Checkbook Register" => &icons::CARD,
            _ => match category {
                "Finance" => &icons::WALLET,
                "Work" => &icons::KANBAN,
                _ => &icons::TEMPLATES,
            },
        }
    };

    let card_for = |tpl: &CustomTemplate| -> El {
        let tid = tpl.id;
        col()
            .key(format!("tpl-{tid}"))
            .grow(1.0)
            .min_w(0.0)
            .padding(12.0)
            .gap(6.0)
            .radius(10.0)
            .fill(Color::srgb(0xF8F9F7))
            .hover(c_sidebar_selected())
            .border(1.0, c_border())
            .on_press(move |s: &mut AppState| s.new_sheet_from_template(tid))
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .justify_between()
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .grow(1.0)
                            .min_w(0.0)
                            .child(
                                el()
                                    .size(28.0, 28.0)
                                    .radius(7.0)
                                    .center()
                                    .fill(Color::srgb(tpl.badge_color))
                                    .child(icon(icon_for(&tpl.name, &tpl.category), 15.0).color(c_text_primary()))
                            )
                            .child(
                                text(tpl.name.clone())
                                    .font(ui_style(12.5, 600.0, false, false))
                                    .color(c_text_primary())
                                    .truncate()
                            )
                    )
                    .child(
                        row()
                            .gap(4.0)
                            .items_center()
                            .child(
                                el()
                                    .key(format!("tpl-edit-{tid}"))
                                    .h(20.0)
                                    .px(6.0)
                                    .center()
                                    .radius(5.0)
                                    .fill(Color::srgb(0xE9ECE8))
                                    .hover(c_accent_pill())
                                    .on_press(move |s: &mut AppState| s.edit_template(tid))
                                    .child(
                                        text("Edit")
                                            .font(ui_style(10.2, 600.0, false, false))
                                            .color(c_text_secondary())
                                    )
                            )
                            .child(
                                el()
                                    .key(format!("tpl-del-{tid}"))
                                    .size(20.0, 20.0)
                                    .center()
                                    .radius(5.0)
                                    .hover(Color::srgba_u8(0xB4, 0x23, 0x18, 0x1A))
                                    .label("Delete template")
                                    .on_press(move |s: &mut AppState| s.delete_template(tid))
                                    .child(icon(&icons::CLOSE, 10.0).color(c_text_muted()))
                            )
                    )
            )
            .child(
                text(tpl.description.clone())
                    .font(ui_style(11.0, 400.0, false, false))
                    .color(c_text_secondary())
                    .wrap()
            )
    };

    let mut grid = col().w_full().gap(10.0);
    if s.workbook.templates.is_empty() {
        grid = grid.child(
            el()
                .w_full()
                .py(60.0)
                .center()
                .child(
                    text("No templates yet. Save the current sheet or restore defaults.")
                        .font(ui_style(12.5, 450.0, false, false))
                        .color(c_text_muted())
                )
        );
    } else {
        for chunk in s.workbook.templates.chunks(3) {
            let mut r = row().w_full().gap(10.0);
            for tpl in chunk {
                r = r.child(card_for(tpl));
            }
            for _ in chunk.len()..3 {
                r = r.child(el().grow(1.0).min_w(0.0));
            }
            grid = grid.child(r);
        }
    }

    let card = col()
        .key("templates-modal")
        .w(810.0)
        .h(520.0)
        .padding(20.0)
        .gap(14.0)
        .radius(14.0)
        .fill(c_canvas_bg())
        .border(1.0, c_popover_border())
        .on_press(|_s: &mut AppState| {})
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Templates")
                                .font(ui_style(15.5, 650.0, false, false))
                                .color(c_text_primary())
                        )
                        .child(
                            text("Click a template to create a sheet, or Edit to customize its defaults.")
                                .font(ui_style(11.6, 400.0, false, false))
                                .color(c_text_muted())
                        )
                )
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(
                            el()
                                .key("btn-import-qfx-tpl")
                                .h(28.0)
                                .px(10.0)
                                .center()
                                .radius(7.0)
                                .fill(c_accent_pill())
                                .hover(Color::srgb(0xCFE4D4))
                                .on_press(|s: &mut AppState| {
                                    s.show_templates_modal = false;
                                    s.import_qfx_dialog();
                                })
                                .child(
                                    text("Import QFX / OFX…")
                                        .font(ui_style(11.6, 600.0, false, false))
                                        .color(c_accent_text())
                                )
                        )
                        .child(
                            el()
                                .key("btn-save-as-template")
                                .h(28.0)
                                .px(11.0)
                                .center()
                                .radius(7.0)
                                .fill(c_accent())
                                .hover(c_accent_text())
                                .on_press(|s: &mut AppState| {
                                    s.save_active_as_template();
                                })
                                .child(
                                    text("+ Save Current Sheet")
                                        .font(ui_style(11.8, 600.0, false, false))
                                        .color(c_canvas_bg())
                                )
                        )
                        .child(
                            icon_btn("btn-templates-close", &icons::CLOSE, 14.0, false, "Close templates")
                                .on_press(|s: &mut AppState| s.close_templates_modal())
                        )
                )
        )
        .child(grid.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
        .child(el().w_full().h(1.0).fill(c_border()))
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    el()
                        .key("btn-restore-templates")
                        .h(26.0)
                        .px(9.0)
                        .center()
                        .radius(6.0)
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.restore_default_templates())
                        .child(
                            text("Restore Defaults")
                                .font(ui_style(11.8, 500.0, false, false))
                                .color(c_text_secondary())
                        )
                )
                .child(
                    el()
                        .key("btn-templates-cancel")
                        .w(78.0)
                        .h(28.0)
                        .center()
                        .radius(7.0)
                        .fill(Color::srgb(0xEAECE9))
                        .hover(Color::srgb(0xDFE2DD))
                        .on_press(|s: &mut AppState| s.close_templates_modal())
                        .child(
                            text("Done")
                                .font(ui_style(12.5, 500.0, false, false))
                                .color(c_text_primary())
                        )
                )
        );

    el()
        .key("templates-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x38))
        .on_press(|s: &mut AppState| s.close_templates_modal())
        .child(card)
}
