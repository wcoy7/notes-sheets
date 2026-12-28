use crate::formula::{CellPos, col_to_letters};
use crate::icons;
use crate::model::{
    ChartKind, ChartSpec, CondFormatKind, CondStyle, CustomTemplate, FILL_COLORS, HAlign,
    NumberFormat, SummaryKind, TEXT_COLORS, VAlign, ValidationRule,
};
use crate::page_setup::{PageMargins, PageOrientation, PageScaleMode, PaperSize};
use crate::ribbon::{CommandCategory, CommandId, CustomizePane, CustomizeTarget, RibbonConfig, RibbonGroupConfig, ThemeSkin};
use crate::state::{AppState, BackstageSection, NewItemKind, PopoverKind, RibbonMode};
use rune::tok::{Family, OpticalSize, TextStyle};
use rune::{Color, Cx, El, LineCap, Path, ScrollSpec, Shape, canvas, col, el, icon, row, text, text_input};
#[path = "note_view.rs"]
mod note_view;
#[path = "deck_view.rs"]
mod deck_view;
#[path = "cards_view.rs"]
mod cards_view;
#[path = "udm_view.rs"]
mod udm_view;
#[path = "kanban_view.rs"]
mod kanban_view;
#[path = "calendar_view.rs"]
mod calendar_view;
#[path = "canvas_view.rs"]
mod canvas_view;

use std::cell::Cell as StdCell;
use std::collections::{HashMap, HashSet};

thread_local! {
    static ACTIVE_SKIN: StdCell<ThemeSkin> = const { StdCell::new(ThemeSkin::Sage) };
    static WINDOW_W: StdCell<f32> = const { StdCell::new(1280.0) };
}

/// Below this window width the sidebar auto-hides (tiled / half-screen windows).
const SIDEBAR_AUTO_HIDE_W: f32 = 960.0;

pub fn window_is_narrow() -> bool {
    WINDOW_W.with(|c| c.get()) < SIDEBAR_AUTO_HIDE_W
}

fn cur_skin() -> ThemeSkin {
    ACTIVE_SKIN.with(|c| c.get())
}

/// The live Omarchy palette while the Omarchy skin is active.
fn omarchy() -> Option<crate::platform::OmarchyPalette> {
    if cur_skin() == ThemeSkin::Omarchy { crate::platform::omarchy_palette() } else { None }
}

fn is_dark() -> bool {
    match cur_skin() {
        ThemeSkin::Dark => true,
        ThemeSkin::Omarchy => omarchy().is_none_or(|p| p.dark),
        _ => false,
    }
}

/// Picks the Omarchy-derived colour when that skin is active, else the built-in dark/light pair.
fn themed(dark: u32, light: u32, from_omarchy: impl Fn(&crate::platform::OmarchyPalette) -> u32) -> Color {
    if let Some(p) = omarchy() {
        return Color::srgb(from_omarchy(&p));
    }
    Color::srgb(if is_dark() { dark } else { light })
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    crate::platform::mix(a, b, t)
}

fn skin_accent_rgb() -> u32 {
    match cur_skin() {
        ThemeSkin::Sage => 0x2E7D4F,
        ThemeSkin::Blue => 0x1F5F99,
        ThemeSkin::Slate => 0x3B4D5E,
        ThemeSkin::Plum => 0x6E3A6D,
        ThemeSkin::Dark => 0x3EA66B,
        ThemeSkin::Omarchy => omarchy().map_or(0x3EA66B, |p| p.accent),
    }
}

fn skin_accent_dark_rgb() -> u32 {
    match cur_skin() {
        ThemeSkin::Sage => 0x256841,
        ThemeSkin::Blue => 0x174B7A,
        ThemeSkin::Slate => 0x2D3C4A,
        ThemeSkin::Plum => 0x562C55,
        ThemeSkin::Dark => 0x2E8553,
        ThemeSkin::Omarchy => omarchy().map_or(0x2E8553, |p| mix(p.accent, 0x000000, 0.2)),
    }
}

fn skin_pill_rgb() -> u32 {
    match cur_skin() {
        ThemeSkin::Sage => 0xDCECE0,
        ThemeSkin::Blue => 0xDCE9F5,
        ThemeSkin::Slate => 0xE0E6EC,
        ThemeSkin::Plum => 0xEFE0EE,
        ThemeSkin::Dark => 0x263B2F,
        ThemeSkin::Omarchy => omarchy().map_or(0x263B2F, |p| mix(p.background, p.accent, if p.dark { 0.24 } else { 0.18 })),
    }
}

fn skin_accent_text_rgb() -> u32 {
    match cur_skin() {
        ThemeSkin::Sage => 0x246A3E,
        ThemeSkin::Blue => 0x164E80,
        ThemeSkin::Slate => 0x2D3C4A,
        ThemeSkin::Plum => 0x5E2E5D,
        ThemeSkin::Dark => 0x7EDBA4,
        ThemeSkin::Omarchy => omarchy().map_or(0x7EDBA4, |p| {
            if p.dark { mix(p.accent, 0xFFFFFF, 0.25) } else { mix(p.accent, 0x000000, 0.25) }
        }),
    }
}

// Live-themed palette (driven by ACTIVE_SKIN set on every render pass)
fn c_sidebar_bg() -> Color { themed(0x232625, 0xF3F4F2, |p| p.dark_background) }
fn c_sidebar_selected() -> Color { Color::srgb(skin_pill_rgb()) }
fn c_search_bg() -> Color { themed(0x2E3230, 0xE6E8E5, |p| p.lighter_background) }
fn c_canvas_bg() -> Color { themed(0x1B1E1D, 0xFFFFFF, |p| p.background) }
fn c_border() -> Color { themed(0x343937, 0xE5E7E4, |p| mix(p.background, p.foreground, 0.14)) }
fn c_grid_line() -> Color { themed(0x2C312F, 0xE8EAE7, |p| mix(p.background, p.foreground, 0.09)) }
fn c_header_bg() -> Color { themed(0x262A28, 0xF7F8F6, |p| mix(p.background, p.foreground, 0.05)) }
fn c_header_active_bg() -> Color { Color::srgb(skin_pill_rgb()) }
fn c_accent() -> Color { Color::srgb(skin_accent_rgb()) }
fn c_accent_dark() -> Color { Color::srgb(skin_accent_dark_rgb()) }
fn c_accent_text() -> Color { Color::srgb(skin_accent_text_rgb()) }
fn c_accent_pill() -> Color { Color::srgb(skin_pill_rgb()) }
fn c_ribbon_bg() -> Color { themed(0x252927, 0xF5F6F4, |p| p.dark_background) }
fn c_ribbon_divider() -> Color { themed(0x3A3F3D, 0xD8DCD6, |p| mix(p.dark_background, p.foreground, 0.16)) }
fn c_ribbon_hover() -> Color { if is_dark() { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10) } else { Color::srgba_u8(0x2E, 0x7D, 0x4F, 0x14) } }
fn c_chrome_bg() -> Color {
    if let Some(p) = omarchy() {
        return Color::srgb(if p.dark { p.darker_background } else { mix(p.accent, 0x000000, 0.1) });
    }
    if is_dark() { Color::srgb(0x181B1A) } else { c_accent() }
}
fn c_chrome_hover() -> Color { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1C) }
fn c_chrome_text() -> Color { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xF2) }
fn c_chrome_muted() -> Color { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xBA) }
fn c_status_bg() -> Color { themed(0x212423, 0xF2F3F1, |p| p.dark_background) }
fn c_zebra_bg() -> Color { themed(0x202422, 0xF7F8F6, |p| mix(p.background, p.foreground, 0.03)) }
fn c_selection_wash() -> Color {
    let rgb = skin_accent_rgb();
    Color::srgba_u8(((rgb >> 16) & 0xFF) as u8, ((rgb >> 8) & 0xFF) as u8, (rgb & 0xFF) as u8, 0x24)
}
fn c_ref_highlight() -> Color { Color::srgb(0x3B82F6) }
fn c_text_primary() -> Color { themed(0xE8ECE9, 0x1B1F1C, |p| p.foreground) }
fn c_text_secondary() -> Color { themed(0xB4BCB6, 0x4E5550, |p| mix(p.foreground, p.background, 0.25)) }
fn c_text_muted() -> Color { themed(0x88928C, 0x747C76, |p| p.muted) }
fn c_toolbar_icon() -> Color { themed(0xCDD4CF, 0x444B46, |p| mix(p.foreground, p.background, 0.15)) }
fn c_hover() -> Color { if is_dark() { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E) } else { Color::srgba_u8(0x00, 0x00, 0x00, 0x0A) } }
fn c_popover_border() -> Color { if is_dark() { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A) } else { Color::srgba_u8(0x00, 0x00, 0x00, 0x18) } }
fn c_error_text() -> Color { themed(0xF87171, 0xB42318, |p| p.red) }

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
const QAT_H: f32 = 34.0;
const TAB_BAR_H: f32 = 26.0;
const RIBBON_FULL_H: f32 = 86.0;
const RIBBON_ICONS_H: f32 = 38.0;
const FORMULA_BAR_H: f32 = 32.0;
const STATUS_BAR_H: f32 = 26.0;
const ROW_HDR_W: f32 = 42.0;
const COL_HDR_H: f32 = 26.0;
const ROW_H: f32 = 27.0;

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    ACTIVE_SKIN.with(|c| c.set(s.theme_skin));
    WINDOW_W.with(|c| c.set(cx.window_width()));

    let mut root = row()
        .key("root")
        .w_full()
        .h_full()
        .fill(c_canvas_bg());

    if s.show_backstage {
        root = root.child(backstage_view(s));
        if s.show_templates_modal {
            root = root.child(templates_modal(s));
        }
        if s.show_customize_modal {
            root = root.child(customize_modal(s));
        }
        if s.show_command_palette {
            root = root.child(command_palette_modal(s));
        }
        return root;
    }

    if s.show_report_writer {
        root = root.child(crate::report_ui::report_writer_overlay(s));
        if s.show_command_palette {
            root = root.child(command_palette_modal(s));
        }
        return root;
    }

    if s.show_print_preview {
        root = root.child(print_preview_overlay(s));
        if s.show_command_palette {
            root = root.child(command_palette_modal(s));
        }
        return root;
    }

    if s.active_is_deck() && s.deck.presenting {
        root = root.child(deck_view::deck_present_overlay(s));
        return root;
    }

    if s.sidebar_visible() {
        root = root.child(sidebar(s));
    }

    let note_active = s.active_is_note();
    let deck_active = s.active_is_deck();
    let cards_active = s.active_is_cards();
    let udm_active = s.active_is_udm();
    let kanban_active = s.active_is_kanban();
    let calendar_active = s.active_is_calendar();
    let canvas_active = s.active_is_canvas();
    root = root.child(if canvas_active {
        canvas_view::canvas_pane(s)
    } else if calendar_active {
        calendar_view::calendar_pane(s)
    } else if kanban_active {
        kanban_view::kanban_pane(s)
    } else if udm_active {
        udm_view::udm_pane(s)
    } else if cards_active {
        cards_view::cards_pane(s)
    } else if deck_active {
        deck_view::deck_pane(s)
    } else if note_active {
        note_view::note_pane(s)
    } else {
        main_pane(s)
    });

    // Floating Mini Toolbar on multi-cell range selection (DevExpress Bars)
    let (sel_a, sel_b) = s.selected_bounds();
    if sel_a != sel_b
        && !note_active
        && !s.hide_mini_toolbar
        && !s.editing_cell
        && s.popover == PopoverKind::None
        && !s.show_command_palette
        && !s.show_radial_menu
        && !s.show_customize_modal
        && !s.show_templates_modal
    {
        root = root.child(floating_mini_toolbar(s));
    }

    if s.show_radial_menu {
        root = root.child(radial_menu_overlay(s));
    }

    if s.popover != PopoverKind::None {
        root = root.child(popover_overlay(s));
    }

    if s.show_about_modal {
        root = root.child(about_modal(s));
    }

    if s.show_file_new_modal {
        root = root.child(file_new_modal(s));
    }

    if s.show_new_folder_modal {
        root = root.child(new_folder_modal(s));
    }

    if s.show_templates_modal {
        root = root.child(templates_modal(s));
    }

    if s.show_customize_modal {
        root = root.child(customize_modal(s));
    }

    if s.show_command_palette {
        root = root.child(command_palette_modal(s));
    }

    root
}

const MACOS_TRAFFIC_LIGHT_INSET: f32 = if cfg!(target_os = "macos") { 76.0 } else { 10.0 };

fn sidebar(s: &AppState) -> El {
    let mut brand = row().items_center().pl(if cfg!(target_os = "macos") { 0.0 } else { 4.0 }).gap(6.0);
    if !cfg!(target_os = "macos") {
        brand = brand.child(icon(&icons::ALL_SHEETS, 14.0).color(c_chrome_text()));
    }
    brand = brand.child(
        text("Omabinder")
            .font(ui_style(12.2, 650.0, false, false))
            .color(c_chrome_text())
    );
    let header = row()
        .key("sidebar-header")
        .w_full()
        .h(QAT_H)
        .pl(MACOS_TRAFFIC_LIGHT_INSET)
        .pr(10.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_accent_dark())
        .child(brand)
        .child(
            row().gap(2.0).items_center()
                .child(
                    chrome_icon_btn("btn-sidebar-toggle", &icons::SIDEBAR, 15.0, true, "Toggle sidebar")
                        .on_press(|s: &mut AppState| s.toggle_sidebar())
                )
                .child(
                    chrome_icon_btn("btn-new-folder", &icons::FOLDER_PLUS, 15.0, true, "New folder")
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_new_folder_modal(tx))
                )
                .child(
                    chrome_icon_btn("btn-new-sheet", &icons::COMPOSE, 15.0, true, "New spreadsheet, note or report")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::NewSidebarMenu))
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
                .pt(10.0)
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

    // 1) Quick Access Toolbar + Title chrome (always visible in Full, Icons, and Hidden modes)
    let top_bar = qat_bar(s);

    // 2) Formula bar
    let formula_bar = row()
        .key("formula-bar")
        .w_full()
        .h(FORMULA_BAR_H)
        .items_center()
        .fill(c_canvas_bg())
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
                        .spans(crate::syntax::formula_bar_spans(&s.formula_edit.text, is_dark()))
                        .placeholder("Type a value or =formula", c_text_muted())
                        .label("Formula bar")
                        .on_edit(|s: &mut AppState| &mut s.formula_edit)
                        .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| {
                            s.commit_formula_edit();
                            s.move_active(0, 1, false);
                        })
                )
        );

    // 3) Grid
    let grid = spreadsheet_grid(s);

    let mut pane = col()
        .key("main-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(c_canvas_bg())
        .child(top_bar);

    match s.ribbon_mode {
        RibbonMode::Full => {
            pane = pane
                .child(ribbon_tab_bar(s))
                .child(ribbon_full_body(s));
        }
        RibbonMode::Icons => {
            pane = pane.child(ribbon_icons_bar(s));
        }
        RibbonMode::Hidden => {}
    }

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

    pane = pane.child(formula_bar);

    if s.filter_enabled {
        let total = sheet.last_data_row();
        let shown = (1..=total)
            .filter(|&r| sheet.row_passes_filters(r, &s.column_filters, &s.filter_text))
            .count();
        let filtered_cols: Vec<String> = (0..sheet.col_count)
            .filter(|&c| s.col_has_active_filter(c))
            .map(|c| {
                let h = sheet.display_text(CellPos::new(c, 0));
                if h.is_empty() { col_to_letters(c) } else { h }
            })
            .collect();
        let status_desc = if filtered_cols.is_empty() {
            format!("AutoFilter on — click ▾ on any header to sort or filter ({total} rows)")
        } else {
            format!(
                "Showing {shown} of {total} rows · Filtered: {}",
                filtered_cols.join(", ")
            )
        };
        pane = pane.child(
            row()
                .key("filter-bar")
                .w_full()
                .h(28.0)
                .px(12.0)
                .gap(8.0)
                .items_center()
                .justify_between()
                .fill(Color::srgb(0xEDF4EE))
                .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
                .child(
                    row()
                        .gap(7.0)
                        .items_center()
                        .child(icon(&icons::FILTER, 12.5).color(c_accent()))
                        .child(
                            text(status_desc)
                                .font(ui_style(11.2, 500.0, false, true))
                                .color(c_accent_text())
                                .truncate()
                        )
                )
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(
                            el()
                                .key("filter-bar-clear")
                                .h(20.0)
                                .px(8.0)
                                .center()
                                .radius(4.0)
                                .fill(c_canvas_bg())
                                .border(1.0, c_ribbon_divider())
                                .hover(c_hover())
                                .on_press(|s: &mut AppState| s.clear_filter())
                                .child(
                                    text("Clear Filters")
                                        .font(ui_style(10.6, 500.0, false, false))
                                        .color(c_text_secondary())
                                )
                        )
                        .child(
                            el()
                                .key("filter-bar-off")
                                .h(20.0)
                                .px(8.0)
                                .center()
                                .radius(4.0)
                                .fill(c_canvas_bg())
                                .border(1.0, c_ribbon_divider())
                                .hover(c_hover())
                                .on_press(|s: &mut AppState| s.toggle_filter())
                                .child(
                                    text("Turn Off")
                                        .font(ui_style(10.6, 500.0, false, false))
                                        .color(c_text_secondary())
                                )
                        )
                )
        );
    }

    if s.find_panel_open {
        pane = pane.child(find_panel_bar(s));
    }

    pane = pane.child(grid);

    if s.show_summary_footer {
        pane = pane.child(summary_footer_bar(s));
    }

    if s.show_charts && !sheet.charts.is_empty() {
        pane = pane.child(charts_panel(s));
    }

    // 3b) Multi-sheet tabs bar inside the active spreadsheet item
    pane = pane.child(subsheet_tab_bar(s));

    // 4) Persistent Status Bar (matching C1Ribbon StatusBar with Views + Zoom)
    pane = pane.child(status_bar(s));

    pane
}

fn subsheet_tab_bar(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let names = sheet.subsheet_names();
    let active_idx = sheet.active_subsheet;
    let mut tabs = row().gap(4.0).items_center();
    for (idx, name) in names.into_iter().enumerate() {
        let is_active = idx == active_idx;
        tabs = tabs.child(
            el()
                .key(format!("subsheet-tab-{idx}"))
                .h(22.0)
                .px(10.0)
                .center()
                .radius(5.0)
                .fill(if is_active { c_accent_pill() } else { Color::TRANSPARENT })
                .border(1.0, if is_active { c_accent() } else { Color::TRANSPARENT })
                .hover(c_hover())
                .on_press(move |s: &mut AppState| s.switch_active_subsheet(idx))
                .child(
                    text(name)
                        .font(ui_style(11.0, if is_active { 650.0 } else { 500.0 }, false, false))
                        .color(if is_active { c_accent_text() } else { c_text_secondary() }),
                ),
        );
    }
    tabs = tabs.child(
        el()
            .key("subsheet-tab-add")
            .h(22.0)
            .px(8.0)
            .center()
            .radius(5.0)
            .hover(c_hover())
            .label("Add sheet tab")
            .on_press(|s: &mut AppState| s.add_active_subsheet())
            .child(
                text("+")
                    .font(ui_style(12.5, 700.0, false, false))
                    .color(c_text_secondary()),
            ),
    );
    row()
        .key("subsheet-tab-bar")
        .w_full()
        .h(28.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .fill(c_ribbon_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(tabs)
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(
                    el()
                        .key("subsheet-col-narrow")
                        .h(20.0)
                        .px(6.0)
                        .center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .label("Narrow active column")
                        .on_press(|s: &mut AppState| s.resize_col(s.active.col, -16.0))
                        .child(text("Col −").font(ui_style(10.0, 550.0, false, false)).color(c_text_secondary())),
                )
                .child(
                    el()
                        .key("subsheet-col-widen")
                        .h(20.0)
                        .px(6.0)
                        .center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .label("Widen active column")
                        .on_press(|s: &mut AppState| s.resize_col(s.active.col, 16.0))
                        .child(text("Col +").font(ui_style(10.0, 550.0, false, false)).color(c_text_secondary())),
                )
                .child(
                    el()
                        .key("subsheet-pivot-btn")
                        .h(20.0)
                        .px(8.0)
                        .center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.create_pivot_subsheet())
                        .child(
                            text("Pivot Summary")
                                .font(ui_style(10.4, 550.0, false, false))
                                .color(c_text_secondary()),
                        ),
                ),
        )
}

fn qat_bar(s: &AppState) -> El {
    let mut left = row().gap(2.0).items_center();
    if !s.sidebar_visible() {
        left = left
            .child(
                chrome_icon_btn("btn-sidebar-reopen", &icons::SIDEBAR, 15.0, true, "Show sidebar")
                    .on_press(|s: &mut AppState| s.set_sidebar_visible(true))
            )
            .child(
                chrome_icon_btn("btn-new-sheet-collapsed", &icons::COMPOSE, 15.0, true, "New spreadsheet, note or report")
                    .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::NewSidebarMenu))
            )
            .child(el().w(1.0).h(16.0).mx(4.0).fill(c_chrome_hover()));
    }

    // Quick Access Toolbar cluster (driven by user's customized ribbon_config.qat)
    for (i, &cmd) in s.ribbon_config.qat.iter().enumerate() {
        let enabled = match cmd {
            CommandId::Undo => !s.undo_stack.is_empty(),
            CommandId::Redo => !s.redo_stack.is_empty(),
            _ => true,
        };
        let mut btn = chrome_icon_btn_owned(format!("qat-cmd-{i}"), cmd.icon(), 14.5, enabled, cmd.label())
            .on_press(move |s: &mut AppState, tx: &mut rune::Tx| s.execute_command(cmd, tx));
        if s.show_keytips && i < 9 {
            btn = btn.child(keytip_badge(format!("{}", i + 1)));
        }
        left = left.child(btn);
    }
    left = left
        .child(el().w(1.0).h(16.0).mx(3.0).fill(c_chrome_hover()))
        .child(
            row()
                .key("qat-ribbon-btn")
                .h(24.0)
                .px(6.0)
                .gap(3.0)
                .items_center()
                .radius(5.0)
                .fill(if s.popover == PopoverKind::RibbonModeMenu { c_chrome_hover() } else { Color::TRANSPARENT })
                .hover(c_chrome_hover())
                .label("Ribbon display options")
                .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::RibbonModeMenu))
                .child(icon(&icons::RIBBON_MODE, 13.5).color(c_chrome_text()))
                .child(icon(&icons::CHEVRON_DOWN, 10.5).color(c_chrome_muted()))
        );

    let title_box = row()
        .grow(1.0)
        .min_w(0.0)
        .px(12.0)
        .items_center()
        .justify_center()
        .child(
            // Up to 280px, but shrink (and clip) rather than spill over the
            // toolbar icons when the window is tiled / narrow.
            el()
                .w_full()
                .max_w(280.0)
                .min_w(0.0)
                .clip_fade_x_edges(0.0, 10.0)
                .child(
                    text_input(&s.title_edit, ui_style(12.8, 600.0, false, false))
                        .key("sheet-title-input")
                        .single_line()
                        .w_full()
                        .color(c_chrome_text())
                        .placeholder("Untitled Sheet", c_chrome_muted())
                        .label("Sheet title")
                        .on_edit(|s: &mut AppState| &mut s.title_edit)
                        .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.sync_title_to_model())
                )
        );

    let pane_w = WINDOW_W.with(|c| c.get()) - if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 };
    let compact_search = pane_w < 760.0;
    let mut search_pill = row()
        .key("qat-cmd-search")
        .h(22.0)
        .px(8.0)
        .gap(5.0)
        .items_center()
        .radius(5.0)
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .hover(c_chrome_hover())
        .label("Search commands (Ctrl+K)")
        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_command_palette(tx))
        .child(icon(&icons::SEARCH, 11.5).color(c_chrome_text()));
    if !compact_search {
        search_pill = search_pill
            .child(
                text("Search")
                    .font(ui_style(10.8, 500.0, false, false))
                    .color(c_chrome_text())
            )
            .child(
                text("Ctrl+K")
                    .font(ui_style(9.6, 500.0, false, true))
                    .color(c_chrome_muted())
            );
    }
    if s.show_keytips {
        search_pill = search_pill.child(keytip_badge("K".into()));
    }

    let radial_btn = chrome_icon_btn("qat-radial", &icons::RADIAL, 14.0, true, "Radial quick menu (Ctrl+M)")
        .on_press(|s: &mut AppState| s.toggle_radial_menu());

    let theme_btn = chrome_icon_btn("qat-theme", &icons::PALETTE, 14.0, true, "Theme skin")
        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::ThemeMenu));

    let mode_pill = row()
        .key("btn-ribbon-mode")
        .h(22.0)
        .px(8.0)
        .gap(4.0)
        .items_center()
        .radius(5.0)
        .fill(if s.popover == PopoverKind::RibbonModeMenu { c_chrome_hover() } else { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10) })
        .hover(c_chrome_hover())
        .label("Ribbon mode")
        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::RibbonModeMenu))
        .child(
            text(s.ribbon_mode.short_label())
                .font(ui_style(11.0, 550.0, false, false))
                .color(c_chrome_text())
        )
        .child(icon(&icons::CHEVRON_DOWN, 10.5).color(c_chrome_muted()));

    let mut right = row().gap(4.0).items_center();
    let active_peers = s.collab.active_peers_on_sheet(s.workbook.active().id);
    if !active_peers.is_empty() {
        let mut chips = row().gap(3.0).items_center().mr(4.0);
        for p in active_peers.iter().take(4) {
            let initial = p.name.chars().next().unwrap_or('?').to_ascii_uppercase().to_string();
            chips = chips.child(
                el()
                    .key(format!("peer-chip-{}", p.user_id))
                    .w(20.0)
                    .h(20.0)
                    .center()
                    .radius(10.0)
                    .fill(Color::srgb(p.color))
                    .label(format!(
                        "{}{}",
                        p.name,
                        if p.typing { " (typing…)" } else { "" }
                    ))
                    .child(
                        text(initial)
                            .font(ui_style(10.0, 700.0, false, false))
                            .color(Color::srgb(0xFFFFFF)),
                    ),
            );
        }
        right = right.child(chips);
    }
    right = right
        .child(search_pill)
        .child(radial_btn)
        .child(theme_btn)
        .child(mode_pill);

    row()
        .key("qat-bar")
        .w_full()
        .h(QAT_H)
        .pl(if s.sidebar_visible() { 10.0 } else { MACOS_TRAFFIC_LIGHT_INSET })
        .pr(10.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides(
            [0.0, 0.0, if s.ribbon_mode == RibbonMode::Hidden { 1.0 } else { 0.0 }, 0.0],
            c_accent_dark(),
        )
        .child(left)
        .child(title_box)
        .child(right)
}

fn ribbon_tab_bar(s: &AppState) -> El {
    let mut tabs = row().gap(2.0).items_end().h_full();
    let custom_tabs: Option<&[(&str, &str)]> = if s.active_is_canvas() {
        Some(&[("file", "File"), ("home", "Canvas"), ("export", "Export")])
    } else if s.active_is_calendar() {
        Some(&[("file", "File"), ("home", "Calendar"), ("export", "Export")])
    } else if s.active_is_kanban() {
        Some(&[("file", "File"), ("home", "Board"), ("export", "Export")])
    } else if s.active_is_udm() {
        Some(&[("file", "File"), ("home", "Model"), ("scan", "Scan"), ("export", "Export")])
    } else if s.active_is_cards() {
        Some(&[("file", "File"), ("home", "Cards"), ("study", "Study"), ("view", "View")])
    } else if s.active_is_deck() {
        Some(&[("file", "File"), ("home", "Slides"), ("design", "Design"), ("view", "View")])
    } else if s.active_is_note() {
        Some(&[("file", "File"), ("home", "Format"), ("insert", "Insert"), ("markdown", "Markdown"), ("view", "View")])
    } else {
        None
    };
    if let Some(items) = custom_tabs {
        for (id, label) in items {
            let active = s.active_tab_id == *id
                || (*id == "home" && s.active_tab_id != "file" && !items.iter().any(|(k, _)| *k == s.active_tab_id));
            let tid = (*id).to_string();
            tabs = tabs.child(
                row()
                    .key(format!("ribbon-tab-{id}"))
                    .h(TAB_BAR_H - 1.0)
                    .px(13.0)
                    .gap(4.0)
                    .center()
                    .fill(if active { c_ribbon_bg() } else { Color::TRANSPARENT })
                    .hover(if active { c_ribbon_bg() } else { c_chrome_hover() })
                    .on_press(move |s: &mut AppState| s.set_ribbon_tab_id(tid.clone()))
                    .child(
                        text(*label)
                            .font(ui_style(11.8, if active { 600.0 } else { 500.0 }, false, false))
                            .color(if active { c_accent_text() } else { c_chrome_text() }),
                    ),
            );
        }
    } else {
        for tab in s.ribbon_config.tabs.iter().filter(|t| t.visible) {
            let active = s.active_tab_id == tab.id;
            let tid = tab.id.clone();
            let kt = match tab.id.as_str() {
                "file" => Some("F"),
                "home" => Some("H"),
                "insert" => Some("N"),
                "formulas" => Some("M"),
                "data" => Some("D"),
                "view" => Some("V"),
                _ => None,
            };
            let mut t_el = row()
                .key(format!("ribbon-tab-{}", tab.id))
                .h(TAB_BAR_H - 1.0)
                .px(if s.show_keytips { 9.0 } else { 13.0 })
                .gap(4.0)
                .center()
                .fill(if active { c_ribbon_bg() } else { Color::TRANSPARENT })
                .hover(if active { c_ribbon_bg() } else { c_chrome_hover() })
                .on_press(move |s: &mut AppState| s.set_ribbon_tab_id(tid.clone()));
            if s.show_keytips {
                if let Some(letter) = kt {
                    t_el = t_el.child(keytip_badge_inline(letter.into()));
                }
            }
            t_el = t_el.child(
                text(tab.label.clone())
                    .font(ui_style(11.8, if active { 600.0 } else { 500.0 }, false, false))
                    .color(if active { c_accent_text() } else { c_chrome_text() })
            );
            tabs = tabs.child(t_el);
        }
    }

    // Dynamic Contextual Tabs (DevExpress Bars style: tinted top-bar accent!)
    let mut ctx_tabs: Vec<(&'static str, &'static str, u32, &'static str)> = Vec::new();
    if s.show_charts {
        ctx_tabs.push(("ctx-charts", "Chart Tools", 0xD97706, "C"));
    }
    if s.filter_enabled || s.group_by_col.is_some() {
        ctx_tabs.push(("ctx-table", "Table Tools", 0x0D9488, "T"));
    }
    if s.editing_template_id.is_some() {
        ctx_tabs.push(("ctx-template", "Template Tools", 0x7C3AED, "P"));
    }
    if !ctx_tabs.is_empty() {
        tabs = tabs.child(el().w(1.0).h(15.0).mx(4.0).mb(5.0).fill(c_chrome_hover()));
    }
    for (id, label, tint_hex, kt) in ctx_tabs {
        let active = s.active_tab_id == id;
        let tint = Color::srgb(tint_hex);
        let mut cel = row()
            .key(format!("ribbon-tab-{id}"))
            .h(TAB_BAR_H - 1.0)
            .px(if s.show_keytips { 8.0 } else { 11.0 })
            .gap(4.0)
            .center()
            .fill(if active { c_ribbon_bg() } else { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10) })
            .border_sides([2.5, 0.0, 0.0, 0.0], tint)
            .hover(if active { c_ribbon_bg() } else { c_chrome_hover() })
            .on_press(move |s: &mut AppState| s.set_ribbon_tab_id(id.into()));
        if s.show_keytips {
            cel = cel.child(keytip_badge_inline(kt.into()));
        }
        cel = cel.child(
            text(label)
                .font(ui_style(11.2, 600.0, false, false))
                .color(if active { tint } else { c_chrome_text() })
        );
        tabs = tabs.child(cel);
    }

    let right_controls = row()
        .gap(2.0)
        .items_center()
        .pb(2.0)
        .child(
            chrome_icon_btn("btn-keytips", &icons::KEYBOARD, 13.0, s.show_keytips || true, "Toggle KeyTips (Ctrl+/)")
                .on_press(|s: &mut AppState| s.toggle_keytips())
        )
        .child(
            chrome_icon_btn("btn-screentips", &icons::HELP_CIRCLE, 13.0, true, "Shortcuts & ScreenTips")
                .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::ScreenTipsMenu))
        )
        .child(
            chrome_icon_btn("btn-ribbon-to-icons", &icons::CHEVRON_UP, 13.5, true, "Switch to Icons Only")
                .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Icons))
        )
        .child(
            chrome_icon_btn("btn-ribbon-hide", &icons::EYE_OFF, 13.0, true, "Hide ribbon")
                .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Hidden))
        );

    row()
        .key("ribbon-tab-bar")
        .w_full()
        .h(TAB_BAR_H)
        .px(8.0)
        .items_end()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
        .child(tabs)
        .child(right_controls)
}

fn ribbon_full_body(s: &AppState) -> El {
    let mut bar = row()
        .key("ribbon-body")
        .w_full()
        .h(RIBBON_FULL_H)
        .px(8.0)
        .py(4.0)
        .gap(2.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider());

    // Dedicated contextual tab bands
    match s.active_tab_id.as_str() {
        "ctx-charts" => {
            return bar
                .child(ribbon_group("Chart Design", row().gap(4.0).items_center()
                    .child(ribbon_large_btn("ctx-ch-add", &icons::BAR_CHART, "Add Chart", false)
                        .on_press(|s: &mut AppState| s.add_chart_from_selection()))
                    .child(ribbon_large_btn("ctx-ch-cycle", &icons::CHART_UP, "Cycle Type", false)
                        .on_press(|s: &mut AppState| {
                            if !s.workbook.active().charts.is_empty() {
                                s.cycle_chart_kind(0);
                            }
                        }))
                ))
                .child(ribbon_divider())
                .child(ribbon_group("Visibility", row().gap(4.0).items_center()
                    .child(ribbon_large_btn("ctx-ch-hide", &icons::EYE_OFF, "Hide Panel", false)
                        .on_press(|s: &mut AppState| {
                            s.show_charts = false;
                            s.set_ribbon_tab_id("home".into());
                        }))
                    .child(ribbon_large_btn("ctx-ch-del", &icons::TRASH, "Remove", false)
                        .on_press(|s: &mut AppState| {
                            let len = s.workbook.active().charts.len();
                            if len > 0 {
                                s.delete_chart(len - 1);
                            }
                        }))
                ));
        }
        "ctx-table" => {
            return bar
                .child(ribbon_group("Filter & Sort", row().gap(3.0).items_center()
                    .child(ribbon_large_btn("ctx-tb-clear", &icons::FILTER_OFF, "Clear All", false)
                        .on_press(|s: &mut AppState| s.clear_filter()))
                    .child(ribbon_large_btn("ctx-tb-off", &icons::CLOSE, "Turn Off", false)
                        .on_press(|s: &mut AppState| {
                            if s.filter_enabled { s.toggle_filter(); }
                            if s.group_by_col.is_none() { s.set_ribbon_tab_id("data".into()); }
                        }))
                ))
                .child(ribbon_divider())
                .child(ribbon_group("Grouping", row().gap(3.0).items_center()
                    .child(ribbon_large_btn("ctx-tb-grp", &icons::GROUP_ROWS, "Group By", s.group_by_col.is_some())
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::GroupMenu)))
                    .child(col().gap(2.0)
                        .child(ribbon_small_btn("ctx-tb-exp", &icons::ARROW_DOWN, "Expand All", false)
                            .on_press(|s: &mut AppState| s.expand_all_groups()))
                        .child(ribbon_small_btn("ctx-tb-col", &icons::ARROW_UP, "Ungroup", false)
                            .on_press(|s: &mut AppState| s.set_group_by(None, None)))
                    )
                ))
                .child(ribbon_divider())
                .child(ribbon_group("Summarize", row().gap(3.0).items_center()
                    .child(ribbon_large_btn("ctx-tb-sub", &icons::SUBTOTAL, "Subtotal", false)
                        .on_press(|s: &mut AppState| s.add_subtotal_active()))
                    .child(ribbon_large_btn("ctx-tb-dedupe", &icons::DEDUPE, "Dedupe", false)
                        .on_press(|s: &mut AppState| s.remove_duplicates_active()))
                ));
        }
        "ctx-template" => {
            return bar
                .child(ribbon_group("Template Editor", row().gap(4.0).items_center()
                    .child(ribbon_large_btn("ctx-tpl-done", &icons::CHECK, "Save Defaults", true)
                        .on_press(|s: &mut AppState| {
                            s.finish_editing_template(true);
                            s.set_ribbon_tab_id("home".into());
                        }))
                    .child(ribbon_large_btn("ctx-tpl-restore", &icons::REFRESH, "Restore", false)
                        .on_press(|s: &mut AppState| s.restore_default_templates()))
                ));
        }
        _ => {}
    }

    let Some(tab) = s.ribbon_config.tab_by_id(&s.active_tab_id) else {
        return bar;
    };

    let mut first = true;
    for group in tab.groups.iter().filter(|g| g.visible) {
        if !first {
            bar = bar.child(ribbon_divider().key(format!("rb-div-{}", group.id)));
        }
        first = false;
        let grp_el = if RibbonConfig::is_unmodified_builtin_group(group) {
            render_builtin_ribbon_group(s, group.builtin_key.as_deref().unwrap_or(""))
        } else {
            render_custom_ribbon_group(s, group)
        };
        bar = bar.child(grp_el.key(format!("rb-grp-{}", group.id)));
    }

    bar
}

fn render_custom_ribbon_group(s: &AppState, group: &RibbonGroupConfig) -> El {
    let mut content = row().gap(2.0).items_center();
    if group.commands.is_empty() {
        content = content.child(
            text("(Empty)")
                .font(ui_style(10.2, 400.0, true, false))
                .color(c_text_muted())
        );
    } else if group.commands.len() <= 3 {
        for (ci, &cmd) in group.commands.iter().enumerate() {
            let active = s.command_is_active(cmd);
            content = content.child(
                ribbon_large_btn_owned(
                    format!("cg-{}-{ci}", group.id),
                    cmd.icon(),
                    cmd.short_label().to_string(),
                    active,
                )
                .on_press(move |s: &mut AppState, tx: &mut rune::Tx| s.execute_command(cmd, tx))
            );
        }
    } else {
        // Pack commands cleanly in 2-row compact columns so custom groups stay neat & dense
        for (chunk_i, chunk) in group.commands.chunks(2).enumerate() {
            let mut col_el = col().gap(2.0);
            for (ci, &cmd) in chunk.iter().enumerate() {
                let active = s.command_is_active(cmd);
                col_el = col_el.child(
                    ribbon_small_btn_owned(
                        format!("cg-{}-{chunk_i}-{ci}", group.id),
                        cmd.icon(),
                        cmd.short_label().to_string(),
                        active,
                    )
                    .on_press(move |s: &mut AppState, tx: &mut rune::Tx| s.execute_command(cmd, tx))
                );
            }
            content = content.child(col_el);
        }
    }
    ribbon_group_owned(group.label.clone(), content)
}

fn render_builtin_ribbon_group(s: &AppState, key: &str) -> El {
    let sheet = s.workbook.active();
    let active_style = sheet.get_style(s.active);
    let eff_align = sheet.effective_align(s.active);
    let tc_color = active_style.text_color.map(Color::srgb).unwrap_or_else(c_text_primary);
    let pct = (s.zoom * 100.0).round() as i32;

    match key {
        "home-clipboard" => ribbon_group(
            "Clipboard",
            row()
                .gap(2.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-paste", &icons::PASTE, "Paste", false)
                        .on_press(|s: &mut AppState| s.paste_active())
                )
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            ribbon_small_btn("rb-cut", &icons::CUT, "Cut", false)
                                .on_press(|s: &mut AppState| s.cut_active())
                        )
                        .child(
                            ribbon_small_btn("rb-copy", &icons::COPY, "Copy", false)
                                .on_press(|s: &mut AppState| s.copy_active())
                        )
                        .child(
                            ribbon_small_btn("rb-clear-fmt", &icons::COPY, "w/ Hdr", false)
                                .on_press(|s: &mut AppState| s.copy_active_with_headers(true))
                        )
                ),
        ),
        "home-font" => ribbon_group(
            "Font",
            col()
                .gap(3.0)
                .items_start()
                .child(
                    row()
                        .gap(2.0)
                        .items_center()
                        .child(
                            row()
                                .key("rb-format")
                                .w(104.0)
                                .h(23.0)
                                .px(6.0)
                                .gap(4.0)
                                .items_center()
                                .justify_between()
                                .radius(4.0)
                                .fill(if s.popover == PopoverKind::FormatMenu { c_accent_pill() } else { c_canvas_bg() })
                                .border(1.0, c_ribbon_divider())
                                .hover(c_ribbon_hover())
                                .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FormatMenu))
                                .child(
                                    text(active_style.format.label())
                                        .font(ui_style(11.0, 450.0, false, false))
                                        .color(c_text_primary())
                                )
                                .child(icon(&icons::CHEVRON_DOWN, 10.0).color(c_text_muted()))
                        )
                        .child(
                            el()
                                .key("rb-bold")
                                .size(23.0, 23.0)
                                .center()
                                .radius(4.0)
                                .fill(if active_style.bold { c_accent_pill() } else { Color::TRANSPARENT })
                                .hover(if active_style.bold { c_accent_pill() } else { c_ribbon_hover() })
                                .label("Bold")
                                .on_press(|s: &mut AppState| s.toggle_bold())
                                .child(
                                    text("B")
                                        .font(ui_style(12.5, 700.0, false, false))
                                        .color(if active_style.bold { c_accent_text() } else { c_toolbar_icon() })
                                )
                        )
                        .child(
                            el()
                                .key("rb-italic")
                                .size(23.0, 23.0)
                                .center()
                                .radius(4.0)
                                .fill(if active_style.italic { c_accent_pill() } else { Color::TRANSPARENT })
                                .hover(if active_style.italic { c_accent_pill() } else { c_ribbon_hover() })
                                .label("Italic")
                                .on_press(|s: &mut AppState| s.toggle_italic())
                                .child(
                                    text("I")
                                        .font(ui_style(12.5, 500.0, true, false))
                                        .color(if active_style.italic { c_accent_text() } else { c_toolbar_icon() })
                                )
                        )
                )
                .child(
                    row()
                        .gap(2.0)
                        .items_center()
                        .child(
                            col()
                                .key("rb-text-color")
                                .size(24.0, 23.0)
                                .items_center()
                                .justify_center()
                                .gap(1.0)
                                .radius(4.0)
                                .fill(if s.popover == PopoverKind::TextColor { c_accent_pill() } else { Color::TRANSPARENT })
                                .hover(c_ribbon_hover())
                                .label("Text color")
                                .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::TextColor))
                                .child(text("A").font(ui_style(11.4, 600.0, false, false)).color(c_toolbar_icon()))
                                .child(el().w(12.0).h(2.0).radius(1.0).fill(tc_color))
                        )
                        .child(
                            ribbon_icon_btn("rb-fill-color", &icons::FILL_BUCKET, 14.0, s.popover == PopoverKind::FillColor, "Fill color")
                                .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FillColor))
                        )
                        .child(
                            ribbon_icon_btn("rb-fmt-eraser", &icons::ERASER, 13.5, false, "Clear formatting")
                                .on_press(|s: &mut AppState| s.clear_formatting_selected())
                        )
                        .child(el().w(1.0).h(15.0).mx(1.0).fill(c_ribbon_divider()))
                        .child(
                            ribbon_text_chip("rb-num-curr", "$", active_style.format == NumberFormat::Currency, "Currency")
                                .on_press(|s: &mut AppState| s.set_format(NumberFormat::Currency))
                        )
                        .child(
                            ribbon_text_chip("rb-num-pct", "%", active_style.format == NumberFormat::Percent, "Percent")
                                .on_press(|s: &mut AppState| s.set_format(NumberFormat::Percent))
                        )
                        .child(
                            ribbon_text_chip("rb-num-num", "#", active_style.format == NumberFormat::Number, "Number")
                                .on_press(|s: &mut AppState| s.set_format(NumberFormat::Number))
                        )
                        .child(
                            ribbon_icon_btn("rb-num-date", &icons::CALENDAR, 13.0, active_style.format == NumberFormat::Date, "Date")
                                .on_press(|s: &mut AppState| s.set_format(NumberFormat::Date))
                        )
                ),
        ),
        "home-alignment" => ribbon_group(
            "Alignment",
            col()
                .gap(2.0)
                .items_center()
                .child(
                    row()
                        .gap(1.0)
                        .items_center()
                        .child(
                            ribbon_icon_btn("rb-align-top", &icons::ALIGN_TOP, 14.5, active_style.valign == VAlign::Top, "Top align")
                                .on_press(|s: &mut AppState| s.set_valign(VAlign::Top))
                        )
                        .child(
                            ribbon_icon_btn("rb-align-middle", &icons::ALIGN_MIDDLE, 14.5, active_style.valign == VAlign::Middle, "Middle align")
                                .on_press(|s: &mut AppState| s.set_valign(VAlign::Middle))
                        )
                        .child(
                            ribbon_icon_btn("rb-align-bottom", &icons::ALIGN_BOTTOM, 14.5, active_style.valign == VAlign::Bottom, "Bottom align")
                                .on_press(|s: &mut AppState| s.set_valign(VAlign::Bottom))
                        )
                )
                .child(
                    row()
                        .gap(1.0)
                        .items_center()
                        .child(
                            ribbon_icon_btn("rb-align-left", &icons::ALIGN_LEFT, 14.5, eff_align == HAlign::Left, "Align left")
                                .on_press(|s: &mut AppState| s.set_align(HAlign::Left))
                        )
                        .child(
                            ribbon_icon_btn("rb-align-center", &icons::ALIGN_CENTER, 14.5, eff_align == HAlign::Center, "Align center")
                                .on_press(|s: &mut AppState| s.set_align(HAlign::Center))
                        )
                        .child(
                            ribbon_icon_btn("rb-align-right", &icons::ALIGN_RIGHT, 14.5, eff_align == HAlign::Right, "Align right")
                                .on_press(|s: &mut AppState| s.set_align(HAlign::Right))
                        )
                ),
        ),
        "home-cells" => ribbon_group(
            "Cells",
            row()
                .gap(2.0)
                .items_center()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-ins-row", &icons::ROW_INSERT, "+ Row", false)
                                .on_press(|s: &mut AppState| s.insert_row_at_active())
                        )
                        .child(
                            ribbon_small_btn("rb-del-row", &icons::ROW_DELETE, "− Row", false)
                                .on_press(|s: &mut AppState| s.delete_row_at_active())
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-ins-col", &icons::COL_INSERT, "+ Col", false)
                                .on_press(|s: &mut AppState| s.insert_col_at_active())
                        )
                        .child(
                            ribbon_small_btn("rb-del-col", &icons::COL_DELETE, "− Col", false)
                                .on_press(|s: &mut AppState| s.delete_col_at_active())
                        )
                ),
        ),
        "home-styles" => ribbon_group(
            "Styles",
            row()
                .gap(3.0)
                .items_center()
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            row()
                                .gap(3.0)
                                .child(style_preset_chip("rb-st-header", "Header", 0xDCECE0, 0x1B1F1C, true, false, "header"))
                                .child(style_preset_chip("rb-st-total", "Total", 0xF1F3F1, 0x236B42, true, false, "total"))
                        )
                        .child(
                            row()
                                .gap(3.0)
                                .child(style_preset_chip("rb-st-accent", "Accent", 0xFDF1C2, 0x9A6700, true, false, "accent"))
                                .child(style_preset_chip("rb-st-note", "Note", 0xDCE7FA, 0x2557A7, false, true, "note"))
                        )
                )
                .child(
                    el()
                        .key("rb-st-more")
                        .w(14.0)
                        .h(47.0)
                        .center()
                        .radius(4.0)
                        .fill(if s.popover == PopoverKind::StylesGalleryMenu { c_accent_pill() } else { c_canvas_bg() })
                        .border(1.0, c_ribbon_divider())
                        .hover(c_ribbon_hover())
                        .label("More cell styles")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::StylesGalleryMenu))
                        .child(icon(&icons::CHEVRON_DOWN, 10.0).color(c_text_secondary()))
                ),
        ),
        "home-tools" => ribbon_group(
            "Tools",
            row()
                .gap(1.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-sigma", &icons::SIGMA, "Formulas", s.popover == PopoverKind::FunctionsMenu)
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FunctionsMenu))
                )
                .child(
                    ribbon_large_btn("rb-charts", &icons::BAR_CHART, "Charts", s.show_charts)
                        .on_press(|s: &mut AppState| {
                            if s.workbook.active().charts.is_empty() && !s.show_charts {
                                s.add_chart_from_selection();
                            } else {
                                s.toggle_charts();
                            }
                        })
                )
                .child(
                    ribbon_large_btn("rb-more", &icons::MORE_CIRCLE, "More", s.popover == PopoverKind::MoreMenu)
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::MoreMenu))
                ),
        ),
        "insert-charts" => ribbon_group(
            "Charts",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-ins-chart", &icons::BAR_CHART, "Add Chart", false)
                        .on_press(|s: &mut AppState| s.add_chart_from_selection())
                )
                .child(
                    ribbon_large_btn("rb-tog-charts", &icons::CHART_UP, "Show/Hide", s.show_charts)
                        .on_press(|s: &mut AppState| s.toggle_charts())
                ),
        ),
        "insert-sheets" => ribbon_group(
            "Sheets",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-new-sheet", &icons::COMPOSE, "New", matches!(s.popover, PopoverKind::NewMenu))
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::NewMenu))
                )
                .child(
                    ribbon_large_btn("rb-from-tpl", &icons::TEMPLATES, "Templates", false)
                        .on_press(|s: &mut AppState| s.open_templates_modal())
                )
                .child(
                    ribbon_small_btn("rb-dup-sheet", &icons::COPY, "Duplicate", false)
                        .on_press(|s: &mut AppState| s.duplicate_active_sheet())
                ),
        ),
        "insert-data" => ribbon_group(
            "Data",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-ins-qfx", &icons::UPLOAD, "Import QFX", false)
                        .on_press(|s: &mut AppState| s.import_qfx_dialog())
                )
                .child(
                    ribbon_large_btn("rb-ins-csv", &icons::DOWNLOAD, "Export CSV", false)
                        .on_press(|s: &mut AppState| s.export_active_csv())
                ),
        ),
        "insert-organize" => ribbon_group(
            "Organize",
            col()
                .gap(3.0)
                .child(
                    ribbon_small_btn("rb-new-folder", &icons::FOLDER_PLUS, "New Folder…", false)
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_new_folder_modal(tx))
                )
                .child(
                    ribbon_small_btn("rb-save-tpl", &icons::SAVE, "Save as Template", false)
                        .on_press(|s: &mut AppState| s.save_active_as_template())
                ),
        ),
        "formulas-autosum" => ribbon_group(
            "AutoSum",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-fn-sum", &icons::SIGMA, "AutoSum", false)
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=SUM(D2:D8)", tx))
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-fn-avg", &icons::HASH, "AVERAGE", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=AVERAGE(D2:D8)", tx))
                        )
                        .child(
                            ribbon_small_btn("rb-fn-cnt", &icons::HASH, "COUNT", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=COUNT(D2:D8)", tx))
                        )
                        .child(
                            ribbon_small_btn("rb-fn-max", &icons::HASH, "MIN / MAX", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=MAX(D2:D8)", tx))
                        )
                ),
        ),
        "formulas-logic" => ribbon_group(
            "Logic & Lookup",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-fn-if", &icons::SIGMA, "IF", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=IF(D2>100, \"High\", \"Low\")", tx))
                        )
                        .child(
                            ribbon_small_btn("rb-fn-countif", &icons::SIGMA, "COUNTIF", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=COUNTIF(E2:E8, \"Booked\")", tx))
                        )
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-fn-sumif", &icons::SIGMA, "SUMIF", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=SUMIF(E2:E8, \"Booked\", D2:D8)", tx))
                        )
                        .child(
                            ribbon_small_btn("rb-fn-vlookup", &icons::SIGMA, "VLOOKUP", false)
                                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=VLOOKUP(\"Booked\", E2:E8, 1, FALSE)", tx))
                        )
                ),
        ),
        "formulas-date" => ribbon_group(
            "Date",
            col()
                .gap(3.0)
                .child(
                    ribbon_small_btn("rb-fn-today", &icons::CALENDAR, "TODAY()", false)
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=TODAY()", tx))
                )
                .child(
                    ribbon_small_btn("rb-fn-days", &icons::CALENDAR, "DAYS(…)", false)
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.insert_function_snippet("=DAYS(\"Apr 18, 2027\", \"Apr 10, 2027\")", tx))
                ),
        ),
        "formulas-library" => ribbon_group(
            "Library",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-fn-all", &icons::SIGMA, "All f(x)", s.popover == PopoverKind::FunctionsMenu)
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FunctionsMenu))
                )
                .child(
                    ribbon_large_btn("rb-fn-clear", &icons::ERASER, "Clear Cell", false)
                        .on_press(|s: &mut AppState| s.clear_selected())
                ),
        ),
        "file-workbook" => ribbon_group(
            "Workbook",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-file-new", &icons::COMPOSE, "New", s.show_file_new_modal)
                        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_file_new_modal(NewItemKind::Sheet, tx))
                )
                .child(
                    ribbon_large_btn("rb-file-save", &icons::SAVE, "Save", false)
                        .on_press(|s: &mut AppState| s.save_now())
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-file-dup", &icons::COPY, "Duplicate", false)
                                .on_press(|s: &mut AppState| s.duplicate_active_sheet())
                        )
                        .child(
                            ribbon_small_btn("rb-file-del", &icons::TRASH, "Delete Sheet", false)
                                .on_press(|s: &mut AppState| s.delete_active_sheet())
                        )
                ),
        ),
        "file-templates" => ribbon_group(
            "Templates",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-file-tpl", &icons::TEMPLATES, "Gallery", false)
                        .on_press(|s: &mut AppState| s.open_templates_modal())
                )
                .child(
                    ribbon_small_btn("rb-file-save-tpl", &icons::SAVE, "Save Current", false)
                        .on_press(|s: &mut AppState| s.save_active_as_template())
                ),
        ),
        "file-io" => ribbon_group(
            "Import / Export",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-file-qfx", &icons::UPLOAD, "Import QFX", false)
                        .on_press(|s: &mut AppState| s.import_qfx_dialog())
                )
                .child(
                    ribbon_large_btn("rb-file-csv", &icons::DOWNLOAD, "Export CSV", false)
                        .on_press(|s: &mut AppState| s.export_active_csv())
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-file-backup", &icons::SAVE, "Backup Binder", false)
                                .on_press(|s: &mut AppState| s.backup_binder())
                        )
                        .child(
                            ribbon_small_btn("rb-file-restore", &icons::UPLOAD, "Restore Binder", false)
                                .on_press(|s: &mut AppState| s.restore_binder())
                        )
                        .child(
                            ribbon_small_btn("rb-file-pdf", &icons::PRINT, "Export PDF", false)
                                .on_press(|s: &mut AppState| s.export_active_pdf())
                        )
                ),
        ),
        "file-sync" => ribbon_group(
            "Cloud Sync",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn_owned("rb-file-sync", &icons::CLOUD, s.sync_place_label(), s.sync_config.dir.is_some())
                        .on_press(|s: &mut AppState| s.open_sync_menu())
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            ribbon_small_btn("rb-file-sync-now", &icons::REFRESH, "Sync Now", false)
                                .on_press(|s: &mut AppState| s.sync_now())
                        )
                        .child(
                            ribbon_small_btn("rb-file-sync-dir", &icons::FOLDER, "Show Folder", false)
                                .on_press(|s: &mut AppState| s.open_sync_folder())
                        )
                        .child(
                            ribbon_small_btn("rb-file-options", &icons::PALETTE, "Options & Updates", false)
                                .on_press(|s: &mut AppState| s.open_backstage(BackstageSection::Options))
                        )
                        .child(
                            ribbon_small_btn("rb-file-about", &icons::HELP_CIRCLE, "About", false)
                                .on_press(|s: &mut AppState| s.open_about_modal())
                        )
                ),
        ),
        "data-get" => ribbon_group(
            "Get Data",
            row()
                .gap(2.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-data-qfx", &icons::UPLOAD, "QFX", false)
                        .on_press(|s: &mut AppState| s.import_qfx_dialog())
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-data-csv-in", &icons::CSV_FILE, "Import CSV", false)
                                .on_press(|s: &mut AppState| s.import_csv_dialog())
                        )
                        .child(
                            ribbon_small_btn("rb-data-csv-out", &icons::DOWNLOAD, "Export CSV", false)
                                .on_press(|s: &mut AppState| s.export_active_csv())
                        )
                ),
        ),
        "data-refresh" => ribbon_group(
            "Queries",
            col()
                .gap(2.0)
                .items_center()
                .child(
                    ribbon_small_btn("rb-data-refresh", &icons::REFRESH, "Refresh All", false)
                        .on_press(|s: &mut AppState| s.refresh_all_data())
                )
                .child(
                    ribbon_small_btn("rb-data-sync", &icons::CLOUD, "Sync", s.sync_config.dir.is_some())
                        .on_press(|s: &mut AppState| s.open_sync_menu())
                ),
        ),
        "data-sort" => ribbon_group(
            "Sort & Filter",
            row()
                .gap(2.0)
                .items_center()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-data-sort-asc", &icons::SORT_ASC, "Sort A–Z", false)
                                .on_press(|s: &mut AppState| s.sort_active_col(true))
                        )
                        .child(
                            ribbon_small_btn("rb-data-sort-desc", &icons::SORT_DESC, "Sort Z–A", false)
                                .on_press(|s: &mut AppState| s.sort_active_col(false))
                        )
                )
                .child(
                    ribbon_large_btn("rb-data-filter", &icons::FILTER, "Filter", s.filter_enabled)
                        .on_press(|s: &mut AppState| s.toggle_filter())
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-data-clear-f", &icons::FILTER_OFF, "Clear", false)
                                .on_press(|s: &mut AppState| s.clear_filter())
                        )
                        .child(
                            ribbon_small_btn("rb-data-reapply", &icons::REFRESH, "Reapply", false)
                                .on_press(|s: &mut AppState| s.reapply_filter())
                        )
                ),
        ),
        "data-tools" => ribbon_group(
            "Data Tools",
            row()
                .gap(2.0)
                .items_center()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-data-dedupe", &icons::DEDUPE, "Dedupe", false)
                                .on_press(|s: &mut AppState| s.remove_duplicates_active())
                        )
                        .child(
                            ribbon_small_btn("rb-data-split", &icons::SPLIT_COLS, "Split Cols", false)
                                .on_press(|s: &mut AppState| s.text_to_columns_active())
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-data-trim", &icons::SPARK_TRIM, "Trim", false)
                                .on_press(|s: &mut AppState| s.trim_selected())
                        )
                        .child(
                            ribbon_small_btn("rb-data-filldown", &icons::FILL_DOWN, "Fill Down", false)
                                .on_press(|s: &mut AppState| s.fill_down_selected())
                        )
                )
                .child(
                    ribbon_large_btn(
                        "rb-data-val",
                        &icons::SHIELD_CHECK,
                        "Validate",
                        s.validation_rule != ValidationRule::None || s.popover == PopoverKind::ValidationMenu,
                    )
                    .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::ValidationMenu))
                )
                .child(
                    ribbon_large_btn(
                        "rb-data-cond",
                        &icons::COND_FMT,
                        "Cond. Fmt",
                        s.popover == PopoverKind::CondFormatMenu || !s.workbook.active().cond_formats.is_empty(),
                    )
                    .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::CondFormatMenu))
                ),
        ),
        "data-outline" => ribbon_group(
            "Outline",
            row()
                .gap(2.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-data-subtotal", &icons::SUBTOTAL, "Subtotal", false)
                        .on_press(|s: &mut AppState| s.add_subtotal_active())
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn(
                                "rb-data-group",
                                &icons::GROUP_ROWS,
                                "Group",
                                s.group_by_col.is_some() || s.popover == PopoverKind::GroupMenu,
                            )
                            .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::GroupMenu))
                        )
                        .child(
                            ribbon_small_btn("rb-data-freeze", &icons::FREEZE_HEADER, "Freeze", s.freeze_header)
                                .on_press(|s: &mut AppState| s.toggle_freeze_header())
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-data-col-l", &icons::CHEVRON_LEFT, "Col ←", false)
                                .on_press(|s: &mut AppState| s.move_active_col(-1))
                        )
                        .child(
                            ribbon_small_btn("rb-data-col-r", &icons::CHEVRON_RIGHT, "Col →", false)
                                .on_press(|s: &mut AppState| s.move_active_col(1))
                        )
                ),
        ),
        "view-display" => ribbon_group(
            "Display",
            row()
                .gap(1.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-view-full", &icons::LAYOUT_FULL, "Full", s.ribbon_mode == RibbonMode::Full)
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Full))
                )
                .child(
                    ribbon_large_btn("rb-view-icons", &icons::LAYOUT_ICONS, "Icons", s.ribbon_mode == RibbonMode::Icons)
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Icons))
                )
                .child(
                    ribbon_large_btn("rb-view-hide", &icons::EYE_OFF, "Hide", s.ribbon_mode == RibbonMode::Hidden)
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Hidden))
                )
                .child(
                    ribbon_large_btn("rb-view-customize", &icons::RIBBON_MODE, "Custom", s.show_customize_modal)
                        .on_press(|s: &mut AppState| s.open_customize_modal(CustomizePane::Ribbon))
                ),
        ),
        "view-panels" => ribbon_group(
            "Panels",
            row()
                .gap(1.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-view-sidebar", &icons::SIDEBAR, "Sidebar", s.sidebar_visible())
                        .on_press(|s: &mut AppState| s.toggle_sidebar())
                )
                .child(
                    ribbon_large_btn("rb-view-charts", &icons::BAR_CHART, "Charts", s.show_charts)
                        .on_press(|s: &mut AppState| s.toggle_charts())
                ),
        ),
        "view-sheet" => ribbon_group(
            "Sheet",
            row()
                .gap(1.0)
                .items_center()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-view-zebra", &icons::ZEBRA, "Zebra", s.zebra_striping)
                                .on_press(|s: &mut AppState| s.toggle_zebra_striping())
                        )
                        .child(
                            ribbon_small_btn_owned(
                                "rb-view-grid",
                                &icons::GRID,
                                s.grid_lines.label().to_string(),
                                s.grid_lines != crate::model::GridLinesMode::Both,
                            )
                            .on_press(|s: &mut AppState| s.cycle_grid_lines())
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-view-f-row", &icons::FREEZE_HEADER, "Row 1", s.freeze_header)
                                .on_press(|s: &mut AppState| s.toggle_freeze_header())
                        )
                        .child(
                            ribbon_small_btn("rb-view-f-col", &icons::FREEZE_COL, "Col A", s.freeze_first_col)
                                .on_press(|s: &mut AppState| s.toggle_freeze_first_col())
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-view-autofit", &icons::AUTOFIT, "Fit Col", false)
                                .on_press(|s: &mut AppState| s.auto_fit_active_col())
                        )
                        .child(
                            ribbon_small_btn("rb-view-fitall", &icons::AUTOFIT, "Fit All", false)
                                .on_press(|s: &mut AppState| s.auto_fit_all_cols())
                        )
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            ribbon_small_btn("rb-view-totals", &icons::SUMMARY_ROW, "Totals", s.show_summary_footer)
                                .on_press(|s: &mut AppState| s.toggle_summary_footer())
                        )
                        .child(
                            ribbon_small_btn(
                                "rb-view-cols",
                                &icons::COLUMNS,
                                "Cols",
                                s.popover == PopoverKind::ColumnChooser || !s.workbook.active().hidden_cols.is_empty(),
                            )
                            .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::ColumnChooser))
                        )
                ),
        ),
        "view-page" => {
            let scale_lbl = s.workbook.active().page_setup.scale_mode.short_label();
            ribbon_group(
                "Page Layout",
                row()
                    .gap(2.0)
                    .items_center()
                    .child(
                        ribbon_large_btn_owned(
                            "rb-page-setup",
                            &icons::PAGE_SETUP,
                            scale_lbl,
                            s.popover == PopoverKind::PageSetupMenu,
                        )
                        .on_press(|s: &mut AppState| s.toggle_page_setup_menu())
                    )
                    .child(
                        ribbon_large_btn("rb-page-preview", &icons::PRINT, "Preview", s.show_print_preview)
                            .on_press(|s: &mut AppState| s.open_print_preview())
                    )
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                ribbon_small_btn("rb-page-breaks", &icons::PAGE_SETUP, "Breaks", s.show_page_breaks)
                                    .on_press(|s: &mut AppState| s.toggle_page_breaks())
                            )
                            .child(
                                ribbon_small_btn("rb-page-html", &icons::DOWNLOAD, "HTML", false)
                                    .on_press(|s: &mut AppState| s.export_print_html())
                            )
                    ),
            )
        }
        "view-zoom" => ribbon_group(
            "Zoom",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_icon_btn("rb-zoom-out", &icons::MINUS, 14.0, false, "Zoom out")
                        .on_press(|s: &mut AppState| s.adjust_zoom(-0.1))
                )
                .child(
                    el()
                        .key("rb-zoom-reset")
                        .h(24.0)
                        .px(10.0)
                        .center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .hover(c_ribbon_hover())
                        .on_press(|s: &mut AppState| s.set_zoom(1.0))
                        .child(
                            text(format!("{pct}%"))
                                .font(ui_style(11.6, 550.0, false, true))
                                .color(c_text_primary())
                        )
                )
                .child(
                    ribbon_icon_btn("rb-zoom-in", &icons::PLUS, 14.0, false, "Zoom in")
                        .on_press(|s: &mut AppState| s.adjust_zoom(0.1))
                ),
        ),
        _ => el(),
    }
}

fn ribbon_icons_bar(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let active_style = sheet.get_style(s.active);
    let eff_align = sheet.effective_align(s.active);
    let tc_color = active_style.text_color.map(Color::srgb).unwrap_or_else(c_text_primary);

    row()
        .key("ribbon-icons-bar")
        .w_full()
        .h(RIBBON_ICONS_H)
        .px(10.0)
        .gap(3.0)
        .items_center()
        .justify_between()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
        .child(
            row()
                .gap(2.0)
                .items_center()
                // Clipboard
                .child(
                    ribbon_icon_btn("ri-paste", &icons::PASTE, 14.5, false, "Paste")
                        .on_press(|s: &mut AppState| s.paste_active())
                )
                .child(
                    ribbon_icon_btn("ri-cut", &icons::CUT, 14.0, false, "Cut")
                        .on_press(|s: &mut AppState| s.cut_active())
                )
                .child(
                    ribbon_icon_btn("ri-copy", &icons::COPY, 14.0, false, "Copy")
                        .on_press(|s: &mut AppState| s.copy_active())
                )
                .child(el().w(1.0).h(18.0).mx(4.0).fill(c_ribbon_divider()))
                // Formatting
                .child(
                    el()
                        .key("ri-bold")
                        .size(26.0, 26.0)
                        .center()
                        .radius(5.0)
                        .fill(if active_style.bold { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(if active_style.bold { c_accent_pill() } else { c_ribbon_hover() })
                        .label("Bold")
                        .on_press(|s: &mut AppState| s.toggle_bold())
                        .child(
                            text("B")
                                .font(ui_style(13.0, 700.0, false, false))
                                .color(if active_style.bold { c_accent_text() } else { c_toolbar_icon() })
                        )
                )
                .child(
                    el()
                        .key("ri-italic")
                        .size(26.0, 26.0)
                        .center()
                        .radius(5.0)
                        .fill(if active_style.italic { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(if active_style.italic { c_accent_pill() } else { c_ribbon_hover() })
                        .label("Italic")
                        .on_press(|s: &mut AppState| s.toggle_italic())
                        .child(
                            text("I")
                                .font(ui_style(13.0, 500.0, true, false))
                                .color(if active_style.italic { c_accent_text() } else { c_toolbar_icon() })
                        )
                )
                .child(
                    col()
                        .key("ri-text-color")
                        .size(26.0, 26.0)
                        .items_center()
                        .justify_center()
                        .gap(1.0)
                        .radius(5.0)
                        .fill(if s.popover == PopoverKind::TextColor { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(c_ribbon_hover())
                        .label("Text color")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::TextColor))
                        .child(text("A").font(ui_style(12.0, 600.0, false, false)).color(c_toolbar_icon()))
                        .child(el().w(12.0).h(2.0).radius(1.0).fill(tc_color))
                )
                .child(
                    ribbon_icon_btn("ri-fill-color", &icons::FILL_BUCKET, 14.5, s.popover == PopoverKind::FillColor, "Fill color")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FillColor))
                )
                .child(
                    ribbon_icon_btn("ri-format", &icons::HASH, 14.0, s.popover == PopoverKind::FormatMenu, "Number format")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FormatMenu))
                )
                .child(
                    ribbon_icon_btn("ri-eraser", &icons::ERASER, 14.0, false, "Clear formatting")
                        .on_press(|s: &mut AppState| s.clear_formatting_selected())
                )
                .child(el().w(1.0).h(18.0).mx(4.0).fill(c_ribbon_divider()))
                // Alignment
                .child(
                    ribbon_icon_btn("ri-align-t", &icons::ALIGN_TOP, 14.5, active_style.valign == VAlign::Top, "Top align")
                        .on_press(|s: &mut AppState| s.set_valign(VAlign::Top))
                )
                .child(
                    ribbon_icon_btn("ri-align-m", &icons::ALIGN_MIDDLE, 14.5, active_style.valign == VAlign::Middle, "Middle align")
                        .on_press(|s: &mut AppState| s.set_valign(VAlign::Middle))
                )
                .child(
                    ribbon_icon_btn("ri-align-b", &icons::ALIGN_BOTTOM, 14.5, active_style.valign == VAlign::Bottom, "Bottom align")
                        .on_press(|s: &mut AppState| s.set_valign(VAlign::Bottom))
                )
                .child(
                    ribbon_icon_btn("ri-align-l", &icons::ALIGN_LEFT, 14.5, eff_align == HAlign::Left, "Align left")
                        .on_press(|s: &mut AppState| s.set_align(HAlign::Left))
                )
                .child(
                    ribbon_icon_btn("ri-align-c", &icons::ALIGN_CENTER, 14.5, eff_align == HAlign::Center, "Align center")
                        .on_press(|s: &mut AppState| s.set_align(HAlign::Center))
                )
                .child(
                    ribbon_icon_btn("ri-align-r", &icons::ALIGN_RIGHT, 14.5, eff_align == HAlign::Right, "Align right")
                        .on_press(|s: &mut AppState| s.set_align(HAlign::Right))
                )
                .child(el().w(1.0).h(18.0).mx(4.0).fill(c_ribbon_divider()))
                // Number quick icons
                .child(
                    ribbon_text_chip("ri-curr", "$", active_style.format == NumberFormat::Currency, "Currency")
                        .on_press(|s: &mut AppState| s.set_format(NumberFormat::Currency))
                )
                .child(
                    ribbon_text_chip("ri-pct", "%", active_style.format == NumberFormat::Percent, "Percent")
                        .on_press(|s: &mut AppState| s.set_format(NumberFormat::Percent))
                )
                .child(el().w(1.0).h(18.0).mx(4.0).fill(c_ribbon_divider()))
                // Cells
                .child(
                    ribbon_icon_btn("ri-ins-row", &icons::ROW_INSERT, 14.5, false, "Insert row")
                        .on_press(|s: &mut AppState| s.insert_row_at_active())
                )
                .child(
                    ribbon_icon_btn("ri-del-row", &icons::ROW_DELETE, 14.5, false, "Delete row")
                        .on_press(|s: &mut AppState| s.delete_row_at_active())
                )
                .child(
                    ribbon_icon_btn("ri-ins-col", &icons::COL_INSERT, 14.5, false, "Insert column")
                        .on_press(|s: &mut AppState| s.insert_col_at_active())
                )
                .child(
                    ribbon_icon_btn("ri-del-col", &icons::COL_DELETE, 14.5, false, "Delete column")
                        .on_press(|s: &mut AppState| s.delete_col_at_active())
                )
                .child(el().w(1.0).h(18.0).mx(4.0).fill(c_ribbon_divider()))
                // Tools
                .child(
                    ribbon_icon_btn("ri-sigma", &icons::SIGMA, 14.0, s.popover == PopoverKind::FunctionsMenu, "Formulas")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FunctionsMenu))
                )
                .child(
                    ribbon_icon_btn("ri-charts", &icons::BAR_CHART, 14.5, s.show_charts, "Toggle charts")
                        .on_press(|s: &mut AppState| {
                            if s.workbook.active().charts.is_empty() && !s.show_charts {
                                s.add_chart_from_selection();
                            } else {
                                s.toggle_charts();
                            }
                        })
                )
                .child(
                    ribbon_icon_btn("ri-qfx", &icons::UPLOAD, 14.0, false, "Import QFX / OFX")
                        .on_press(|s: &mut AppState| s.import_qfx_dialog())
                )
                .child(
                    ribbon_icon_btn("ri-csv", &icons::DOWNLOAD, 14.0, false, "Export CSV")
                        .on_press(|s: &mut AppState| s.export_active_csv())
                )
                .child(
                    ribbon_icon_btn("ri-more", &icons::MORE_CIRCLE, 15.5, s.popover == PopoverKind::MoreMenu, "More actions")
                        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::MoreMenu))
                )
        )
        .child(
            row()
                .gap(2.0)
                .items_center()
                .child(
                    ribbon_icon_btn("ri-expand", &icons::CHEVRON_DOWN, 13.5, false, "Expand full ribbon")
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Full))
                )
                .child(
                    ribbon_icon_btn("ri-hide", &icons::EYE_OFF, 13.0, false, "Hide ribbon")
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Hidden))
                )
        )
}

fn status_bar(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let total_sheets = s.workbook.sheets.len().max(1);
    let idx = s
        .workbook
        .sheets
        .iter()
        .position(|sh| sh.id == s.workbook.active_id)
        .map(|i| i + 1)
        .unwrap_or(1);

    // Width-responsive tiers so the two halves never collide in narrow windows
    // (tiled Hyprland/Omarchy windows are often 600–700px with the sidebar open).
    let pane_w = WINDOW_W.with(|c| c.get()) - if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 };
    let tight = pane_w < 860.0; // drop zoom slider track, shorten labels
    let narrow = pane_w < 680.0; // icon-only status buttons
    let tiny = pane_w < 520.0; // drop zoom -/+ and long left-side text

    let mut left = row().gap(if narrow { 6.0 } else { 10.0 }).items_center().grow(1.0).min_w(0.0);
    left = left.child(
        text(if tight { format!("{idx}/{total_sheets}") } else { format!("Sheet {idx} of {total_sheets}") })
            .font(ui_style(11.0, 450.0, false, true))
            .color(c_text_secondary())
    );
    if sheet.row_count > 100 {
        let start_r = s.row_page * 100 + 1;
        let end_r = ((s.row_page + 1) * 100).min(sheet.row_count);
        left = left
            .child(el().w(1.0).h(12.0).fill(c_ribbon_divider()))
            .child(
                row()
                    .gap(3.0)
                    .items_center()
                    .child(
                        el()
                            .key("status-page-prev")
                            .size(16.0, 16.0)
                            .center()
                            .radius(3.0)
                            .hover(c_hover())
                            .on_press(|s: &mut AppState| s.row_page_step(-1))
                            .child(icon(&icons::CHEVRON_LEFT, 10.0).color(c_text_secondary()))
                    )
                    .child(
                        text(if tight {
                            format!("{start_r}–{end_r}")
                        } else {
                            format!("Rows {start_r}–{end_r} of {}", sheet.row_count)
                        })
                            .font(ui_style(10.6, 500.0, false, true))
                            .color(c_text_secondary())
                    )
                    .child(
                        el()
                            .key("status-page-next")
                            .size(16.0, 16.0)
                            .center()
                            .radius(3.0)
                            .hover(c_hover())
                            .on_press(|s: &mut AppState| s.row_page_step(1))
                            .child(icon(&icons::CHEVRON_RIGHT, 10.0).color(c_text_secondary()))
                    )
            );
    }

    let (sel_a, sel_b) = s.selected_bounds();
    if sel_a != sel_b {
        let stats = sheet.selection_stats(sel_a, sel_b);
        let mut parts = Vec::new();
        if stats.num_count > 0 {
            parts.push(format!("Sum: {:.2}", stats.sum));
            if let (Some(avg), false) = (stats.avg, narrow) {
                parts.push(format!("Avg: {:.2}", avg));
            }
        }
        if !tiny || stats.num_count == 0 {
            parts.push(format!("Count: {}", stats.count));
        }
        left = left
            .child(el().w(1.0).h(12.0).fill(c_ribbon_divider()))
            .child(
                text(parts.join(if narrow { " · " } else { "   ·   " }))
                    .font(ui_style(11.0, 500.0, false, true))
                    .color(c_accent_text())
                    .truncate()
            );
    } else if let Some(msg) = &s.status_toast {
        left = left.child(
            row()
                .h(18.0)
                .px(7.0)
                .gap(5.0)
                .items_center()
                .radius(4.0)
                .fill(c_accent_pill())
                .child(
                    text(msg.clone())
                        .font(ui_style(10.8, 500.0, false, false))
                        .color(c_accent_text())
                        .truncate()
                )
                .child(
                    el()
                        .key("btn-close-toast")
                        .size(14.0, 14.0)
                        .center()
                        .radius(3.0)
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.status_toast = None)
                        .child(icon(&icons::CLOSE, 10.0).color(c_accent_text()))
                )
        );
    } else {
        let mode_label = if s.formula_point_active {
            "Point"
        } else if s.editing_cell {
            "Edit"
        } else {
            "Ready"
        };
        let mode_color = if s.formula_point_active {
            c_ref_highlight()
        } else if s.editing_cell {
            c_accent_text()
        } else {
            c_text_muted()
        };
        left = left
            .child(el().w(1.0).h(12.0).fill(c_ribbon_divider()))
            .child(
                text(if tiny { s.active.a1() } else { format!("{mode_label} · {}", s.active.a1()) })
                    .font(ui_style(11.0, if s.formula_point_active { 600.0 } else { 400.0 }, false, true))
                    .color(mode_color)
                    .truncate()
            );
    }

    // Zoom track (0.8 -> 1.5 mapped to 0..1)
    let pct = (s.zoom * 100.0).round() as i32;
    let frac = ((s.zoom - 0.8) / 0.7).clamp(0.0, 1.0);
    let track_w = 72.0;
    let thumb_x = (track_w - 6.0) * frac;

    let views_btn = row()
        .key("status-views-btn")
        .h(20.0)
        .px(7.0)
        .gap(4.0)
        .items_center()
        .radius(4.0)
        .fill(if s.popover == PopoverKind::RibbonModeStatusMenu { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(c_hover())
        .label("Ribbon views")
        .on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::RibbonModeStatusMenu))
        .child(icon(&icons::GRID, 12.0).color(c_accent()));
    let views_btn = if narrow {
        views_btn
    } else {
        views_btn.child(
            text(if tight { s.ribbon_mode.short_label().to_string() } else { format!("Views · {}", s.ribbon_mode.short_label()) })
                .font(ui_style(10.8, 500.0, false, false))
                .color(c_text_secondary())
        )
    }
    .child(icon(&icons::CHEVRON_DOWN, 9.5).color(c_text_muted()));

    let page_scale_lbl = s.workbook.active().page_setup.scale_mode.short_label();
    let page_btn = row()
        .key("status-page-btn")
        .h(20.0)
        .px(7.0)
        .gap(4.0)
        .items_center()
        .radius(4.0)
        .fill(if s.popover == PopoverKind::PageSetupMenu { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(c_hover())
        .label("Page setup and scaling")
        .on_press(|s: &mut AppState| s.toggle_page_setup_menu())
        .child(icon(&icons::PAGE_SETUP, 11.5).color(c_accent()));
    let page_btn = if narrow {
        page_btn
    } else {
        page_btn.child(
            text(if tight { page_scale_lbl.to_string() } else { format!("Page · {page_scale_lbl}") })
                .font(ui_style(10.8, 500.0, false, true))
                .color(c_text_secondary())
        )
    };

    let reports_btn = row()
        .key("status-reports-btn")
        .h(20.0)
        .px(7.0)
        .gap(4.0)
        .items_center()
        .radius(4.0)
        .fill(if s.show_report_writer { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(c_hover())
        .label("Open Report Writer")
        .on_press(|s: &mut AppState| s.open_report_writer())
        .child(icon(&icons::PRINT, 11.5).color(c_accent()));
    let reports_btn = if narrow {
        reports_btn
    } else {
        reports_btn.child(
            text("Reports")
                .font(ui_style(10.8, 550.0, false, false))
                .color(c_text_secondary())
        )
    };

    let mut right = row()
        .gap(if narrow { 4.0 } else { 6.0 })
        .items_center()
        .child(reports_btn)
        .child(el().w(1.0).h(14.0).fill(c_ribbon_divider()))
        .child(page_btn)
        .child(el().w(1.0).h(14.0).fill(c_ribbon_divider()))
        .child(views_btn)
        .child(el().w(1.0).h(14.0).fill(c_ribbon_divider()))
        .child(
            el()
                .key("status-zoom-pct")
                .px(3.0)
                .h(18.0)
                .center()
                .radius(3.0)
                .hover(c_hover())
                .on_press(|s: &mut AppState| s.set_zoom(1.0))
                .child(
                    text(format!("{pct}%"))
                        .font(ui_style(10.6, 500.0, false, true))
                        .color(c_text_secondary())
                )
        );
    // When tiny, show the percentage alone (click resets); zoom -/+ stay in the View ribbon.
    if !tiny {
        right = right.child(
            el()
                .key("status-zoom-out")
                .size(18.0, 18.0)
                .center()
                .radius(3.0)
                .hover(c_hover())
                .label("Zoom out")
                .on_press(|s: &mut AppState| s.adjust_zoom(-0.1))
                .child(icon(&icons::MINUS, 11.0).color(c_text_secondary()))
        );
        if !tight {
            right = right.child(
            el()
                .w(track_w)
                .h(14.0)
                .items_center()
                .child(
                    el()
                        .w(track_w)
                        .h(2.0)
                        .radius(1.0)
                        .fill(c_ribbon_divider())
                )
                .child(
                    el()
                        .size(6.0, 10.0)
                        .radius(2.0)
                        .fill(c_accent())
                        .absolute(thumb_x, 2.0)
                )
            );
        }
        right = right.child(
            el()
                .key("status-zoom-in")
                .size(18.0, 18.0)
                .center()
                .radius(3.0)
                .hover(c_hover())
                .label("Zoom in")
                .on_press(|s: &mut AppState| s.adjust_zoom(0.1))
                .child(icon(&icons::PLUS, 11.0).color(c_text_secondary()))
        );
    }

    row()
        .key("status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(10.0)
        .items_center()
        .justify_between()
        .fill(c_status_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_ribbon_divider())
        .child(left)
        .child(right)
}

fn ribbon_divider() -> El {
    el().w(1.0).h(66.0).mx(2.0).fill(c_ribbon_divider())
}

fn ribbon_group(label: &'static str, content: El) -> El {
    ribbon_group_owned(label.to_string(), content)
}

fn ribbon_group_owned(label: String, content: El) -> El {
    col()
        .h(RIBBON_FULL_H - 8.0)
        .px(3.0)
        .justify_between()
        .items_center()
        .child(
            el()
                .grow(1.0)
                .items_center()
                .justify_center()
                .child(content)
        )
        .child(
            text(label)
                .font(ui_style(9.6, 500.0, false, false))
                .color(c_text_muted())
        )
}

fn ribbon_large_btn(key: &'static str, ic: &'static rune::Icon, label: &'static str, active: bool) -> El {
    ribbon_large_btn_owned(key.to_string(), ic, label.to_string(), active)
}

fn ribbon_large_btn_owned(key: impl Into<String>, ic: &'static rune::Icon, label: String, active: bool) -> El {
    col()
        .key(key.into())
        .min_w(38.0)
        .h(54.0)
        .px(4.0)
        .gap(3.0)
        .items_center()
        .justify_center()
        .radius(5.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_ribbon_hover() })
        .child(icon(ic, 19.0).color(if active { c_accent_text() } else { c_accent() }))
        .child(
            text(label)
                .font(ui_style(10.0, if active { 600.0 } else { 500.0 }, false, false))
                .color(if active { c_accent_text() } else { c_text_primary() })
                .truncate()
        )
}

fn ribbon_small_btn(key: &'static str, ic: &'static rune::Icon, label: &'static str, active: bool) -> El {
    ribbon_small_btn_owned(key.to_string(), ic, label.to_string(), active)
}

fn ribbon_small_btn_owned(key: impl Into<String>, ic: &'static rune::Icon, label: String, active: bool) -> El {
    row()
        .key(key.into())
        .h(18.0)
        .px(4.0)
        .gap(3.0)
        .items_center()
        .radius(4.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_ribbon_hover() })
        .child(icon(ic, 11.5).color(if active { c_accent_text() } else { c_toolbar_icon() }))
        .child(
            text(label)
                .font(ui_style(10.2, if active { 600.0 } else { 450.0 }, false, false))
                .color(if active { c_accent_text() } else { c_text_primary() })
        )
}

fn ribbon_icon_btn(key: &'static str, ic: &'static rune::Icon, sz: f32, active: bool, label: &'static str) -> El {
    el()
        .key(key)
        .size(24.0, 23.0)
        .center()
        .radius(4.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_ribbon_hover() })
        .label(label)
        .child(icon(ic, sz).color(if active { c_accent_text() } else { c_toolbar_icon() }))
}

fn ribbon_text_chip(key: &'static str, label: &'static str, active: bool, aria: &'static str) -> El {
    el()
        .key(key)
        .size(22.0, 23.0)
        .center()
        .radius(4.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_ribbon_hover() })
        .label(aria)
        .child(
            text(label)
                .font(ui_style(12.0, 600.0, false, true))
                .color(if active { c_accent_text() } else { c_toolbar_icon() })
        )
}

fn style_preset_chip(
    key: &'static str,
    label: &'static str,
    fill_hex: u32,
    text_hex: u32,
    bold: bool,
    italic: bool,
    preset: &'static str,
) -> El {
    row()
        .key(key)
        .w(66.0)
        .h(22.0)
        .px(4.0)
        .gap(4.0)
        .items_center()
        .radius(4.0)
        .fill(c_canvas_bg())
        .border(1.0, c_ribbon_divider())
        .hover(c_ribbon_hover())
        .on_press(move |s: &mut AppState| s.apply_preset_style(preset))
        .child(
            el()
                .w(18.0)
                .h(14.0)
                .center()
                .radius(2.5)
                .fill(Color::srgb(fill_hex))
                .child(
                    text("A")
                        .font(ui_style(9.5, if bold { 700.0 } else { 500.0 }, italic, false))
                        .color(Color::srgb(text_hex))
                )
        )
        .child(
            text(label)
                .font(ui_style(9.6, 500.0, false, false))
                .color(c_text_primary())
                .truncate()
        )
}

fn chrome_icon_btn(key: &'static str, ic: &'static rune::Icon, sz: f32, enabled: bool, label: &'static str) -> El {
    chrome_icon_btn_owned(key.to_string(), ic, sz, enabled, label)
}

fn chrome_icon_btn_owned(key: impl Into<String>, ic: &'static rune::Icon, sz: f32, enabled: bool, label: &'static str) -> El {
    el()
        .key(key.into())
        .size(24.0, 24.0)
        .center()
        .radius(5.0)
        .hover(if enabled { c_chrome_hover() } else { Color::TRANSPARENT })
        .label(label)
        .child(icon(ic, sz).color(if enabled { c_chrome_text() } else { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x55) }))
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
    let vis_cols = sheet.visible_cols();
    let (sel_a, sel_b) = s.selected_bounds();
    let ref_ranges = s.formula_refs_for_active();
    let invalid_cells = sheet.invalid_cells_for_rule(s.validation_col, s.validation_rule);
    let last_row = sheet.last_data_row();
    let data_rows: Vec<usize> = (1..=last_row)
        .filter(|&r| {
            (!s.filter_enabled || sheet.row_passes_filters(r, &s.column_filters, &s.filter_text))
                && (!s.find_filter_mode || sheet.row_matches_find(r, &s.find_query.text, &vis_cols))
        })
        .collect();
    let cond_map = sheet.eval_cond_formats(&data_rows);
    let find_hits = s.current_find_hits();
    let find_hit_set: HashSet<CellPos> = find_hits.iter().copied().collect();
    let active_find_hit = if !find_hits.is_empty() {
        Some(find_hits[s.find_match_idx.min(find_hits.len() - 1)])
    } else {
        None
    };
    let (col_breaks, row_breaks): (HashSet<usize>, HashSet<usize>) = if s.show_page_breaks {
        let (vis_cols, vis_rows_vec) = s.effective_print_bounds();
        let layout = sheet.page_layout(&vis_cols, vis_rows_vec.len() + usize::from(s.show_summary_footer));
        let cb = layout
            .col_breaks
            .iter()
            .filter_map(|&bi| bi.checked_sub(1).and_then(|i| vis_cols.get(i).copied()))
            .collect();
        let rb = layout
            .row_breaks
            .iter()
            .filter_map(|&bi| bi.checked_sub(1).and_then(|i| vis_rows_vec.get(i).copied()))
            .collect();
        (cb, rb)
    } else {
        (HashSet::new(), HashSet::new())
    };
    let gctx = GridCtx {
        vis_cols: &vis_cols,
        cond_map: &cond_map,
        find_hit_set: &find_hit_set,
        active_find_hit,
        col_breaks: &col_breaks,
        row_breaks: &row_breaks,
    };
    let z = s.zoom;
    let col_hdr_h = COL_HDR_H * z;
    let row_hdr_w = ROW_HDR_W * z;
    let row_h = ROW_H * z;

    // Column header row (with sort indicator + double-click auto-fit!)
    let mut hdr_row = row()
        .key("col-headers")
        .h(col_hdr_h)
        .fill(c_header_bg())
        .child(
            el()
                .w(row_hdr_w)
                .h(col_hdr_h)
                .fill(c_header_bg())
                .border_sides([0.0, 1.0, 1.0, 0.0], c_grid_line())
        );

    for &c in &vis_cols {
        let w = sheet.col_width(c) * z;
        let is_sel_col = c >= sel_a.col && c <= sel_b.col;
        let sorted = s.sort_state.filter(|(sc, _)| *sc == c).map(|(_, asc)| asc);
        let is_pb = gctx.col_breaks.contains(&c);
        let in_pa_col = sheet.page_setup.print_area.is_some_and(|(a, b)| c >= a.col && c <= b.col);
        let right_c = if is_pb {
            Color::srgb(0x2563EB)
        } else if s.freeze_first_col && c == 0 {
            c_accent()
        } else {
            c_grid_line()
        };
        let right_w = if is_pb || (s.freeze_first_col && c == 0) { 2.0 } else { 1.0 };
        let hdr_bg = if is_sel_col {
            c_header_active_bg()
        } else if in_pa_col {
            Color::srgba_u8(0x25, 0x63, 0xEB, 0x16)
        } else {
            c_header_bg()
        };
        let mut hdr = row()
            .key(format!("col-hdr-{c}"))
            .w(w)
            .h(col_hdr_h)
            .gap(3.0)
            .center()
            .fill(hdr_bg)
            .border_sides(
                [0.0, right_w, if is_sel_col { 1.5 } else { 1.0 }, 0.0],
                if is_sel_col { c_accent() } else { right_c },
            )
            .on_press(move |s: &mut AppState| {
                let last_row = s.workbook.active().row_count.saturating_sub(1);
                s.active = CellPos::new(c, 0);
                s.sel_end = CellPos::new(c, last_row);
                s.formula_edit = rune::TextEdit::new(s.workbook.active().get_raw(s.active).to_string());
            })
            .on_double_press(move |s: &mut AppState, _tx: &mut rune::Tx| {
                s.active.col = c;
                s.auto_fit_active_col();
            })
            .child(
                text(col_to_letters(c))
                    .font(ui_style(11.5 * z, if is_sel_col { 600.0 } else { 500.0 }, false, false))
                    .color(if is_sel_col { c_accent_text() } else { c_text_muted() })
            );
        if let Some(asc) = sorted {
            hdr = hdr.child(
                el()
                    .key(format!("col-sort-btn-{c}"))
                    .size(14.0 * z, 14.0 * z)
                    .center()
                    .radius(3.0)
                    .hover(c_accent_pill())
                    .label("Cycle sort order")
                    .on_press(move |s: &mut AppState| s.cycle_sort_col(c))
                    .child(
                        icon(if asc { &icons::ARROW_UP } else { &icons::ARROW_DOWN }, 10.0 * z)
                            .color(c_accent()),
                    ),
            );
        }
        hdr_row = hdr_row.child(hdr);
    }

    let mut sticky_top = col().key("sticky-grid-top").child(hdr_row);
    let body_start_row = if s.freeze_header {
        sticky_top = sticky_top.child(render_grid_row(
            s,
            0,
            sel_a,
            sel_b,
            &ref_ranges,
            &invalid_cells,
            &gctx,
            z,
            row_hdr_w,
            row_h,
            false,
        ));
        1
    } else {
        0
    };

    let mut body_rows = col().key("grid-rows");

    if let Some(gcol) = s.group_by_col {
        // Multi-level collapsible row grouping (preserves header row 0 above!)
        if !s.freeze_header {
            body_rows = body_rows.child(render_grid_row(
                s,
                0,
                sel_a,
                sel_b,
                &ref_ranges,
                &invalid_cells,
                &gctx,
                z,
                row_hdr_w,
                row_h,
                false,
            ));
        }
        let last = sheet.last_data_row();
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        let mut idx_map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for r in 1..=last {
            if s.filter_enabled && !sheet.row_passes_filters(r, &s.column_filters, &s.filter_text) {
                continue;
            }
            if s.find_filter_mode && !sheet.row_matches_find(r, &s.find_query.text, &vis_cols) {
                continue;
            }
            let raw_lbl = sheet.display_text(CellPos::new(gcol, r)).trim().to_string();
            let lbl = if raw_lbl.is_empty() { "(Blanks)".to_string() } else { raw_lbl };
            if let Some(&gi) = idx_map.get(&lbl) {
                groups[gi].1.push(r);
            } else {
                idx_map.insert(lbl.clone(), groups.len());
                groups.push((lbl, vec![r]));
            }
        }
        let total_w: f32 = row_hdr_w + vis_cols.iter().map(|&c| sheet.col_width(c) * z).sum::<f32>();
        for (glbl, g_rows) in groups {
            let gkey = format!("g1:{gcol}:{glbl}");
            let collapsed = s.collapsed_groups.contains(&gkey);
            let sum_txt = sheet
                .sum_for_rows(&g_rows, gcol)
                .map(|(_, sum)| format!("  ·  Sum: {sum:.2}"))
                .unwrap_or_default();
            let gkey_cb = gkey.clone();
            let g_hdr = row()
                .key(format!("grp-hdr-{gkey}"))
                .w(total_w)
                .h(row_h)
                .px(10.0)
                .gap(7.0)
                .items_center()
                .fill(Color::srgb(0xEAF1EB))
                .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
                .hover(c_accent_pill())
                .on_press(move |s: &mut AppState| s.toggle_group_collapsed(gkey_cb.clone()))
                .child(
                    icon(
                        if collapsed { &icons::CHEVRON_RIGHT } else { &icons::CHEVRON_DOWN },
                        12.0 * z,
                    )
                    .color(c_accent()),
                )
                .child(
                    text(format!("{glbl} ({} rows){sum_txt}", g_rows.len()))
                        .font(ui_style(11.6 * z, 650.0, false, true))
                        .color(c_accent_text()),
                );
            body_rows = body_rows.child(g_hdr);
            if collapsed {
                continue;
            }
            if let Some(gcol2) = s.group_by_col_2 {
                let mut sub_groups: Vec<(String, Vec<usize>)> = Vec::new();
                let mut sub_map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
                for &r in &g_rows {
                    let sraw = sheet.display_text(CellPos::new(gcol2, r)).trim().to_string();
                    let slbl = if sraw.is_empty() { "(Blanks)".to_string() } else { sraw };
                    if let Some(&si) = sub_map.get(&slbl) {
                        sub_groups[si].1.push(r);
                    } else {
                        sub_map.insert(slbl.clone(), sub_groups.len());
                        sub_groups.push((slbl, vec![r]));
                    }
                }
                for (slbl, s_rows) in sub_groups {
                    let skey = format!("g2:{gcol}:{glbl}:{gcol2}:{slbl}");
                    let scollapsed = s.collapsed_groups.contains(&skey);
                    let skey_cb = skey.clone();
                    body_rows = body_rows.child(
                        row()
                            .key(format!("grp-hdr-{skey}"))
                            .w(total_w)
                            .h(row_h * 0.92)
                            .pl(28.0)
                            .pr(10.0)
                            .gap(6.0)
                            .items_center()
                            .fill(Color::srgb(0xF3F6F3))
                            .border_sides([0.0, 0.0, 1.0, 0.0], c_grid_line())
                            .hover(c_accent_pill())
                            .on_press(move |s: &mut AppState| s.toggle_group_collapsed(skey_cb.clone()))
                            .child(
                                icon(
                                    if scollapsed { &icons::CHEVRON_RIGHT } else { &icons::CHEVRON_DOWN },
                                    10.5 * z,
                                )
                                .color(c_text_secondary()),
                            )
                            .child(
                                text(format!("{slbl} ({})", s_rows.len()))
                                    .font(ui_style(11.0 * z, 600.0, false, true))
                                    .color(c_text_secondary()),
                            ),
                    );
                    if !scollapsed {
                        for (i, &r) in s_rows.iter().enumerate() {
                            body_rows = body_rows.child(render_grid_row(
                                s,
                                r,
                                sel_a,
                                sel_b,
                                &ref_ranges,
                                &invalid_cells,
                                &gctx,
                                z,
                                row_hdr_w,
                                row_h,
                                i % 2 == 1,
                            ));
                        }
                    }
                }
            } else {
                for (i, &r) in g_rows.iter().enumerate() {
                    body_rows = body_rows.child(render_grid_row(
                        s,
                        r,
                        sel_a,
                        sel_b,
                        &ref_ranges,
                        &invalid_cells,
                        &gctx,
                        z,
                        row_hdr_w,
                        row_h,
                        i % 2 == 1,
                    ));
                }
            }
        }
    } else {
        // Row virtualization window (100 rows per page for large sheets)
        let page_start = if sheet.row_count > 100 {
            (s.row_page * 100).max(body_start_row)
        } else {
            body_start_row
        };
        let page_end = if sheet.row_count > 100 {
            ((s.row_page + 1) * 100).min(sheet.row_count)
        } else {
            sheet.row_count
        };
        let mut vis_idx = 0usize;
        for r in page_start..page_end {
            if s.filter_enabled && !sheet.row_passes_filters(r, &s.column_filters, &s.filter_text) {
                continue;
            }
            if r > 0 && s.find_filter_mode && !sheet.row_matches_find(r, &s.find_query.text, &vis_cols) {
                continue;
            }
            let zebra = r > 0 && vis_idx % 2 == 1;
            if r > 0 {
                vis_idx += 1;
            }
            body_rows = body_rows.child(render_grid_row(
                s,
                r,
                sel_a,
                sel_b,
                &ref_ranges,
                &invalid_cells,
                &gctx,
                z,
                row_hdr_w,
                row_h,
                zebra,
            ));
        }
    }

    if s.freeze_header {
        col()
            .key("grid-viewport")
            .grow(1.0)
            .w_full()
            .min_h(0.0)
            .min_w(0.0)
            .fill(c_canvas_bg())
            .child(sticky_top)
            .child(body_rows.scroll(ScrollSpec::default()).grow(1.0).w_full().min_h(0.0).min_w(0.0))
    } else {
        el()
            .key("grid-viewport")
            .grow(1.0)
            .w_full()
            .min_h(0.0)
            .min_w(0.0)
            .fill(c_canvas_bg())
            .scroll(ScrollSpec::default())
            .child(col().key("grid-all").child(sticky_top).child(body_rows))
    }
}

struct GridCtx<'a> {
    vis_cols: &'a [usize],
    cond_map: &'a HashMap<CellPos, CondStyle>,
    find_hit_set: &'a HashSet<CellPos>,
    active_find_hit: Option<CellPos>,
    col_breaks: &'a HashSet<usize>,
    row_breaks: &'a HashSet<usize>,
}

#[allow(clippy::too_many_arguments)]
fn render_grid_row(
    s: &AppState,
    r: usize,
    sel_a: CellPos,
    sel_b: CellPos,
    ref_ranges: &[(CellPos, CellPos)],
    invalid_cells: &std::collections::HashSet<CellPos>,
    gctx: &GridCtx<'_>,
    z: f32,
    row_hdr_w: f32,
    row_h: f32,
    zebra: bool,
) -> El {
    let sheet = s.workbook.active();
    let is_sel_row = r >= sel_a.row && r <= sel_b.row;
    let show_h = s.grid_lines.show_h();
    let show_v = s.grid_lines.show_v();
    let h_col = if show_h { c_grid_line() } else { Color::TRANSPARENT };
    let v_col = if show_v { c_grid_line() } else { Color::TRANSPARENT };

    let row_hdr = el()
        .key(format!("row-hdr-{r}"))
        .w(row_hdr_w)
        .h(row_h)
        .center()
        .fill(if is_sel_row { c_header_active_bg() } else { c_canvas_bg() })
        .border_sides(
            [0.0, 1.0, if s.freeze_header && r == 0 { 2.0 } else { 1.0 }, 0.0],
            if s.freeze_header && r == 0 {
                c_accent()
            } else if is_sel_row {
                c_accent()
            } else {
                c_grid_line()
            },
        )
        .on_press(move |s: &mut AppState| {
            let last_col = s.workbook.active().col_count.saturating_sub(1);
            s.active = CellPos::new(0, r);
            s.sel_end = CellPos::new(last_col, r);
            s.formula_edit = rune::TextEdit::new(s.workbook.active().get_raw(s.active).to_string());
        })
        .child(
            text((r + 1).to_string())
                .font(ui_style(11.2 * z, if is_sel_row { 600.0 } else { 400.0 }, false, true))
                .color(if is_sel_row { c_accent_text() } else { c_text_muted() })
        );

    let mut grid_row = row().key(format!("row-{r}")).h(row_h).child(row_hdr);
    let is_row_pb = gctx.row_breaks.contains(&r);

    for &c in gctx.vis_cols {
        let pos = CellPos::new(c, r);
        let w = sheet.col_width(c) * z;
        let style = sheet.get_style(pos);
        let cond = gctx.cond_map.get(&pos).copied().unwrap_or_default();
        let is_find_hit = gctx.find_hit_set.contains(&pos);
        let is_active_find = gctx.active_find_hit == Some(pos);
        let is_col_pb = gctx.col_breaks.contains(&c);
        let raw_upper = sheet.get_raw(pos).trim().to_ascii_uppercase();
        let is_bool_cell = r > 0 && (style.format == NumberFormat::Checkbox || raw_upper == "TRUE" || raw_upper == "FALSE");
        let is_date_cell = r > 0 && style.format == NumberFormat::Date;
        let display = sheet.display_text(pos);
        let eff_align = sheet.effective_align(pos);
        let is_active = pos == s.active;
        let in_sel = c >= sel_a.col && c <= sel_b.col && r >= sel_a.row && r <= sel_b.row;
        let in_ref = ref_ranges.iter().any(|(a, b)| c >= a.col && c <= b.col && r >= a.row && r <= b.row);
        let is_err = matches!(sheet.get_value(pos), crate::formula::Value::Error(_));
        let is_invalid = invalid_cells.contains(&pos);

        let bg = if is_active_find {
            Color::srgb(0xFDE047)
        } else if is_find_hit {
            if is_dark() { Color::srgba_u8(0xCA, 0x8A, 0x04, 0x55) } else { Color::srgb(0xFEF9C3) }
        } else if is_invalid {
            Color::srgb(0xFEF3C7)
        } else if in_ref && !is_active {
            Color::srgba_u8(0x3B, 0x82, 0xF6, 0x1E)
        } else if let Some(hex) = cond.bg_color {
            Color::srgb(hex)
        } else if let Some(hex) = style.fill_color {
            Color::srgb(hex)
        } else if in_sel && !is_active {
            c_selection_wash()
        } else if s.zebra_striping && zebra {
            c_zebra_bg()
        } else {
            c_canvas_bg()
        };

        let fg = if is_active_find || (is_find_hit && !is_dark()) {
            Color::srgb(0x1F2320)
        } else if is_err {
            c_error_text()
        } else if is_invalid {
            Color::srgb(0x92400E)
        } else if let Some(hex) = cond.text_color {
            Color::srgb(hex)
        } else if let Some(hex) = style.text_color {
            Color::srgb(hex)
        } else {
            c_text_primary()
        };

        let is_frozen_row_edge = s.freeze_header && r == 0;
        let is_frozen_col_edge = s.freeze_first_col && c == 0;
        let (pa_top, pa_right, pa_bottom, pa_left) = sheet
            .page_setup
            .print_area
            .map(|(a, b)| {
                let in_r = r >= a.row && r <= b.row;
                let in_c = c >= a.col && c <= b.col;
                (
                    in_c && r == a.row,
                    in_r && c == b.col,
                    in_c && r == b.row,
                    in_r && c == a.col,
                )
            })
            .unwrap_or((false, false, false, false));
        let top_w = if pa_top { 2.0 } else { 0.0 };
        let left_w = if pa_left { 2.0 } else { 0.0 };
        let bottom_color = if is_row_pb || pa_bottom {
            Color::srgb(0x2563EB)
        } else if is_frozen_row_edge {
            c_accent()
        } else {
            h_col
        };
        let bottom_w = if is_row_pb || pa_bottom || is_frozen_row_edge { 2.0 } else if show_h { 1.0 } else { 0.0 };
        let right_color = if is_col_pb || pa_right {
            Color::srgb(0x2563EB)
        } else if is_frozen_col_edge {
            c_accent()
        } else {
            v_col
        };
        let right_w = if is_col_pb || pa_right || is_frozen_col_edge { 2.0 } else if show_v { 1.0 } else { 0.0 };

        let mut cell_box = el()
            .key(format!("cell-{c}-{r}"))
            .w(w)
            .h(row_h)
            .px(8.0 * z)
            .fill(bg)
            .border_sides(
                [top_w, right_w, bottom_w, left_w],
                if pa_top || pa_left || pa_bottom || pa_right || is_row_pb || is_col_pb {
                    Color::srgb(0x2563EB)
                } else if is_frozen_row_edge {
                    bottom_color
                } else {
                    right_color
                },
            )
            .on_press(move |s: &mut AppState| s.select_cell(pos, false))
            .on_double_press(move |s: &mut AppState, tx: &mut rune::Tx| s.start_cell_edit(pos, tx));

        // Inline Data Bar (Conditional Formatting) drawn behind cell text
        if let Some((frac, bar_hex)) = cond.data_bar {
            let br = ((bar_hex >> 16) & 0xFF) as u8;
            let bg_c = ((bar_hex >> 8) & 0xFF) as u8;
            let bb = (bar_hex & 0xFF) as u8;
            let bar_w = ((w - 6.0) * frac).max(4.0);
            cell_box = cell_box.child(
                el()
                    .w(bar_w)
                    .h(row_h - 6.0)
                    .radius(3.0)
                    .fill(Color::srgba_u8(br, bg_c, bb, 0x3A))
                    .border_sides([0.0, 0.0, 0.0, 2.0], Color::srgb(bar_hex))
                    .absolute(3.0, 3.0),
            );
        }

        cell_box = match style.valign {
            VAlign::Top => cell_box.items_start().pt(2.0 * z),
            VAlign::Middle => cell_box.items_center(),
            VAlign::Bottom => cell_box.items_end().pb(2.0 * z),
        };

        cell_box = if is_bool_cell {
            cell_box.justify_center()
        } else {
            match eff_align {
                HAlign::Right => cell_box.justify_end(),
                HAlign::Center => cell_box.justify_center(),
                _ => cell_box.justify_start(),
            }
        };

        if is_active {
            cell_box = cell_box.border(1.8, c_accent());
            cell_box = cell_box.child(
                el()
                    .key("fill-handle")
                    .size(6.0, 6.0)
                    .radius(1.0)
                    .fill(c_accent())
                    .absolute(w - 3.5, row_h - 3.5)
            );
        } else if in_ref {
            cell_box = cell_box.border(1.2, c_ref_highlight());
        } else if is_invalid {
            cell_box = cell_box.border(1.2, Color::srgb(0xD97706));
        }

        if is_bool_cell {
            let checked = raw_upper == "TRUE";
            cell_box = cell_box.child(
                el()
                    .key(format!("chk-{c}-{r}"))
                    .size(16.0 * z, 16.0 * z)
                    .center()
                    .radius(4.0)
                    .fill(if checked { c_accent() } else { c_canvas_bg() })
                    .border(1.2, if checked { c_accent() } else { c_ribbon_divider() })
                    .hover(if checked { c_accent_dark() } else { c_accent_pill() })
                    .on_press(move |s: &mut AppState| s.toggle_bool_at(pos))
                    .child(if checked {
                        icon(&icons::CHECK, 11.0 * z).color(c_canvas_bg())
                    } else {
                        el().size(1.0, 1.0)
                    }),
            );
        } else if !display.is_empty() {
            if let Some(icon_hex) = cond.icon_color {
                cell_box = cell_box.child(
                    row()
                        .gap(5.0)
                        .items_center()
                        .child(el().size(7.0 * z, 7.0 * z).radius(4.0).fill(Color::srgb(icon_hex)))
                        .child(
                            text(display)
                                .font(ui_style(12.2 * z, if style.bold { 600.0 } else { 400.0 }, style.italic, true))
                                .color(fg)
                                .truncate()
                        )
                );
            } else {
                cell_box = cell_box.child(
                    text(display)
                        .font(ui_style(12.2 * z, if style.bold { 600.0 } else { 400.0 }, style.italic, true))
                        .color(fg)
                        .truncate()
                );
            }
        }

        // Drop-down calendar picker button on Date-formatted active cell
        if is_active && is_date_cell {
            let sz = (16.0 * z).max(14.0);
            cell_box = cell_box.child(
                el()
                    .key(format!("cell-date-{c}-{r}"))
                    .size(sz, sz)
                    .center()
                    .radius(3.0)
                    .fill(c_canvas_bg())
                    .border(1.0, c_ribbon_divider())
                    .hover(c_accent_pill())
                    .label("Pick date")
                    .absolute(w - sz - 5.0, (row_h - sz) * 0.5)
                    .on_press(move |s: &mut AppState| s.open_date_picker(pos))
                    .child(icon(&icons::CALENDAR, sz * 0.68).color(c_accent())),
            );
        } else if is_active && r > 0 && !is_bool_cell && sheet.is_categorical_col(c) {
            let sz = (15.0 * z).max(13.0);
            cell_box = cell_box.child(
                el()
                    .key(format!("cell-dd-{c}-{r}"))
                    .size(sz, sz)
                    .center()
                    .radius(3.0)
                    .fill(c_canvas_bg())
                    .border(1.0, c_ribbon_divider())
                    .hover(c_accent_pill())
                    .label("Pick column value")
                    .absolute(w - sz - 5.0, (row_h - sz) * 0.5)
                    .on_press(move |s: &mut AppState| s.open_cell_choice_menu(pos))
                    .child(icon(&icons::CHEVRON_DOWN, sz * 0.65).color(c_accent())),
            );
        }

        // Excel-style AutoFilter dropdown button on every populated header cell in row 0
        if s.filter_enabled && r == 0 && sheet.is_header_col(c) {
            let col_filtered = s.col_has_active_filter(c);
            let col_sorted = s.sort_state.filter(|(sc, _)| *sc == c).map(|(_, asc)| asc);
            let btn_bg = if col_filtered { c_accent() } else { Color::srgb(0xFFFFFF) };
            let btn_fg = if col_filtered { Color::srgb(0xFFFFFF) } else { c_text_secondary() };
            let ic = if col_filtered {
                &icons::FILTER
            } else if let Some(asc) = col_sorted {
                if asc { &icons::ARROW_UP } else { &icons::ARROW_DOWN }
            } else {
                &icons::CHEVRON_DOWN
            };
            let sz = (16.0 * z).max(14.0);
            cell_box = cell_box.child(
                el()
                    .key(format!("hdr-filter-{c}"))
                    .size(sz, sz)
                    .center()
                    .radius(3.0)
                    .fill(btn_bg)
                    .border(1.0, if col_filtered { c_accent() } else { c_ribbon_divider() })
                    .hover(if col_filtered { c_accent_dark() } else { c_accent_pill() })
                    .label("Sort and filter column")
                    .absolute(w - sz - 3.0, (row_h - sz) * 0.5)
                    .on_press(move |s: &mut AppState| s.open_column_filter_menu(c))
                    .child(icon(ic, sz * 0.62).color(btn_fg)),
            );
        }

        grid_row = grid_row.child(cell_box);
    }

    grid_row
}

fn popover_overlay(s: &AppState) -> El {
    let menu = match s.popover {
        PopoverKind::FormatMenu => {
            let cur = s.workbook.active().get_style(s.active).format;
            let mut m = menu_card("format-menu", 224.0)
                .child(
                    el().px(10.0).py(4.0).child(
                        text("Data Type / Format")
                            .font(ui_style(10.6, 600.0, false, false))
                            .color(c_text_muted()),
                    ),
                );
            for &fmt in NumberFormat::ALL {
                let active = fmt == cur;
                m = m.child(
                    row()
                        .key(format!("fmt-{}", fmt.label()))
                        .w_full()
                        .h(26.0)
                        .px(10.0)
                        .items_center()
                        .justify_between()
                        .radius(6.0)
                        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(if active { c_accent_pill() } else { c_hover() })
                        .on_press(move |s: &mut AppState| s.set_format(fmt))
                        .child(
                            text(fmt.label())
                                .font(ui_style(11.8, if active { 600.0 } else { 450.0 }, false, false))
                                .color(if active { c_accent_text() } else { c_text_primary() }),
                        )
                        .child(
                            text(fmt.sample())
                                .font(ui_style(10.6, 450.0, false, true))
                                .color(if active { c_accent_text() } else { c_text_muted() }),
                        ),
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
        PopoverKind::CondFormatMenu => cond_format_popover(s),
        PopoverKind::ColumnChooser => column_chooser_popover(s),
        PopoverKind::SummaryMenu => summary_menu_popover(s),
        PopoverKind::PageSetupMenu => page_setup_popover(s),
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
                .child(menu_item("m-excel", "Import Excel (.xlsx / .xls)…", false).on_press(|s: &mut AppState| s.import_excel_dialog()))
                .child(menu_item("m-numbers", "Import Apple Numbers…", false).on_press(|s: &mut AppState| s.import_numbers_dialog()))
                .child(menu_item("m-qfx", "Import QFX / OFX…", false).on_press(|s: &mut AppState| s.import_qfx_dialog()))
                .child(menu_item("m-csv", "Export CSV", false).on_press(|s: &mut AppState| s.export_active_csv()))
                .child(menu_item("m-report", "Report Writer…", false).on_press(|s: &mut AppState| s.open_report_writer()))
                .child(menu_item("m-customize", "Customize Ribbon…", false).on_press(|s: &mut AppState| s.open_customize_modal(CustomizePane::Ribbon)))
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
        PopoverKind::RibbonModeMenu | PopoverKind::RibbonModeStatusMenu => {
            menu_card("ribbon-mode-menu", 204.0)
                .child(
                    el()
                        .px(10.0)
                        .py(4.0)
                        .child(
                            text("Ribbon Display")
                                .font(ui_style(10.6, 600.0, false, false))
                                .color(c_text_muted())
                        )
                )
                .child(
                    ribbon_mode_menu_item("rm-full", &icons::LAYOUT_FULL, "Full Ribbon", s.ribbon_mode == RibbonMode::Full)
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Full))
                )
                .child(
                    ribbon_mode_menu_item("rm-icons", &icons::LAYOUT_ICONS, "Icons Only", s.ribbon_mode == RibbonMode::Icons)
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Icons))
                )
                .child(
                    ribbon_mode_menu_item("rm-hidden", &icons::EYE_OFF, "Hidden", s.ribbon_mode == RibbonMode::Hidden)
                        .on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Hidden))
                )
                .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                .child(
                    ribbon_mode_menu_item("rm-customize-rb", &icons::RIBBON_MODE, "Customize Ribbon…", false)
                        .on_press(|s: &mut AppState| s.open_customize_modal(CustomizePane::Ribbon))
                )
                .child(
                    ribbon_mode_menu_item("rm-customize-qat", &icons::SAVE, "Customize Toolbar…", false)
                        .on_press(|s: &mut AppState| s.open_customize_modal(CustomizePane::QuickAccess))
                )
        }
        PopoverKind::ValidationMenu => {
            let mut m = menu_card("validation-menu", 204.0).child(
                el().px(10.0).py(4.0).child(
                    text(format!(
                        "Validate Column {}",
                        col_to_letters(s.active.col)
                    ))
                    .font(ui_style(10.6, 600.0, false, false))
                    .color(c_text_muted()),
                ),
            );
            for &rule in ValidationRule::ALL {
                let active = s.validation_rule == rule && s.validation_col == s.active.col;
                m = m.child(
                    menu_item(format!("val-{}", rule.label()), rule.label(), active)
                        .on_press(move |s: &mut AppState| s.set_validation_rule(rule)),
                );
            }
            m
        }
        PopoverKind::ColumnFilterMenu => {
            let filter_col = s.filter_menu_col.unwrap_or(s.active.col);
            let sheet = s.workbook.active();
            let hdr_text = sheet.display_text(CellPos::new(filter_col, 0));
            let col_title = if hdr_text.is_empty() {
                format!("Column {}", col_to_letters(filter_col))
            } else {
                hdr_text
            };
            let sorted_asc = s.sort_state == Some((filter_col, true));
            let sorted_desc = s.sort_state == Some((filter_col, false));
            let has_filter = s.col_has_active_filter(filter_col);
            let unique_vals = sheet.unique_values_in_col(filter_col);
            let excluded = s.column_filters.get(&filter_col);
            let q = s.filter_search.text.trim().to_lowercase();
            let all_selected = excluded.map(|e| e.is_empty()).unwrap_or(true);

            let mut val_list = col().key("cf-values").w_full().py(2.0);
            val_list = val_list.child(
                row()
                    .key("cf-select-all")
                    .w_full()
                    .h(24.0)
                    .px(8.0)
                    .gap(7.0)
                    .items_center()
                    .radius(4.0)
                    .hover(c_ribbon_hover())
                    .on_press(move |s: &mut AppState| s.toggle_filter_select_all(filter_col))
                    .child(customize_checkbox(all_selected))
                    .child(
                        text("(Select All)")
                            .font(ui_style(11.4, 600.0, false, false))
                            .color(c_text_primary())
                    )
            );
            for (i, val) in unique_vals.iter().enumerate() {
                if !q.is_empty() && !val.to_lowercase().contains(&q) {
                    continue;
                }
                let key = val.to_lowercase();
                let checked = !excluded.is_some_and(|e| e.contains(&key));
                let val_label = val.clone();
                val_list = val_list.child(
                    row()
                        .key(format!("cf-val-{i}"))
                        .w_full()
                        .h(23.0)
                        .px(8.0)
                        .gap(7.0)
                        .items_center()
                        .radius(4.0)
                        .hover(c_ribbon_hover())
                        .on_press(move |s: &mut AppState| s.toggle_filter_value(filter_col, key.clone()))
                        .child(customize_checkbox(checked))
                        .child(
                            text(val_label)
                                .font(ui_style(11.4, 450.0, false, true))
                                .color(c_text_primary())
                                .truncate()
                        )
                );
            }

            let mut card = menu_card("column-filter-menu", 224.0)
                .on_press(|_s: &mut AppState| {})
                .child(
                    row()
                        .w_full()
                        .px(8.0)
                        .py(4.0)
                        .items_center()
                        .justify_between()
                        .child(
                            text(col_title.clone())
                                .font(ui_style(11.2, 650.0, false, false))
                                .color(c_text_primary())
                                .truncate()
                        )
                        .child(
                            el()
                                .size(18.0, 18.0)
                                .center()
                                .radius(4.0)
                                .hover(c_hover())
                                .on_press(|s: &mut AppState| {
                                    s.popover = PopoverKind::None;
                                    s.filter_menu_col = None;
                                })
                                .child(icon(&icons::CLOSE, 11.0).color(c_text_muted()))
                        )
                )
                .child(el().w_full().h(1.0).my(2.0).fill(c_border()))
                .child(
                    row()
                        .key("cf-sort-asc")
                        .w_full()
                        .h(26.0)
                        .px(8.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .fill(if sorted_asc { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(if sorted_asc { c_accent_pill() } else { c_hover() })
                        .on_press(move |s: &mut AppState| {
                            s.sort_col(filter_col, true);
                            s.popover = PopoverKind::None;
                            s.filter_menu_col = None;
                        })
                        .child(icon(&icons::SORT_ASC, 13.5).color(c_accent()))
                        .child(
                            text("Sort A to Z")
                                .font(ui_style(11.6, if sorted_asc { 600.0 } else { 450.0 }, false, false))
                                .color(c_text_primary())
                        )
                )
                .child(
                    row()
                        .key("cf-sort-desc")
                        .w_full()
                        .h(26.0)
                        .px(8.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .fill(if sorted_desc { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(if sorted_desc { c_accent_pill() } else { c_hover() })
                        .on_press(move |s: &mut AppState| {
                            s.sort_col(filter_col, false);
                            s.popover = PopoverKind::None;
                            s.filter_menu_col = None;
                        })
                        .child(icon(&icons::SORT_DESC, 13.5).color(c_accent()))
                        .child(
                            text("Sort Z to A")
                                .font(ui_style(11.6, if sorted_desc { 600.0 } else { 450.0 }, false, false))
                                .color(c_text_primary())
                        )
                )
                .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                .child(
                    row()
                        .key("cf-sort-reset")
                        .w_full()
                        .h(24.0)
                        .px(8.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .hover(if s.sort_original_rows.is_some() { c_hover() } else { Color::TRANSPARENT })
                        .on_press(|s: &mut AppState| {
                            if s.sort_original_rows.is_some() {
                                s.clear_sort();
                                s.popover = PopoverKind::None;
                                s.filter_menu_col = None;
                            }
                        })
                        .child(icon(&icons::REFRESH, 12.0).color(if s.sort_original_rows.is_some() { c_text_secondary() } else { c_text_muted() }))
                        .child(
                            text("Restore Original Order")
                                .font(ui_style(11.0, 450.0, false, false))
                                .color(if s.sort_original_rows.is_some() { c_text_primary() } else { c_text_muted() })
                        )
                )
                .child(
                    row()
                        .key("cf-clear-col")
                        .w_full()
                        .h(25.0)
                        .px(8.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .hover(if has_filter { c_hover() } else { Color::TRANSPARENT })
                        .on_press(move |s: &mut AppState| {
                            if has_filter {
                                s.clear_column_filter(filter_col);
                            }
                        })
                        .child(icon(&icons::FILTER_OFF, 13.0).color(if has_filter { c_text_secondary() } else { c_text_muted() }))
                        .child(
                            text(format!("Clear Filter from \"{col_title}\""))
                                .font(ui_style(11.2, 450.0, false, false))
                                .color(if has_filter { c_text_primary() } else { c_text_muted() })
                                .truncate()
                        )
                )
                .child(
                    row()
                        .key("cf-hide-col")
                        .w_full()
                        .h(24.0)
                        .px(8.0)
                        .gap(8.0)
                        .items_center()
                        .radius(5.0)
                        .hover(c_hover())
                        .on_press(move |s: &mut AppState| {
                            s.toggle_col_hidden(filter_col);
                            s.popover = PopoverKind::None;
                            s.filter_menu_col = None;
                        })
                        .child(icon(&icons::EYE_OFF, 12.5).color(c_text_secondary()))
                        .child(
                            text(format!("Hide Column \"{col_title}\""))
                                .font(ui_style(11.0, 450.0, false, false))
                                .color(c_text_primary())
                                .truncate()
                        )
                )
                .child(
                    row()
                        .w_full()
                        .px(4.0)
                        .py(3.0)
                        .child(
                            row()
                                .w_full()
                                .h(24.0)
                                .px(7.0)
                                .gap(5.0)
                                .items_center()
                                .radius(5.0)
                                .fill(Color::srgb(0xF5F6F4))
                                .border(1.0, c_ribbon_divider())
                                .child(icon(&icons::SEARCH, 11.5).color(c_text_muted()))
                                .child(
                                    text_input(&s.filter_search, ui_style(11.2, 400.0, false, false))
                                        .key("cf-search-input")
                                        .single_line()
                                        .grow(1.0)
                                        .color(c_text_primary())
                                        .placeholder("Search or contains…", c_text_muted())
                                        .label("Search column values")
                                        .on_edit(|s: &mut AppState| &mut s.filter_search)
                                        .on_submit(move |s: &mut AppState, _tx: &mut rune::Tx| {
                                            s.apply_filter_search_text(filter_col);
                                            s.popover = PopoverKind::None;
                                            s.filter_menu_col = None;
                                        })
                                )
                        )
                )
                .child(
                    el()
                        .w_full()
                        .h(148.0)
                        .mt(2.0)
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .child(val_list.scroll(ScrollSpec::default()).w_full().h_full())
                );

            card = card.child(
                row()
                    .w_full()
                    .pt(6.0)
                    .px(4.0)
                    .justify_end()
                    .child(
                        el()
                            .key("cf-btn-done")
                            .h(23.0)
                            .px(12.0)
                            .center()
                            .radius(5.0)
                            .fill(c_accent())
                            .hover(c_accent_dark())
                            .on_press(|s: &mut AppState| {
                                s.popover = PopoverKind::None;
                                s.filter_menu_col = None;
                            })
                            .child(
                                text("Done")
                                    .font(ui_style(11.2, 600.0, false, false))
                                    .color(c_canvas_bg())
                            )
                    )
            );
            card
        }
        PopoverKind::GroupMenu => {
            let sheet = s.workbook.active();
            let mut m = menu_card("group-menu", 214.0)
                .on_press(|_s: &mut AppState| {})
                .child(
                    el().px(10.0).py(4.0).child(
                        text("Group Rows By")
                            .font(ui_style(10.6, 600.0, false, false))
                            .color(c_text_muted()),
                    ),
                )
                .child(
                    menu_item("grp-none", "Ungroup (Flat View)", s.group_by_col.is_none())
                        .on_press(|s: &mut AppState| s.set_group_by(None, None)),
                )
                .child(el().w_full().h(1.0).my(3.0).fill(c_border()));

            for c in 0..sheet.col_count {
                if !sheet.is_header_col(c) {
                    continue;
                }
                let hdr = sheet.display_text(CellPos::new(c, 0));
                let active = s.group_by_col == Some(c);
                m = m.child(
                    menu_item_owned(format!("grp-p-{c}"), hdr, active)
                        .on_press(move |s: &mut AppState| s.set_group_by(Some(c), s.group_by_col_2)),
                );
            }

            if let Some(pcol) = s.group_by_col {
                m = m
                    .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                    .child(
                        el().px(10.0).py(3.0).child(
                            text("Then By (Subgroup)")
                                .font(ui_style(10.2, 600.0, false, false))
                                .color(c_text_muted()),
                        ),
                    );
                for c in 0..sheet.col_count {
                    if !sheet.is_header_col(c) || c == pcol {
                        continue;
                    }
                    let hdr = sheet.display_text(CellPos::new(c, 0));
                    let active = s.group_by_col_2 == Some(c);
                    m = m.child(
                        menu_item_owned(format!("grp-s-{c}"), hdr, active)
                            .on_press(move |s: &mut AppState| {
                                let next2 = if s.group_by_col_2 == Some(c) { None } else { Some(c) };
                                s.set_group_by(Some(pcol), next2);
                            }),
                    );
                }
                m = m
                    .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
                    .child(
                        menu_item("grp-expand-all", "Expand All Groups", false)
                            .on_press(|s: &mut AppState| {
                                s.expand_all_groups();
                                s.popover = PopoverKind::None;
                            }),
                    )
                    .child(
                        menu_item("grp-collapse-all", "Collapse All Groups", false)
                            .on_press(move |s: &mut AppState| {
                                let sheet = s.workbook.active();
                                let last = sheet.last_data_row();
                                let mut keys = Vec::new();
                                for r in 1..=last {
                                    let lbl = sheet.display_text(CellPos::new(pcol, r)).trim().to_string();
                                    let d = if lbl.is_empty() { "(Blanks)".into() } else { lbl };
                                    keys.push(format!("g1:{pcol}:{d}"));
                                }
                                s.collapse_all_groups(keys);
                                s.popover = PopoverKind::None;
                            }),
                    );
            }
            m
        }
        PopoverKind::CellChoiceMenu => {
            let pos = s.choice_menu_pos.unwrap_or(s.active);
            let sheet = s.workbook.active();
            let cur = sheet.display_text(pos);
            let vals = sheet.unique_values_in_col(pos.col);
            let mut m = menu_card("cell-choice-menu", 190.0).on_press(|_s: &mut AppState| {});
            for (i, v) in vals.into_iter().filter(|v| v != "(Blanks)").enumerate() {
                let active = v.eq_ignore_ascii_case(&cur);
                let val_cb = v.clone();
                m = m.child(
                    menu_item_owned(format!("choice-{i}"), v, active)
                        .on_press(move |s: &mut AppState| s.apply_cell_choice(val_cb.clone())),
                );
            }
            m
        }
        PopoverKind::DatePickerMenu => {
            let y = s.date_picker_year;
            let m = s.date_picker_month;
            let month_names = [
                "January", "February", "March", "April", "May", "June",
                "July", "August", "September", "October", "November", "December",
            ];
            let month_label = format!(
                "{} {y}",
                month_names[(m.clamp(1, 12) - 1) as usize]
            );
            let today_serial = crate::formula::now_serial().floor();
            let (ty, tm, td) = crate::formula::date_civil(today_serial).unwrap_or((2026, 12, 24));
            let selected_ymd = s.date_picker_pos.and_then(|pos| {
                let sh = s.workbook.active();
                let ser = match sh.get_value(pos) {
                    crate::formula::Value::Number(n) if n > 1.0 => Some(n),
                    _ => crate::formula::parse_date_text(sh.get_raw(pos)),
                }?;
                crate::formula::date_civil(ser)
            });

            let first_serial = crate::formula::date_serial(y, m, 1);
            let first_wd = crate::formula::date_weekday_sun0(first_serial) as usize;
            let days_in_cur = crate::formula::date_days_in_month(y, m);
            let (prev_y, prev_m) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
            let (next_y, next_m) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
            let days_in_prev = crate::formula::date_days_in_month(prev_y, prev_m);

            let mut weeks = col().key("dp-weeks").w_full().gap(2.0);
            let mut wd_row = row().w_full().justify_between();
            for wd in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
                wd_row = wd_row.child(
                    el().w(30.0).h(20.0).center().child(
                        text(wd)
                            .font(ui_style(10.0, 600.0, false, false))
                            .color(c_text_muted()),
                    ),
                );
            }
            weeks = weeks.child(wd_row);

            for w_idx in 0..6 {
                let mut r_el = row().key(format!("dp-w-{w_idx}")).w_full().justify_between();
                for d_idx in 0..7 {
                    let slot = (w_idx * 7 + d_idx) as i64;
                    let (cy, cm, cd, in_month) = if slot < first_wd as i64 {
                        (prev_y, prev_m, days_in_prev - (first_wd as i64 - 1 - slot), false)
                    } else if slot - first_wd as i64 >= days_in_cur {
                        (next_y, next_m, slot - first_wd as i64 - days_in_cur + 1, false)
                    } else {
                        (y, m, slot - first_wd as i64 + 1, true)
                    };
                    let is_selected = selected_ymd == Some((cy, cm, cd));
                    let is_today = (cy, cm, cd) == (ty, tm, td);
                    r_el = r_el.child(
                        el()
                            .key(format!("dp-d-{cy}-{cm}-{cd}"))
                            .size(30.0, 26.0)
                            .center()
                            .radius(6.0)
                            .fill(if is_selected { c_accent() } else { Color::TRANSPARENT })
                            .border(
                                if is_today && !is_selected { 1.2 } else { 0.0 },
                                if is_today && !is_selected { c_accent() } else { Color::TRANSPARENT },
                            )
                            .hover(if is_selected { c_accent_dark() } else { c_accent_pill() })
                            .on_press(move |s: &mut AppState| s.pick_date(cy, cm, cd))
                            .child(
                                text(cd.to_string())
                                    .font(ui_style(
                                        11.4,
                                        if is_selected || is_today { 650.0 } else { 450.0 },
                                        false,
                                        true,
                                    ))
                                    .color(if is_selected {
                                        c_canvas_bg()
                                    } else if in_month {
                                        c_text_primary()
                                    } else {
                                        c_text_muted()
                                    }),
                            ),
                    );
                }
                weeks = weeks.child(r_el);
            }

            menu_card("date-picker-menu", 232.0)
                .on_press(|_s: &mut AppState| {})
                .child(
                    row()
                        .w_full()
                        .px(4.0)
                        .pb(6.0)
                        .items_center()
                        .justify_between()
                        .child(
                            el()
                                .key("dp-prev")
                                .size(24.0, 24.0)
                                .center()
                                .radius(5.0)
                                .hover(c_hover())
                                .on_press(|s: &mut AppState| s.shift_date_picker_month(-1))
                                .child(icon(&icons::CHEVRON_LEFT, 13.0).color(c_text_secondary())),
                        )
                        .child(
                            text(month_label)
                                .font(ui_style(12.2, 650.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            el()
                                .key("dp-next")
                                .size(24.0, 24.0)
                                .center()
                                .radius(5.0)
                                .hover(c_hover())
                                .on_press(|s: &mut AppState| s.shift_date_picker_month(1))
                                .child(icon(&icons::CHEVRON_RIGHT, 13.0).color(c_text_secondary())),
                        ),
                )
                .child(weeks)
                .child(el().w_full().h(1.0).my(6.0).fill(c_border()))
                .child(
                    row()
                        .w_full()
                        .px(4.0)
                        .items_center()
                        .justify_between()
                        .child(
                            el()
                                .key("dp-today")
                                .h(22.0)
                                .px(9.0)
                                .center()
                                .radius(5.0)
                                .fill(c_accent_pill())
                                .hover(c_accent_pill())
                                .on_press(|s: &mut AppState| s.pick_today())
                                .child(
                                    text("Today")
                                        .font(ui_style(11.0, 600.0, false, false))
                                        .color(c_accent_text()),
                                ),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .child(
                                    el()
                                        .key("dp-clear")
                                        .h(22.0)
                                        .px(8.0)
                                        .center()
                                        .radius(5.0)
                                        .hover(c_hover())
                                        .on_press(|s: &mut AppState| s.clear_picked_date())
                                        .child(
                                            text("Clear")
                                                .font(ui_style(11.0, 500.0, false, false))
                                                .color(c_text_secondary()),
                                        ),
                                )
                                .child(
                                    el()
                                        .key("dp-done")
                                        .h(22.0)
                                        .px(10.0)
                                        .center()
                                        .radius(5.0)
                                        .fill(c_accent())
                                        .hover(c_accent_dark())
                                        .on_press(|s: &mut AppState| s.popover = PopoverKind::None)
                                        .child(
                                            text("Done")
                                                .font(ui_style(11.0, 600.0, false, false))
                                                .color(c_canvas_bg()),
                                        ),
                                ),
                        ),
                )
        }
        PopoverKind::StylesGalleryMenu => {
            let presets: &[(&str, &str, u32, u32, bool, bool)] = &[
                ("header", "Header", 0xDCECE0, 0x1B1F1C, true, false),
                ("subheader", "Subheader", 0xEAF1EB, 0x2E5A3E, true, false),
                ("total", "Total", 0xF1F3F1, 0x236B42, true, false),
                ("good", "Good", 0xD9F0DC, 0x1B5E34, false, false),
                ("warning", "Warning", 0xFEF3C7, 0x92400E, false, false),
                ("bad", "Bad", 0xFBE4E4, 0x991B1B, false, false),
                ("input", "Input", 0xFFFBEB, 0x1D4ED8, false, false),
                ("accent", "Highlight", 0xFDF1C2, 0x9A6700, true, false),
                ("note", "Note", 0xDCE7FA, 0x2557A7, false, true),
            ];
            let mut m = menu_card("styles-gallery-menu", 224.0)
                .on_press(|_s: &mut AppState| {})
                .child(
                    el().px(8.0).py(4.0).child(
                        text("Cell Styles Gallery")
                            .font(ui_style(10.8, 650.0, false, false))
                            .color(c_text_muted()),
                    ),
                );
            for chunk in presets.chunks(2) {
                let mut r_el = row().w_full().gap(5.0).px(4.0).py(2.0);
                for &(id, lbl, fhex, thex, bld, itl) in chunk {
                    r_el = r_el.child(
                        row()
                            .key(format!("sg-{id}"))
                            .grow(1.0)
                            .h(28.0)
                            .px(6.0)
                            .gap(6.0)
                            .items_center()
                            .radius(5.0)
                            .fill(c_canvas_bg())
                            .border(1.0, c_ribbon_divider())
                            .hover(c_ribbon_hover())
                            .on_press(move |s: &mut AppState| {
                                s.apply_preset_style(id);
                                s.popover = PopoverKind::None;
                            })
                            .child(
                                el()
                                    .size(18.0, 18.0)
                                    .center()
                                    .radius(3.5)
                                    .fill(Color::srgb(fhex))
                                    .child(
                                        text("Aa")
                                            .font(ui_style(9.5, if bld { 700.0 } else { 500.0 }, itl, false))
                                            .color(Color::srgb(thex)),
                                    ),
                            )
                            .child(
                                text(lbl)
                                    .font(ui_style(11.0, 500.0, false, false))
                                    .color(c_text_primary()),
                            ),
                    );
                }
                m = m.child(r_el);
            }
            m.child(el().w_full().h(1.0).my(4.0).fill(c_border()))
                .child(
                    menu_item("sg-clear", "Clear Cell Style", false).on_press(|s: &mut AppState| {
                        s.clear_formatting_selected();
                        s.popover = PopoverKind::None;
                    }),
                )
        }
        PopoverKind::ThemeMenu => {
            let mut m = menu_card("theme-menu", 172.0)
                .on_press(|_s: &mut AppState| {})
                .child(
                    el().px(10.0).py(4.0).child(
                        text("Theme Skin")
                            .font(ui_style(10.6, 650.0, false, false))
                            .color(c_text_muted()),
                    ),
                );
            for skin in ThemeSkin::available() {
                let active = s.theme_skin == skin;
                m = m.child(
                    row()
                        .key(format!("skin-{}", skin.label()))
                        .w_full()
                        .h(28.0)
                        .px(10.0)
                        .items_center()
                        .justify_between()
                        .radius(6.0)
                        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
                        .hover(if active { c_accent_pill() } else { c_hover() })
                        .on_press(move |s: &mut AppState| s.set_theme_skin(skin))
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(
                                    el()
                                        .size(13.0, 13.0)
                                        .radius(7.0)
                                        .fill(Color::srgb(skin.swatch()))
                                        .border(1.0, c_popover_border()),
                                )
                                .child(
                                    text(skin.label())
                                        .font(ui_style(12.0, if active { 600.0 } else { 450.0 }, false, false))
                                        .color(if active { c_accent_text() } else { c_text_primary() }),
                                ),
                        )
                        .child(if active {
                            icon(&icons::CHECK, 12.0).color(c_accent_text())
                        } else {
                            el().size(12.0, 1.0)
                        }),
                );
            }
            m
        }
        PopoverKind::ScreenTipsMenu => {
            let items: &[(&str, &str)] = &[
                ("Command Search", "Ctrl+K"),
                ("Find in Sheet", "Ctrl+F"),
                ("Print Preview", "Ctrl+P"),
                ("Radial Quick Menu", "Ctrl+M"),
                ("Toggle KeyTips", "Ctrl+/"),
                ("Cycle Ribbon Mode", "Ctrl+Shift+R"),
                ("Copy with Headers", "Ctrl+Shift+C"),
                ("Auto-Fit Column", "Dbl-click header"),
                ("Formula Point Mode", "= then Arrows"),
                ("Toggle Checkbox", "Space"),
                ("Save Workbook", "Ctrl+S"),
            ];
            let mut m = menu_card("screentips-menu", 248.0)
                .on_press(|_s: &mut AppState| {})
                .child(
                    el().px(10.0).py(4.0).child(
                        text("Shortcuts & ScreenTips")
                            .font(ui_style(10.8, 650.0, false, false))
                            .color(c_text_muted()),
                    ),
                )
                .child(el().w_full().h(1.0).my(2.0).fill(c_border()));
            for (name, key_lbl) in items {
                m = m.child(
                    row()
                        .w_full()
                        .h(24.0)
                        .px(10.0)
                        .items_center()
                        .justify_between()
                        .child(
                            text(*name)
                                .font(ui_style(11.3, 450.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            el()
                                .px(6.0)
                                .h(18.0)
                                .center()
                                .radius(4.0)
                                .fill(c_search_bg())
                                .child(
                                    text(*key_lbl)
                                        .font(ui_style(9.6, 600.0, false, true))
                                        .color(c_text_secondary()),
                                ),
                        ),
                );
            }
            m
        }
        PopoverKind::NewMenu | PopoverKind::NewSidebarMenu => {
            menu_card("new-item-menu", 196.0)
                .child(
                    el()
                        .px(10.0)
                        .py(4.0)
                        .child(
                            text("New")
                                .font(ui_style(10.6, 600.0, false, false))
                                .color(c_text_muted())
                        )
                )
                .child(
                    ribbon_mode_menu_item("new-opt-sheet", &icons::COMPOSE, "Spreadsheet", false)
                        .on_press(|s: &mut AppState| s.new_sheet())
                )
                .child(
                    ribbon_mode_menu_item("new-opt-note", &icons::DOC_TEXT, "Note", false)
                        .on_press(|s: &mut AppState| s.new_note())
                )
                .child(
                    ribbon_mode_menu_item("new-opt-report", &icons::PRINT, "Report", false)
                        .on_press(|s: &mut AppState| s.new_report())
                )
        }
        PopoverKind::None => el(),
    };

    if s.popover == PopoverKind::NewSidebarMenu {
        let left_x = if s.sidebar_visible() {
            (SIDEBAR_WIDTH - 204.0).max(8.0)
        } else {
            96.0
        };
        return el()
            .key("popover-backdrop")
            .w_full()
            .h_full()
            .absolute(0.0, 0.0)
            .on_press(|s: &mut AppState| s.popover = PopoverKind::None)
            .child(
                row()
                    .w_full()
                    .items_start()
                    .justify_start()
                    .pt(QAT_H + 2.0)
                    .pl(left_x)
                    .child(menu)
            );
    }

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

    if s.popover == PopoverKind::RibbonModeStatusMenu {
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
                    .items_end()
                    .pb(STATUS_BAR_H + 6.0)
                    .pr(140.0)
                    .child(menu)
            );
    }

    if matches!(s.popover, PopoverKind::RibbonModeMenu | PopoverKind::ThemeMenu | PopoverKind::ScreenTipsMenu) {
        let (pt_y, pr_x) = match s.popover {
            PopoverKind::ThemeMenu => (QAT_H + 2.0, 74.0),
            PopoverKind::ScreenTipsMenu => (QAT_H + TAB_BAR_H + 2.0, 48.0),
            _ => (QAT_H + 2.0, 10.0),
        };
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
                    .justify_start()
                    .items_end()
                    .pt(pt_y)
                    .pr(pr_x)
                    .child(menu)
            );
    }

    if s.popover == PopoverKind::SummaryMenu {
        let sb_off = if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 };
        let sheet = s.workbook.active();
        let cx: f32 = sheet
            .visible_cols()
            .iter()
            .take_while(|&&c| c != s.summary_menu_col)
            .map(|&c| sheet.col_width(c) * s.zoom)
            .sum();
        let left_x = (sb_off + ROW_HDR_W * s.zoom + cx).min(820.0);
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
                    .pb(STATUS_BAR_H + 34.0)
                    .pl(left_x)
                    .child(menu),
            );
    }

    if s.popover == PopoverKind::ColumnFilterMenu {
        let sb_off = if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 };
        let col = s.filter_menu_col.unwrap_or(s.active.col);
        let sheet = s.workbook.active();
        let z = s.zoom;
        let col_x: f32 = (0..col).map(|c| sheet.col_width(c) * z).sum();
        let ribbon_h = match s.ribbon_mode {
            RibbonMode::Full => QAT_H + TAB_BAR_H + RIBBON_FULL_H,
            RibbonMode::Icons => QAT_H + RIBBON_ICONS_H,
            RibbonMode::Hidden => QAT_H,
        };
        let filter_bar_h = if s.filter_enabled { 28.0 } else { 0.0 };
        let top_y = ribbon_h + FORMULA_BAR_H + filter_bar_h + (COL_HDR_H + ROW_H) * z + 2.0;
        let left_x = (sb_off + ROW_HDR_W * z + col_x).min(820.0);
        return el()
            .key("popover-backdrop")
            .w_full()
            .h_full()
            .absolute(0.0, 0.0)
            .on_press(|s: &mut AppState| {
                s.popover = PopoverKind::None;
                s.filter_menu_col = None;
            })
            .child(
                row()
                    .w_full()
                    .items_start()
                    .justify_start()
                    .pt(top_y)
                    .pl(left_x)
                    .child(menu)
            );
    }

    let sb_off = if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 };
    let (top_off, left_off) = match s.ribbon_mode {
        RibbonMode::Full => {
            let base_y = QAT_H + TAB_BAR_H + RIBBON_FULL_H - 4.0;
            let x = match s.popover {
                PopoverKind::FormatMenu => sb_off + 148.0,
                PopoverKind::TextColor => sb_off + 148.0,
                PopoverKind::FillColor => sb_off + 178.0,
                PopoverKind::FunctionsMenu => sb_off + 640.0,
                PopoverKind::ValidationMenu => sb_off + 475.0,
                PopoverKind::CondFormatMenu => sb_off + 490.0,
                PopoverKind::ColumnChooser => sb_off + 470.0,
                PopoverKind::PageSetupMenu => sb_off + 430.0,
                PopoverKind::NewMenu => sb_off + 190.0,
                PopoverKind::SummaryMenu => {
                    let sheet = s.workbook.active();
                    let cx: f32 = sheet
                        .visible_cols()
                        .iter()
                        .take_while(|&&c| c != s.summary_menu_col)
                        .map(|&c| sheet.col_width(c) * s.zoom)
                        .sum();
                    (sb_off + ROW_HDR_W * s.zoom + cx).min(800.0)
                }
                PopoverKind::GroupMenu => sb_off + 600.0,
                PopoverKind::StylesGalleryMenu => sb_off + 470.0,
                PopoverKind::CellChoiceMenu | PopoverKind::DatePickerMenu => {
                    let sheet = s.workbook.active();
                    let cx: f32 = (0..s.active.col).map(|c| sheet.col_width(c) * s.zoom).sum();
                    (sb_off + ROW_HDR_W * s.zoom + cx).min(820.0)
                }
                PopoverKind::MoreMenu => sb_off + 690.0,
                _ => sb_off + 160.0,
            };
            (base_y, x)
        }
        RibbonMode::Icons => {
            let base_y = QAT_H + RIBBON_ICONS_H - 2.0;
            let x = match s.popover {
                PopoverKind::TextColor => sb_off + 150.0,
                PopoverKind::FillColor => sb_off + 180.0,
                PopoverKind::FormatMenu => sb_off + 210.0,
                PopoverKind::FunctionsMenu => sb_off + 470.0,
                PopoverKind::MoreMenu => sb_off + 540.0,
                _ => sb_off + 180.0,
            };
            (base_y, x)
        }
        RibbonMode::Hidden => (QAT_H, sb_off + 12.0),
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
                .items_start()
                .justify_start()
                .pt(if matches!(s.popover, PopoverKind::CellChoiceMenu | PopoverKind::DatePickerMenu) {
                    let rb_h = match s.ribbon_mode {
                        RibbonMode::Full => QAT_H + TAB_BAR_H + RIBBON_FULL_H,
                        RibbonMode::Icons => QAT_H + RIBBON_ICONS_H,
                        RibbonMode::Hidden => QAT_H,
                    };
                    let fb_h = if s.filter_enabled { 28.0 } else { 0.0 };
                    rb_h + FORMULA_BAR_H + fb_h + COL_HDR_H * s.zoom + (s.active.row as f32 + 1.0) * ROW_H * s.zoom + 2.0
                } else {
                    top_off
                })
                .pl(left_off)
                .child(menu)
        )
}

fn ribbon_mode_menu_item(key: &'static str, ic: &'static rune::Icon, label: &'static str, active: bool) -> El {
    row()
        .key(key)
        .w_full()
        .h(28.0)
        .px(10.0)
        .items_center()
        .justify_between()
        .radius(6.0)
        .fill(if active { c_accent_pill() } else { Color::TRANSPARENT })
        .hover(if active { c_accent_pill() } else { c_hover() })
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(icon(ic, 14.0).color(if active { c_accent_text() } else { c_toolbar_icon() }))
                .child(
                    text(label)
                        .font(ui_style(12.2, if active { 600.0 } else { 450.0 }, false, false))
                        .color(if active { c_accent_text() } else { c_text_primary() })
                )
        )
        .child(if active {
            el().size(6.0, 6.0).radius(3.0).fill(c_accent())
        } else {
            el().size(6.0, 6.0)
        })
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

fn file_new_modal(s: &AppState) -> El {
    let mut folder_list = col().w_full().gap(4.0);

    let all_selected = s.file_new_folder.is_none();
    folder_list = folder_list.child(
        row()
            .key("file-new-folder-all")
            .w_full()
            .h(34.0)
            .px(10.0)
            .gap(9.0)
            .items_center()
            .radius(7.0)
            .fill(if all_selected { c_accent_pill() } else { Color::TRANSPARENT })
            .border(1.0, if all_selected { c_accent() } else { Color::TRANSPARENT })
            .hover(c_accent_pill())
            .on_press(|s: &mut AppState| s.file_new_folder = None)
            .child(icon(&icons::ALL_SHEETS, 14.0).color(if all_selected { c_accent_text() } else { c_text_secondary() }))
            .child(
                text("All Items (No Folder)")
                    .font(ui_style(12.6, if all_selected { 600.0 } else { 450.0 }, false, false))
                    .color(if all_selected { c_accent_text() } else { c_text_primary() }),
            ),
    );

    for folder in s.workbook.folders.iter().filter(|f| !f.is_smart) {
        let fid = folder.id;
        let selected = s.file_new_folder == Some(fid);
        folder_list = folder_list.child(
            row()
                .key(format!("file-new-folder-{fid}"))
                .w_full()
                .h(34.0)
                .px(10.0)
                .gap(9.0)
                .items_center()
                .radius(7.0)
                .fill(if selected { c_accent_pill() } else { Color::TRANSPARENT })
                .border(1.0, if selected { c_accent() } else { Color::TRANSPARENT })
                .hover(c_accent_pill())
                .on_press(move |s: &mut AppState| s.file_new_folder = Some(fid))
                .child(icon(&icons::FOLDER, 14.0).color(if selected { c_accent_text() } else { c_text_secondary() }))
                .child(
                    text(folder.name.clone())
                        .font(ui_style(12.6, if selected { 600.0 } else { 450.0 }, false, false))
                        .color(if selected { c_accent_text() } else { c_text_primary() })
                        .truncate(),
                ),
        );
    }

    let type_options = [
        (NewItemKind::Note, "Note", &icons::DOC_TEXT),
        (NewItemKind::Sheet, "Sheet", &icons::COMPOSE),
        (NewItemKind::Report, "Report", &icons::PRINT),
        (NewItemKind::Deck, "Slides", &icons::SLIDES),
        (NewItemKind::Cards, "Cards", &icons::COPY),
        (NewItemKind::Udm, "UDM", &icons::ALL_SHEETS),
        (NewItemKind::Kanban, "Board", &icons::SIDEBAR),
        (NewItemKind::Calendar, "Calendar", &icons::DOC_TEXT),
        (NewItemKind::Canvas, "Canvas", &icons::COPY),
    ];
    let mut type_row = row().grow(1.0).gap(6.0);
    for (kind, label, ic) in type_options {
        let active = s.file_new_kind == kind;
        type_row = type_row.child(
            row()
                .key(format!("file-new-kind-{label}"))
                .grow(1.0)
                .h(32.0)
                .px(10.0)
                .gap(6.0)
                .center()
                .radius(7.0)
                .fill(if active { c_accent_pill() } else { c_ribbon_bg() })
                .border(if active { 1.5 } else { 1.0 }, if active { c_accent() } else { c_border() })
                .hover(c_accent_pill())
                .on_press(move |s: &mut AppState| s.file_new_kind = kind)
                .child(icon(ic, 13.5).color(if active { c_accent_text() } else { c_text_secondary() }))
                .child(
                    text(label)
                        .font(ui_style(12.2, if active { 650.0 } else { 500.0 }, false, false))
                        .color(if active { c_accent_text() } else { c_text_primary() }),
                ),
        );
    }

    let placeholder = match s.file_new_kind {
        NewItemKind::Note => "Untitled Note",
        NewItemKind::Sheet => "Untitled Sheet",
        NewItemKind::Report => "Untitled Report",
        NewItemKind::Deck => "Untitled Presentation",
        NewItemKind::Cards => "Untitled Flash Cards",
        NewItemKind::Udm => "Untitled UDM",
        NewItemKind::Kanban => "Untitled Kanban",
        NewItemKind::Calendar => "Untitled Calendar",
        NewItemKind::Canvas => "Untitled Canvas",
    };

    let card = col()
        .key("file-new-modal")
        .w(660.0)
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
                .child(
                    text("New File")
                        .font(ui_style(16.0, 700.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    el()
                        .key("file-new-close")
                        .size(26.0, 26.0)
                        .center()
                        .radius(6.0)
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.close_file_new_modal())
                        .child(icon(&icons::CLOSE, 13.0).color(c_text_secondary())),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text("Folder")
                        .font(ui_style(11.6, 600.0, false, false))
                        .color(c_text_muted()),
                )
                .child(
                    el()
                        .w_full()
                        .min_h(120.0)
                        .max_h(210.0)
                        .padding(8.0)
                        .radius(8.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .scroll(ScrollSpec::default())
                        .child(folder_list),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    text("Name:")
                        .font(ui_style(12.6, 500.0, false, false))
                        .color(c_text_primary())
                        .w(48.0),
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
                            text_input(&s.file_new_name, ui_style(12.6, 450.0, false, false))
                                .key("file-new-name-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder(placeholder, c_text_muted())
                                .label("New file name")
                                .on_edit(|s: &mut AppState| &mut s.file_new_name)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.confirm_file_new()),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    text("Type:")
                        .font(ui_style(12.6, 500.0, false, false))
                        .color(c_text_primary())
                        .w(48.0),
                )
                .child(type_row),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(
                    el()
                        .key("btn-file-new-cancel")
                        .w(74.0)
                        .h(30.0)
                        .center()
                        .radius(7.0)
                        .fill(Color::srgb(0xEAECE9))
                        .hover(Color::srgb(0xDFE2DD))
                        .on_press(|s: &mut AppState| s.close_file_new_modal())
                        .child(
                            text("Cancel")
                                .font(ui_style(12.5, 500.0, false, false))
                                .color(c_text_primary()),
                        ),
                )
                .child(
                    el()
                        .key("btn-file-new-create")
                        .w(78.0)
                        .h(30.0)
                        .center()
                        .radius(7.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| s.confirm_file_new())
                        .child(
                            text("Create")
                                .font(ui_style(12.5, 600.0, false, false))
                                .color(c_canvas_bg()),
                        ),
                ),
        );

    el()
        .key("file-new-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x38))
        .on_press(|s: &mut AppState| s.close_file_new_modal())
        .child(card)
}

fn about_modal(s: &AppState) -> El {
    let total = s.workbook.sheets.len();
    let notes = s.workbook.sheets.iter().filter(|sh| sh.is_note()).count();
    let decks = s.workbook.sheets.iter().filter(|sh| sh.is_deck()).count();
    let cards = s.workbook.sheets.iter().filter(|sh| sh.is_cards()).count();
    let sheets = total.saturating_sub(notes + decks + cards);
    let folders = s.workbook.folders.len();

    let card = col()
        .key("about-modal")
        .w(420.0)
        .padding(24.0)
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
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Omabinder")
                                .font(ui_style(20.0, 750.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            text(format!("Version v{}  ·  MIT License", crate::updater::CURRENT_VERSION))
                                .font(ui_style(12.0, 500.0, false, true))
                                .color(c_text_muted()),
                        ),
                )
                .child(
                    el()
                        .key("about-close")
                        .size(26.0, 26.0)
                        .center()
                        .radius(6.0)
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.close_about_modal())
                        .child(icon(&icons::CLOSE, 13.0).color(c_text_secondary())),
                ),
        )
        .child(
            col()
                .w_full()
                .padding(12.0)
                .gap(4.0)
                .radius(8.0)
                .fill(c_ribbon_bg())
                .border(1.0, c_border())
                .child(
                    text("Binder Summary")
                        .font(ui_style(11.6, 650.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    text(format!(
                        "{sheets} sheets  ·  {notes} notes  ·  {decks} decks  ·  {cards} card sets  ·  {folders} folders"
                    ))
                    .font(ui_style(11.6, 400.0, false, false))
                    .color(c_text_muted()),
                ),
        )
        .child(
            text("https://wcoy7.github.io/omabinder/  ·  https://github.com/wcoy7/omabinder")
                .font(ui_style(11.0, 400.0, false, true))
                .color(c_accent_text()),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(
                    el()
                        .key("about-check-updates")
                        .h(30.0)
                        .px(12.0)
                        .center()
                        .radius(7.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| {
                            s.close_about_modal();
                            s.open_backstage(BackstageSection::Options);
                            s.check_for_updates();
                        })
                        .child(
                            text("Check for Updates")
                                .font(ui_style(12.2, 500.0, false, false))
                                .color(c_text_primary()),
                        ),
                )
                .child(
                    el()
                        .key("about-ok")
                        .h(30.0)
                        .px(16.0)
                        .center()
                        .radius(7.0)
                        .fill(c_accent())
                        .hover(c_accent_text())
                        .on_press(|s: &mut AppState| s.close_about_modal())
                        .child(
                            text("Close")
                                .font(ui_style(12.2, 600.0, false, false))
                                .color(c_canvas_bg()),
                        ),
                ),
        );

    el()
        .key("about-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x38))
        .on_press(|s: &mut AppState| s.close_about_modal())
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
        .fill(c_header_bg())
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

const CHART_COLORS: &[u32] = &[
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
        .map(|(i, (lbl, v))| (lbl.clone(), v.abs(), CHART_COLORS[i % CHART_COLORS.len()]))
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

fn customize_modal(s: &AppState) -> El {
    let draft = s.customize_draft.as_ref().unwrap_or(&s.ribbon_config);
    let is_ribbon = s.customize_pane == CustomizePane::Ribbon;

    // Header bar for the "Ribbon and Toolbar" preferences window
    let header = row()
        .key("cust-header")
        .w_full()
        .h(42.0)
        .px(14.0)
        .items_center()
        .justify_between()
        .fill(Color::srgb(0xECEEEB))
        .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(icon(&icons::RIBBON_MODE, 15.0).color(c_accent()))
                .child(
                    text("Ribbon and Toolbar")
                        .font(ui_style(13.2, 650.0, false, false))
                        .color(c_text_primary())
                )
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    row()
                        .key("cust-search-box")
                        .w(180.0)
                        .h(25.0)
                        .px(8.0)
                        .gap(5.0)
                        .items_center()
                        .radius(6.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .child(icon(&icons::SEARCH, 12.0).color(c_text_muted()))
                        .child(
                            text_input(&s.customize_search, ui_style(11.6, 400.0, false, false))
                                .key("cust-search-input")
                                .single_line()
                                .grow(1.0)
                                .color(c_text_primary())
                                .placeholder("Search", c_text_muted())
                                .label("Search commands")
                                .on_edit(|s: &mut AppState| &mut s.customize_search)
                        )
                )
                .child(
                    el()
                        .key("cust-close")
                        .size(24.0, 24.0)
                        .center()
                        .radius(5.0)
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.close_customize_modal())
                        .child(icon(&icons::CLOSE, 13.0).color(c_text_secondary()))
                )
        );

    // Centered segmented control: Ribbon | Quick Access Toolbar
    let seg = row()
        .key("cust-segmented")
        .h(26.0)
        .radius(6.0)
        .fill(c_canvas_bg())
        .border(1.0, c_ribbon_divider())
        .child(
            el()
                .key("cust-seg-ribbon")
                .h_full()
                .px(14.0)
                .center()
                .radius(5.0)
                .fill(if is_ribbon { c_accent() } else { Color::TRANSPARENT })
                .hover(if is_ribbon { c_accent() } else { c_hover() })
                .on_press(|s: &mut AppState| {
                    s.customize_pane = CustomizePane::Ribbon;
                    s.customize_show_more_menu = false;
                    s.customize_target = Some(CustomizeTarget::Tab(
                        1.min(s.customize_draft.as_ref().map(|d| d.tabs.len().saturating_sub(1)).unwrap_or(0)),
                    ));
                })
                .child(
                    text("Ribbon")
                        .font(ui_style(11.8, if is_ribbon { 600.0 } else { 500.0 }, false, false))
                        .color(if is_ribbon { c_canvas_bg() } else { c_text_primary() })
                )
        )
        .child(
            el()
                .key("cust-seg-qat")
                .h_full()
                .px(14.0)
                .center()
                .radius(5.0)
                .fill(if !is_ribbon { c_accent() } else { Color::TRANSPARENT })
                .hover(if !is_ribbon { c_accent() } else { c_hover() })
                .on_press(|s: &mut AppState| {
                    s.customize_pane = CustomizePane::QuickAccess;
                    s.customize_show_more_menu = false;
                    let has_qat = s
                        .customize_draft
                        .as_ref()
                        .is_some_and(|d| !d.qat.is_empty());
                    s.customize_target = has_qat.then_some(CustomizeTarget::QatItem(0));
                })
                .child(
                    text("Quick Access Toolbar")
                        .font(ui_style(11.8, if !is_ribbon { 600.0 } else { 500.0 }, false, false))
                        .color(if !is_ribbon { c_canvas_bg() } else { c_text_primary() })
                )
        );

    // Left pane: Choose commands from
    let query = s.customize_search.text.clone();
    let mut cmd_list = col().key("cust-cmd-list").w_full().py(2.0);
    let mut matched = 0usize;
    for &cmd in CommandId::ALL {
        if !cmd.matches_filter(s.customize_category, &query) {
            continue;
        }
        matched += 1;
        let selected = s.customize_selected_cmd == Some(cmd);
        cmd_list = cmd_list.child(
            row()
                .key(format!("cust-cmd-{}", cmd.label()))
                .w_full()
                .h(25.0)
                .px(8.0)
                .gap(8.0)
                .items_center()
                .fill(if selected { c_accent() } else { Color::TRANSPARENT })
                .hover(if selected { c_accent() } else { c_ribbon_hover() })
                .on_press(move |s: &mut AppState| s.customize_selected_cmd = Some(cmd))
                .on_double_press(move |s: &mut AppState, _tx: &mut rune::Tx| {
                    s.customize_selected_cmd = Some(cmd);
                    s.customize_add_selected();
                })
                .child(icon(cmd.icon(), 13.5).color(if selected { c_canvas_bg() } else { c_toolbar_icon() }))
                .child(
                    text(cmd.label())
                        .font(ui_style(11.6, if selected { 550.0 } else { 450.0 }, false, false))
                        .color(if selected { c_canvas_bg() } else { c_text_primary() })
                        .truncate()
                )
        );
    }
    if matched == 0 {
        cmd_list = cmd_list.child(
            el()
                .w_full()
                .py(24.0)
                .center()
                .child(
                    text("No matching commands")
                        .font(ui_style(11.5, 400.0, false, false))
                        .color(c_text_muted())
                )
        );
    }

    let left_pane = col()
        .key("cust-left-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .gap(6.0)
        .child(
            text("Choose commands from:")
                .font(ui_style(11.4, 500.0, false, false))
                .color(c_text_primary())
        )
        .child(
            row()
                .key("cust-cat-dropdown")
                .w_full()
                .h(26.0)
                .px(9.0)
                .items_center()
                .justify_between()
                .radius(5.0)
                .fill(c_canvas_bg())
                .border(1.0, c_ribbon_divider())
                .hover(c_ribbon_hover())
                .on_press(|s: &mut AppState| {
                    s.customize_show_cat_menu = !s.customize_show_cat_menu;
                    s.customize_show_more_menu = false;
                })
                .child(
                    text(s.customize_category.label())
                        .font(ui_style(11.6, 500.0, false, false))
                        .color(c_text_primary())
                )
                .child(
                    el()
                        .size(18.0, 18.0)
                        .center()
                        .radius(4.0)
                        .fill(c_accent())
                        .child(icon(&icons::CHEVRON_DOWN, 11.0).color(c_canvas_bg()))
                )
        )
        .child(
            el()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .radius(4.0)
                .fill(c_canvas_bg())
                .border(1.0, c_ribbon_divider())
                .child(cmd_list.scroll(ScrollSpec::default()).w_full().h_full())
        );

    // Center transfer column (> and <)
    let can_add = s.customize_selected_cmd.is_some();
    let can_remove = s.customize_target.is_some();
    let center_buttons = col()
        .key("cust-transfer")
        .w(48.0)
        .gap(8.0)
        .items_center()
        .justify_center()
        .child(
            el()
                .key("cust-btn-add")
                .w(38.0)
                .h(26.0)
                .center()
                .radius(5.0)
                .fill(if can_add { c_canvas_bg() } else { Color::srgb(0xECEEEB) })
                .border(1.0, c_ribbon_divider())
                .hover(if can_add { c_accent_pill() } else { Color::srgb(0xECEEEB) })
                .label("Add command")
                .on_press(|s: &mut AppState| s.customize_add_selected())
                .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(if can_add { c_text_primary() } else { c_text_muted() }))
        )
        .child(
            el()
                .key("cust-btn-remove")
                .w(38.0)
                .h(26.0)
                .center()
                .radius(5.0)
                .fill(if can_remove { c_canvas_bg() } else { Color::srgb(0xECEEEB) })
                .border(1.0, c_ribbon_divider())
                .hover(if can_remove { Color::srgb(0xFBE4E4) } else { Color::srgb(0xECEEEB) })
                .label("Remove selected")
                .on_press(|s: &mut AppState| s.customize_remove_selected())
                .child(icon(&icons::CHEVRON_LEFT, 14.0).color(if can_remove { c_text_primary() } else { c_text_muted() }))
        );

    // Right pane: Ribbon tree or Quick Access Toolbar list
    let mut right_list = col().key("cust-right-list").w_full().py(2.0);
    if is_ribbon {
        right_list = right_list.child(
            row()
                .w_full()
                .h(22.0)
                .px(8.0)
                .items_center()
                .fill(Color::srgb(0xF0F1EF))
                .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
                .child(
                    text("Main Tabs")
                        .font(ui_style(10.8, 650.0, false, false))
                        .color(c_text_secondary())
                )
        );
        for (ti, tab) in draft.tabs.iter().enumerate() {
            let expanded = s.customize_expanded_tabs.contains(&tab.id);
            let selected = s.customize_target == Some(CustomizeTarget::Tab(ti));
            let tid = tab.id.clone();
            right_list = right_list.child(
                row()
                    .key(format!("cust-tab-{ti}"))
                    .w_full()
                    .h(24.0)
                    .px(6.0)
                    .gap(5.0)
                    .items_center()
                    .fill(if selected { c_accent_pill() } else { Color::TRANSPARENT })
                    .hover(if selected { c_accent_pill() } else { c_ribbon_hover() })
                    .on_press(move |s: &mut AppState| s.customize_target = Some(CustomizeTarget::Tab(ti)))
                    .child(
                        el()
                            .size(16.0, 16.0)
                            .center()
                            .radius(3.0)
                            .hover(c_hover())
                            .on_press(move |s: &mut AppState| s.customize_toggle_expand_tab(tid.clone()))
                            .child(
                                icon(
                                    if expanded { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT },
                                    10.5,
                                )
                                .color(c_text_muted())
                            )
                    )
                    .child(
                        customize_checkbox(tab.visible)
                            .on_press(move |s: &mut AppState| s.customize_toggle_tab_visible(ti))
                    )
                    .child(
                        text(tab.label.clone())
                            .font(ui_style(11.6, if tab.visible { 600.0 } else { 450.0 }, false, false))
                            .color(if tab.visible { c_text_primary() } else { c_text_muted() })
                            .truncate()
                    )
            );
            if expanded {
                for (gi, grp) in tab.groups.iter().enumerate() {
                    let g_expanded = s.customize_expanded_groups.contains(&grp.id);
                    let g_selected = s.customize_target == Some(CustomizeTarget::Group(ti, gi));
                    let gid = grp.id.clone();
                    right_list = right_list.child(
                        row()
                            .key(format!("cust-grp-{ti}-{gi}"))
                            .w_full()
                            .h(22.0)
                            .pl(24.0)
                            .pr(8.0)
                            .gap(5.0)
                            .items_center()
                            .fill(if g_selected { c_accent_pill() } else { Color::TRANSPARENT })
                            .hover(if g_selected { c_accent_pill() } else { c_ribbon_hover() })
                            .on_press(move |s: &mut AppState| s.customize_target = Some(CustomizeTarget::Group(ti, gi)))
                            .child(
                                el()
                                    .size(14.0, 14.0)
                                    .center()
                                    .radius(3.0)
                                    .hover(c_hover())
                                    .on_press(move |s: &mut AppState| s.customize_toggle_expand_group(gid.clone()))
                                    .child(
                                        icon(
                                            if g_expanded { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT },
                                            9.5,
                                        )
                                        .color(c_text_muted())
                                    )
                            )
                            .child(
                                customize_checkbox(grp.visible)
                                    .on_press(move |s: &mut AppState| s.customize_toggle_group_visible(ti, gi))
                            )
                            .child(
                                text(grp.label.clone())
                                    .font(ui_style(11.2, 500.0, false, false))
                                    .color(if grp.visible { c_text_primary() } else { c_text_muted() })
                                    .truncate()
                            )
                    );
                    if g_expanded {
                        for (ci, &cmd) in grp.commands.iter().enumerate() {
                            let c_selected = s.customize_target == Some(CustomizeTarget::GroupCmd(ti, gi, ci));
                            right_list = right_list.child(
                                row()
                                    .key(format!("cust-gcmd-{ti}-{gi}-{ci}"))
                                    .w_full()
                                    .h(21.0)
                                    .pl(46.0)
                                    .pr(8.0)
                                    .gap(6.0)
                                    .items_center()
                                    .fill(if c_selected { c_accent() } else { Color::TRANSPARENT })
                                    .hover(if c_selected { c_accent() } else { c_ribbon_hover() })
                                    .on_press(move |s: &mut AppState| s.customize_target = Some(CustomizeTarget::GroupCmd(ti, gi, ci)))
                                    .child(icon(cmd.icon(), 11.5).color(if c_selected { c_canvas_bg() } else { c_toolbar_icon() }))
                                    .child(
                                        text(cmd.label())
                                            .font(ui_style(10.8, 450.0, false, false))
                                            .color(if c_selected { c_canvas_bg() } else { c_text_secondary() })
                                            .truncate()
                                    )
                            );
                        }
                    }
                }
            }
        }
    } else {
        right_list = right_list.child(
            row()
                .w_full()
                .h(22.0)
                .px(8.0)
                .items_center()
                .fill(Color::srgb(0xF0F1EF))
                .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
                .child(
                    text("Toolbar Buttons (Left to Right)")
                        .font(ui_style(10.8, 650.0, false, false))
                        .color(c_text_secondary())
                )
        );
        for (i, &cmd) in draft.qat.iter().enumerate() {
            let selected = s.customize_target == Some(CustomizeTarget::QatItem(i));
            right_list = right_list.child(
                row()
                    .key(format!("cust-qat-{i}"))
                    .w_full()
                    .h(25.0)
                    .px(10.0)
                    .gap(8.0)
                    .items_center()
                    .fill(if selected { c_accent() } else { Color::TRANSPARENT })
                    .hover(if selected { c_accent() } else { c_ribbon_hover() })
                    .on_press(move |s: &mut AppState| s.customize_target = Some(CustomizeTarget::QatItem(i)))
                    .child(icon(cmd.icon(), 13.5).color(if selected { c_canvas_bg() } else { c_toolbar_icon() }))
                    .child(
                        text(cmd.label())
                            .font(ui_style(11.6, if selected { 550.0 } else { 450.0 }, false, false))
                            .color(if selected { c_canvas_bg() } else { c_text_primary() })
                            .truncate()
                    )
            );
        }
    }

    let mini_toolbar = row()
        .key("cust-right-toolbar")
        .w_full()
        .h(24.0)
        .items_center()
        .fill(Color::srgb(0xF0F1EF))
        .border_sides([1.0, 0.0, 0.0, 0.0], c_ribbon_divider())
        .child(if is_ribbon {
            row()
                .h_full()
                .items_center()
                .child(
                    cust_mini_btn("cust-add-grp", &icons::PLUS, "New group")
                        .on_press(|s: &mut AppState| s.customize_add_group())
                )
                .child(
                    cust_mini_btn("cust-del-item", &icons::MINUS, "Remove / Hide")
                        .on_press(|s: &mut AppState| s.customize_remove_selected())
                )
                .child(
                    cust_mini_btn("cust-more", &icons::MORE_CIRCLE, "More options")
                        .on_press(|s: &mut AppState| {
                            s.customize_show_more_menu = !s.customize_show_more_menu;
                            s.customize_show_cat_menu = false;
                        })
                )
        } else {
            row()
                .h_full()
                .items_center()
                .child(
                    cust_mini_btn("cust-qat-add", &icons::PLUS, "Add selected")
                        .on_press(|s: &mut AppState| s.customize_add_selected())
                )
                .child(
                    cust_mini_btn("cust-qat-rem", &icons::MINUS, "Remove selected")
                        .on_press(|s: &mut AppState| s.customize_remove_selected())
                )
        })
        .child(el().grow(1.0).h(1.0))
        .child(
            cust_mini_btn("cust-move-up", &icons::ARROW_UP, "Move up")
                .on_press(|s: &mut AppState| s.customize_move_selected(-1))
        )
        .child(
            cust_mini_btn("cust-move-down", &icons::ARROW_DOWN, "Move down")
                .on_press(|s: &mut AppState| s.customize_move_selected(1))
        );

    let right_pane = col()
        .key("cust-right-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .gap(6.0)
        .child(
            text(if is_ribbon { "Customize the Ribbon:" } else { "Customize Quick Access Toolbar:" })
                .font(ui_style(11.4, 500.0, false, false))
                .color(c_text_primary())
        )
        .child(
            row()
                .w_full()
                .h(26.0)
                .px(9.0)
                .items_center()
                .justify_between()
                .radius(5.0)
                .fill(c_canvas_bg())
                .border(1.0, c_ribbon_divider())
                .child(
                    text(if is_ribbon { "Main Tabs" } else { "For all sheets" })
                        .font(ui_style(11.6, 500.0, false, false))
                        .color(c_text_primary())
                )
                .child(
                    text(if is_ribbon {
                        format!("{} tabs", draft.tabs.len())
                    } else {
                        format!("{} items", draft.qat.len())
                    })
                    .font(ui_style(10.6, 450.0, false, true))
                    .color(c_text_muted())
                )
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .radius(4.0)
                .fill(c_canvas_bg())
                .border(1.0, c_ribbon_divider())
                .child(right_list.scroll(ScrollSpec::default()).w_full().grow(1.0).min_h(0.0))
                .child(mini_toolbar)
        )
        .child(
            text("Use ▲ ▼ to reorder, or > < to add and remove")
                .font(ui_style(10.2, 400.0, false, false))
                .color(c_text_muted())
        );

    let footer = row()
        .key("cust-footer")
        .w_full()
        .h(46.0)
        .px(18.0)
        .items_center()
        .justify_between()
        .fill(Color::srgb(0xECEEEB))
        .border_sides([1.0, 0.0, 0.0, 0.0], c_ribbon_divider())
        .child(
            el()
                .key("cust-btn-reset")
                .h(26.0)
                .px(12.0)
                .center()
                .radius(6.0)
                .fill(c_canvas_bg())
                .border(1.0, c_ribbon_divider())
                .hover(c_hover())
                .on_press(|s: &mut AppState| s.reset_customize_defaults())
                .child(
                    text("Reset Defaults")
                        .font(ui_style(11.6, 500.0, false, false))
                        .color(c_text_secondary())
                )
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    el()
                        .key("cust-btn-revert")
                        .h(26.0)
                        .px(14.0)
                        .center()
                        .radius(6.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.revert_customize())
                        .child(
                            text("Revert")
                                .font(ui_style(11.8, 500.0, false, false))
                                .color(c_text_primary())
                        )
                )
                .child(
                    el()
                        .key("cust-btn-apply")
                        .h(26.0)
                        .px(16.0)
                        .center()
                        .radius(6.0)
                        .fill(c_accent())
                        .hover(c_accent_dark())
                        .on_press(|s: &mut AppState| s.apply_customize())
                        .child(
                            text("Apply")
                                .font(ui_style(11.8, 600.0, false, false))
                                .color(c_canvas_bg())
                        )
                )
        );

    let mut card = col()
        .key("customize-modal")
        .w(716.0)
        .h(504.0)
        .radius(12.0)
        .fill(Color::srgb(0xF3F4F2))
        .border(1.0, c_popover_border())
        .on_press(|_s: &mut AppState| {})
        .child(header)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(22.0)
                .pt(12.0)
                .pb(10.0)
                .gap(12.0)
                .items_center()
                .child(seg)
                .child(
                    row()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .gap(4.0)
                        .items_center()
                        .child(left_pane)
                        .child(center_buttons)
                        .child(right_pane)
                )
        )
        .child(footer);

    // Inline dropdown menu for "Choose commands from:"
    if s.customize_show_cat_menu {
        let mut cm = menu_card("cust-cat-menu", 210.0);
        for &cat in CommandCategory::ALL {
            let active = cat == s.customize_category;
            cm = cm.child(
                menu_item(format!("cust-cat-{}", cat.label()), cat.label(), active).on_press(move |s: &mut AppState| {
                    s.customize_category = cat;
                    s.customize_show_cat_menu = false;
                }),
            );
        }
        card = card.child(
            el()
                .absolute(22.0, 140.0)
                .child(cm),
        );
    }

    // Inline popover menu for "···" button (New Tab / New Group / Reset Defaults)
    if s.customize_show_more_menu {
        let mm = menu_card("cust-more-menu", 168.0)
            .child(menu_item("cust-mm-tab", "New Custom Tab", false).on_press(|s: &mut AppState| s.customize_add_tab()))
            .child(menu_item("cust-mm-grp", "New Custom Group", false).on_press(|s: &mut AppState| s.customize_add_group()))
            .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
            .child(menu_item("cust-mm-reset", "Reset All Defaults", false).on_press(|s: &mut AppState| s.reset_customize_defaults()));
        card = card.child(
            el()
                .absolute(400.0, 326.0)
                .child(mm),
        );
    }

    el()
        .key("customize-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x38))
        .on_press(|s: &mut AppState| s.close_customize_modal())
        .child(card)
}

fn customize_checkbox(checked: bool) -> El {
    el()
        .size(14.0, 14.0)
        .center()
        .radius(3.5)
        .fill(if checked { c_accent() } else { c_canvas_bg() })
        .border(1.0, if checked { c_accent() } else { c_ribbon_divider() })
        .child(if checked {
            icon(&icons::CHECK, 10.0).color(c_canvas_bg())
        } else {
            el().size(1.0, 1.0)
        })
}

fn cust_mini_btn(key: &'static str, ic: &'static rune::Icon, label: &'static str) -> El {
    el()
        .key(key)
        .w(24.0)
        .h(22.0)
        .center()
        .hover(c_ribbon_hover())
        .border_sides([0.0, 1.0, 0.0, 0.0], c_ribbon_divider())
        .label(label)
        .child(icon(ic, 11.5).color(c_text_secondary()))
}

// ============================================================================
// DevExpress WinForms Bars Features:
// KeyTips, Floating Mini Toolbar, Radial Menu, Command Palette, Backstage View
// ============================================================================

fn keytip_badge(label: String) -> El {
    el()
        .px(4.0)
        .h(14.0)
        .center()
        .radius(3.0)
        .fill(Color::srgb(0x1B1F1C))
        .border(0.75, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x66))
        .absolute(1.0, 1.0)
        .child(
            text(label)
                .font(ui_style(8.6, 700.0, false, false))
                .color(Color::srgb(0xFFFFFF)),
        )
}

fn keytip_badge_inline(label: String) -> El {
    el()
        .px(3.5)
        .h(14.0)
        .center()
        .radius(3.0)
        .fill(Color::srgb(0x1B1F1C))
        .border(0.75, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x66))
        .child(
            text(label)
                .font(ui_style(8.4, 700.0, false, false))
                .color(Color::srgb(0xFFFFFF)),
        )
}

fn floating_mini_toolbar(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let style = sheet.get_style(s.active);
    let align = sheet.effective_align(s.active);
    let (sel_a, _sel_b) = s.selected_bounds();
    let sb_off = if s.sidebar_visible() { SIDEBAR_WIDTH } else { 0.0 };
    let rb_h = match s.ribbon_mode {
        RibbonMode::Full => QAT_H + TAB_BAR_H + RIBBON_FULL_H,
        RibbonMode::Icons => QAT_H + RIBBON_ICONS_H,
        RibbonMode::Hidden => QAT_H,
    };
    let fb_h = if s.filter_enabled { 28.0 } else { 0.0 };
    let col_x: f32 = (0..sel_a.col).map(|c| sheet.col_width(c) * s.zoom).sum();
    let row_y = (sel_a.row as f32) * ROW_H * s.zoom;
    let x = (sb_off + ROW_HDR_W * s.zoom + col_x).min(680.0).max(sb_off + 12.0);
    let y = (rb_h + FORMULA_BAR_H + fb_h + COL_HDR_H * s.zoom + row_y - 40.0).max(rb_h + 6.0);

    let bar = row()
        .key("mini-toolbar")
        .h(32.0)
        .px(6.0)
        .gap(2.0)
        .items_center()
        .radius(8.0)
        .fill(c_canvas_bg())
        .border(1.0, c_popover_border())
        .on_press(|_s: &mut AppState| {})
        .child(
            el()
                .key("mt-bold")
                .size(24.0, 24.0)
                .center()
                .radius(5.0)
                .fill(if style.bold { c_accent_pill() } else { Color::TRANSPARENT })
                .hover(c_ribbon_hover())
                .on_press(|s: &mut AppState| s.toggle_bold())
                .child(text("B").font(ui_style(12.2, 700.0, false, false)).color(if style.bold { c_accent_text() } else { c_text_primary() })),
        )
        .child(
            el()
                .key("mt-italic")
                .size(24.0, 24.0)
                .center()
                .radius(5.0)
                .fill(if style.italic { c_accent_pill() } else { Color::TRANSPARENT })
                .hover(c_ribbon_hover())
                .on_press(|s: &mut AppState| s.toggle_italic())
                .child(text("I").font(ui_style(12.2, 500.0, true, false)).color(if style.italic { c_accent_text() } else { c_text_primary() })),
        )
        .child(el().w(1.0).h(16.0).mx(2.0).fill(c_border()))
        .child(ribbon_text_chip("mt-curr", "$", style.format == NumberFormat::Currency, "Currency").on_press(|s: &mut AppState| s.set_format(NumberFormat::Currency)))
        .child(ribbon_text_chip("mt-pct", "%", style.format == NumberFormat::Percent, "Percent").on_press(|s: &mut AppState| s.set_format(NumberFormat::Percent)))
        .child(ribbon_icon_btn("mt-date", &icons::CALENDAR, 13.0, style.format == NumberFormat::Date, "Date").on_press(|s: &mut AppState| s.set_format(NumberFormat::Date)))
        .child(el().w(1.0).h(16.0).mx(2.0).fill(c_border()))
        .child(ribbon_icon_btn("mt-align-t", &icons::ALIGN_TOP, 13.0, style.valign == VAlign::Top, "Top align").on_press(|s: &mut AppState| s.set_valign(VAlign::Top)))
        .child(ribbon_icon_btn("mt-align-m", &icons::ALIGN_MIDDLE, 13.0, style.valign == VAlign::Middle, "Middle align").on_press(|s: &mut AppState| s.set_valign(VAlign::Middle)))
        .child(ribbon_icon_btn("mt-align-b", &icons::ALIGN_BOTTOM, 13.0, style.valign == VAlign::Bottom, "Bottom align").on_press(|s: &mut AppState| s.set_valign(VAlign::Bottom)))
        .child(ribbon_icon_btn("mt-align-l", &icons::ALIGN_LEFT, 13.0, align == HAlign::Left, "Align left").on_press(|s: &mut AppState| s.set_align(HAlign::Left)))
        .child(ribbon_icon_btn("mt-align-c", &icons::ALIGN_CENTER, 13.0, align == HAlign::Center, "Align center").on_press(|s: &mut AppState| s.set_align(HAlign::Center)))
        .child(ribbon_icon_btn("mt-align-r", &icons::ALIGN_RIGHT, 13.0, align == HAlign::Right, "Align right").on_press(|s: &mut AppState| s.set_align(HAlign::Right)))
        .child(el().w(1.0).h(16.0).mx(2.0).fill(c_border()))
        .child(ribbon_icon_btn("mt-fill", &icons::FILL_BUCKET, 13.0, false, "Fill color").on_press(|s: &mut AppState| s.toggle_popover(PopoverKind::FillColor)))
        .child(ribbon_icon_btn("mt-copy", &icons::COPY, 13.0, false, "Copy with headers").on_press(|s: &mut AppState| s.copy_active_with_headers(true)))
        .child(
            el()
                .key("mt-close")
                .size(20.0, 20.0)
                .center()
                .radius(4.0)
                .hover(c_hover())
                .on_press(|s: &mut AppState| s.hide_mini_toolbar = true)
                .child(icon(&icons::CLOSE, 10.5).color(c_text_muted())),
        );

    el().absolute(x, y).child(bar)
}

fn radial_menu_overlay(_s: &AppState) -> El {
    let items: &[(CommandId, &str, f32)] = &[
        (CommandId::Copy, "Copy", -90.0),
        (CommandId::Paste, "Paste", -45.0),
        (CommandId::Bold, "Bold", 0.0),
        (CommandId::FillColor, "Fill", 45.0),
        (CommandId::AutoSum, "Sum", 90.0),
        (CommandId::SortAsc, "Sort", 135.0),
        (CommandId::ToggleFilter, "Filter", 180.0),
        (CommandId::FormatMenu, "Format", 225.0),
    ];
    let size = 280.0;
    let cx = size * 0.5;
    let cy = size * 0.5;
    let ring_r = 98.0;

    let center = [cx, cy];
    let mut shape = Shape::new();
    // Outer filled disc
    let disc_steps = 64usize;
    let mut disc_pts = Vec::with_capacity(disc_steps);
    for i in 0..disc_steps {
        let a = i as f32 / disc_steps as f32 * std::f32::consts::TAU;
        disc_pts.push([cx + 128.0 * a.cos(), cy + 128.0 * a.sin()]);
    }
    shape = shape.fill(disc_pts, c_canvas_bg());
    // Smooth filled annulus ring (zero stroke seams)
    let r_out = 123.0_f32;
    let r_in = 73.0_f32;
    let segs = 64usize;
    let mut ring_pts = Vec::with_capacity((segs + 1) * 2);
    for i in 0..=segs {
        let a = i as f32 / segs as f32 * std::f32::consts::TAU;
        ring_pts.push([cx + r_out * a.cos(), cy + r_out * a.sin()]);
    }
    for i in (0..=segs).rev() {
        let a = i as f32 / segs as f32 * std::f32::consts::TAU;
        ring_pts.push([cx + r_in * a.cos(), cy + r_in * a.sin()]);
    }
    shape = shape.fill(ring_pts, c_accent_pill());
    // Outer crisp border
    let border_path = Path::arc(center, 128.0, 0.0, std::f32::consts::TAU);
    shape = shape.stroke_path(&border_path, 1.5, LineCap::Butt, c_ribbon_divider());
    // Radial wedge spoke dividers
    for &(_, _, deg) in items {
        let rad = (deg + 22.5).to_radians();
        let spoke = vec![
            [cx + rad.cos() * 34.0, cy + rad.sin() * 34.0],
            [cx + rad.cos() * 126.0, cy + rad.sin() * 126.0],
        ];
        shape = shape.stroke(spoke, 1.0, c_border());
    }
    let ring_canvas = canvas(shape).size(size, size);

    let mut ring = el()
        .key("radial-menu")
        .size(size, size)
        .on_press(|_s: &mut AppState| {})
        .child(ring_canvas);

    for (idx, &(cmd, lbl, deg)) in items.iter().enumerate() {
        let rad = deg.to_radians();
        let bx = cx + rad.cos() * ring_r - 28.0;
        let by = cy + rad.sin() * ring_r - 22.0;
        ring = ring.child(
            col()
                .key(format!("rad-{idx}"))
                .size(56.0, 44.0)
                .center()
                .gap(2.0)
                .radius(8.0)
                .hover(c_accent_pill())
                .absolute(bx, by)
                .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
                    s.show_radial_menu = false;
                    s.execute_command(cmd, tx);
                })
                .child(icon(cmd.icon(), 16.0).color(c_accent()))
                .child(
                    text(lbl)
                        .font(ui_style(9.6, 600.0, false, false))
                        .color(c_text_primary()),
                ),
        );
    }

    // Center hub close button
    ring = ring.child(
        el()
            .key("radial-close")
            .size(54.0, 54.0)
            .center()
            .radius(27.0)
            .fill(c_accent())
            .hover(c_accent_dark())
            .absolute(cx - 27.0, cy - 27.0)
            .on_press(|s: &mut AppState| s.show_radial_menu = false)
            .child(icon(&icons::CLOSE, 18.0).color(c_chrome_text())),
    );

    el()
        .key("radial-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .center()
        .fill(Color::srgba_u8(0, 0, 0, 0x26))
        .on_press(|s: &mut AppState| s.show_radial_menu = false)
        .child(ring)
}

fn command_palette_modal(s: &AppState) -> El {
    let matches = s.palette_matches();
    let mut list = col().key("palette-list").w_full().py(4.0).gap(1.0);
    for (i, &cmd) in matches.iter().enumerate() {
        let selected = i == s.palette_selected;
        let mut right_meta = row().gap(6.0).items_center();
        if let Some(sc) = cmd.shortcut() {
            right_meta = right_meta.child(
                el()
                    .px(6.0)
                    .h(18.0)
                    .center()
                    .radius(4.0)
                    .fill(if selected { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x22) } else { c_search_bg() })
                    .child(
                        text(sc)
                            .font(ui_style(9.6, 600.0, false, true))
                            .color(if selected { Color::srgb(0xFFFFFF) } else { c_text_secondary() }),
                    ),
            );
        }
        list = list.child(
            row()
                .key(format!("pal-{i}"))
                .w_full()
                .h(42.0)
                .px(12.0)
                .gap(10.0)
                .items_center()
                .justify_between()
                .radius(7.0)
                .fill(if selected { c_accent() } else { Color::TRANSPARENT })
                .hover(if selected { c_accent() } else { c_ribbon_hover() })
                .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
                    s.show_command_palette = false;
                    s.execute_command(cmd, tx);
                })
                .child(
                    row()
                        .gap(10.0)
                        .items_center()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(icon(cmd.icon(), 16.0).color(if selected { Color::srgb(0xFFFFFF) } else { c_accent() }))
                        .child(
                            col()
                                .gap(1.0)
                                .min_w(0.0)
                                .child(
                                    text(cmd.label())
                                        .font(ui_style(12.2, 600.0, false, false))
                                        .color(if selected { Color::srgb(0xFFFFFF) } else { c_text_primary() }),
                                )
                                .child(
                                    text(cmd.description())
                                        .font(ui_style(10.4, 400.0, false, false))
                                        .color(if selected { Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xD2) } else { c_text_muted() })
                                        .truncate(),
                                ),
                        ),
                )
                .child(right_meta),
        );
    }

    if matches.is_empty() {
        list = list.child(
            el().w_full().py(28.0).center().child(
                text("No matching commands")
                    .font(ui_style(12.0, 400.0, false, false))
                    .color(c_text_muted()),
            ),
        );
    }

    let card = col()
        .key("command-palette")
        .w(540.0)
        .max_h(440.0)
        .padding(8.0)
        .gap(6.0)
        .radius(12.0)
        .fill(c_canvas_bg())
        .border(1.0, c_popover_border())
        .on_press(|_s: &mut AppState| {})
        .child(
            row()
                .w_full()
                .h(38.0)
                .px(12.0)
                .gap(8.0)
                .items_center()
                .radius(8.0)
                .fill(c_ribbon_bg())
                .border(1.0, c_ribbon_divider())
                .child(icon(&icons::SEARCH, 15.0).color(c_accent()))
                .child(
                    text_input(&s.palette_query, ui_style(13.2, 450.0, false, false))
                        .key("palette-search-input")
                        .single_line()
                        .grow(1.0)
                        .color(c_text_primary())
                        .placeholder("Search commands, formats, charts, data tools…", c_text_muted())
                        .label("Search commands")
                        .on_edit(|s: &mut AppState| &mut s.palette_query)
                        .on_submit(|s: &mut AppState, tx: &mut rune::Tx| s.run_palette_selected(tx)),
                )
                .child(
                    text("Esc")
                        .font(ui_style(10.0, 600.0, false, false))
                        .color(c_text_muted()),
                ),
        )
        .child(list.scroll(ScrollSpec::default()).w_full().h(320.0));

    el()
        .key("palette-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .pt(76.0)
        .items_start()
        .justify_center()
        .fill(Color::srgba_u8(0, 0, 0, 0x36))
        .on_press(|s: &mut AppState| s.close_command_palette())
        .child(card)
}

fn backstage_view(s: &AppState) -> El {
    let nav_items = [
        (BackstageSection::Home, "Recent Sheets", &icons::ALL_SHEETS),
        (BackstageSection::Templates, "Templates", &icons::TEMPLATES),
        (BackstageSection::ImportExport, "Import & Export", &icons::UPLOAD),
        (BackstageSection::Sync, "Cloud Sync", &icons::CLOUD),
        (BackstageSection::Options, "Options & Theme", &icons::PALETTE),
    ];

    let mut rail = col()
        .key("backstage-rail")
        .w(220.0)
        .h_full()
        .px(12.0)
        .py(14.0)
        .gap(4.0)
        .fill(c_chrome_bg())
        .child(
            row()
                .key("bs-back")
                .w_full()
                .h(34.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .radius(7.0)
                .hover(c_chrome_hover())
                .on_press(|s: &mut AppState| s.close_backstage())
                .child(icon(&icons::CHEVRON_LEFT, 14.0).color(c_chrome_text()))
                .child(
                    text("Back to Sheet")
                        .font(ui_style(12.4, 600.0, false, false))
                        .color(c_chrome_text()),
                ),
        )
        .child(el().w_full().h(1.0).my(6.0).fill(c_chrome_hover()));

    for (sec, lbl, ic) in nav_items {
        let active = s.backstage_section == sec;
        rail = rail.child(
            row()
                .key(format!("bs-nav-{lbl}"))
                .w_full()
                .h(34.0)
                .px(12.0)
                .gap(9.0)
                .items_center()
                .radius(7.0)
                .fill(if active { c_chrome_hover() } else { Color::TRANSPARENT })
                .hover(c_chrome_hover())
                .on_press(move |s: &mut AppState| s.backstage_section = sec)
                .child(icon(ic, 15.0).color(c_chrome_text()))
                .child(
                    text(lbl)
                        .font(ui_style(12.4, if active { 650.0 } else { 500.0 }, false, false))
                        .color(c_chrome_text()),
                ),
        );
    }

    let content = match s.backstage_section {
        BackstageSection::Home => {
            let mut list = col().w_full().gap(6.0);
            for sh in s.workbook.sheets.iter().filter(|sh| Some(sh.id) != s.editing_template_sheet_id) {
                let id = sh.id;
                let active = id == s.workbook.active_id;
                list = list.child(
                    row()
                        .key(format!("bs-sheet-{id}"))
                        .w_full()
                        .h(48.0)
                        .px(14.0)
                        .items_center()
                        .justify_between()
                        .radius(8.0)
                        .fill(if active { c_accent_pill() } else { c_ribbon_bg() })
                        .border(1.0, if active { c_accent() } else { c_border() })
                        .hover(c_accent_pill())
                        .on_press(move |s: &mut AppState| {
                            s.switch_sheet(id);
                            s.close_backstage();
                        })
                        .child(
                            col()
                                .gap(2.0)
                                .child(
                                    text(sh.title.clone())
                                        .font(ui_style(13.0, 600.0, false, false))
                                        .color(c_text_primary()),
                                )
                                .child(
                                    text(format!("{}  ·  {}", sh.time_label, sh.preview_text()))
                                        .font(ui_style(11.0, 400.0, false, false))
                                        .color(c_text_muted())
                                        .truncate(),
                                ),
                        )
                        .child(
                            text(if active { "Active" } else { "Open" })
                                .font(ui_style(11.0, 600.0, false, false))
                                .color(c_accent_text()),
                        ),
                );
            }
            col()
                .w_full()
                .gap(16.0)
                .child(
                    row()
                        .w_full()
                        .gap(16.0)
                        .items_center()
                        .justify_between()
                        .child(
                            text("Recent Sheets")
                                .font(ui_style(22.0, 700.0, false, false))
                                .color(c_text_primary())
                                .truncate(),
                        )
                        .child(
                            row()
                                .gap(8.0)
                                .child(bs_action_btn("bs-new", "New…", true).on_press(|s: &mut AppState, tx: &mut rune::Tx| {
                                    s.open_file_new_modal(NewItemKind::Sheet, tx);
                                }))
                                .child(bs_action_btn("bs-save", "Save Workbook", false).on_press(|s: &mut AppState| s.save_now()))
                                .child(bs_action_btn("bs-dup", "Duplicate Active", false).on_press(|s: &mut AppState| {
                                    s.duplicate_active_sheet();
                                    s.close_backstage();
                                })),
                        ),
                )
                .child(list)
        }
        BackstageSection::Templates => col()
            .w_full()
            .gap(16.0)
            .child(
                text("Templates")
                    .font(ui_style(22.0, 700.0, false, false))
                    .color(c_text_primary()),
            )
            .child(
                text("Create a sheet from one of 14 editable templates or save your current sheet as a reusable template.")
                    .font(ui_style(12.6, 400.0, false, false))
                    .color(c_text_secondary()),
            )
            .child(
                row()
                    .gap(10.0)
                    .child(bs_action_btn("bs-open-tpl", "Open Templates Gallery", true).on_press(|s: &mut AppState| {
                        s.close_backstage();
                        s.open_templates_modal();
                    }))
                    .child(bs_action_btn("bs-save-tpl", "Save Current as Template", false).on_press(|s: &mut AppState| {
                        s.save_active_as_template();
                        s.close_backstage();
                    }))
                    .child(bs_action_btn("bs-refresh-online-tpl", "Refresh Online Templates", false).on_press(|s: &mut AppState| {
                        s.refresh_online_templates();
                    })),
            )
            .child({
                use crate::online_templates::OnlineTemplateStatus;
                let status_note = match &s.online_templates_status {
                    OnlineTemplateStatus::Idle => "Click Refresh Online Templates to browse community templates from the templates branch.".to_string(),
                    OnlineTemplateStatus::Loading => "Loading community templates from GitHub…".to_string(),
                    OnlineTemplateStatus::Loaded(list) => format!("{} community templates available (publish via PR to the `templates` branch).", list.len()),
                    OnlineTemplateStatus::Installing(name) => format!("Installing \"{name}\"…"),
                    OnlineTemplateStatus::Error(err) => err.clone(),
                };
                let mut online_list = col().w_full().gap(8.0);
                for entry in &s.online_templates_list {
                    let e_clone = entry.clone();
                    online_list = online_list.child(
                        row()
                            .key(format!("online-tpl-{}", entry.id))
                            .w_full()
                            .padding(12.0)
                            .gap(12.0)
                            .items_center()
                            .justify_between()
                            .radius(8.0)
                            .fill(c_ribbon_bg())
                            .border(1.0, c_border())
                            .child(
                                col()
                                    .grow(1.0)
                                    .gap(2.0)
                                    .child(
                                        text(format!("{}  ·  {}", entry.name, entry.category))
                                            .font(ui_style(12.8, 650.0, false, false))
                                            .color(c_text_primary()),
                                    )
                                    .child(
                                        text(format!("{} (by {})", entry.description, entry.author))
                                            .font(ui_style(11.4, 400.0, false, false))
                                            .color(c_text_muted())
                                            .truncate(),
                                    ),
                            )
                            .child(
                                el()
                                    .key(format!("install-online-{}", entry.id))
                                    .h(30.0)
                                    .px(14.0)
                                    .center()
                                    .radius(7.0)
                                    .fill(c_accent())
                                    .hover(c_accent_text())
                                    .on_press(move |s: &mut AppState| s.install_online_template(e_clone.clone()))
                                    .child(
                                        text("Install")
                                            .font(ui_style(12.2, 600.0, false, false))
                                            .color(c_canvas_bg()),
                                    ),
                            ),
                    );
                }
                col()
                    .w_full()
                    .gap(8.0)
                    .child(
                        text("Online Templates")
                            .font(ui_style(15.0, 700.0, false, false))
                            .color(c_text_primary()),
                    )
                    .child(
                        text(status_note)
                            .font(ui_style(11.8, 400.0, false, false))
                            .color(c_text_muted()),
                    )
                    .child(online_list)
            }),
        BackstageSection::ImportExport => col()
            .w_full()
            .gap(14.0)
            .child(
                text("Import & Export")
                    .font(ui_style(22.0, 700.0, false, false))
                    .color(c_text_primary()),
            )
            .child(
                row()
                    .gap(10.0)
                    .child(bs_card("bs-imp-qfx", &icons::UPLOAD, "Import QFX / OFX", "Bank statements with auto-categorization")
                        .on_press(|s: &mut AppState| { s.close_backstage(); s.import_qfx_dialog(); }))
                    .child(bs_card("bs-imp-csv", &icons::CSV_FILE, "Import CSV", "Quoted RFC-4180 tables into a new sheet")
                        .on_press(|s: &mut AppState| { s.close_backstage(); s.import_csv_dialog(); })),
            )
            .child(
                row()
                    .gap(10.0)
                    .child(bs_card("bs-imp-xlsx", &icons::GRID, "Import Excel (.xlsx)", "Workbooks, values, and formulas")
                        .on_press(|s: &mut AppState| { s.close_backstage(); s.import_excel_dialog(); }))
                    .child(bs_card("bs-imp-num", &icons::TEMPLATES, "Import Apple Numbers", "Modern .numbers spreadsheets")
                        .on_press(|s: &mut AppState| { s.close_backstage(); s.import_numbers_dialog(); })),
            )
            .child(
                row()
                    .gap(10.0)
                    .child(bs_card("bs-exp-csv", &icons::DOWNLOAD, "Export Active Sheet CSV", "Saves directly to your Downloads folder")
                        .on_press(|s: &mut AppState| { s.export_active_csv(); s.close_backstage(); })),
            )
            .child(
                col()
                    .w_full()
                    .padding(14.0)
                    .gap(8.0)
                    .radius(10.0)
                    .fill(c_ribbon_bg())
                    .border(1.0, c_border())
                    .child(
                        text("Encrypted Backup (.enc)")
                            .font(ui_style(13.0, 650.0, false, false))
                            .color(c_text_primary()),
                    )
                    .child(
                        text("Uses ChaCha20 + HMAC-SHA256 with OS entropy and PBKDF2-HMAC-SHA256 (120k rounds).")
                            .font(ui_style(11.0, 450.0, false, false))
                            .color(c_text_muted()),
                    )
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(
                                row()
                                    .grow(1.0)
                                    .h(30.0)
                                    .px(9.0)
                                    .items_center()
                                    .radius(6.0)
                                    .fill(c_canvas_bg())
                                    .border(1.0, c_border())
                                    .child(
                                        text_input(&s.backup_passphrase, ui_style(12.0, 450.0, false, false))
                                            .key("bs-enc-passphrase")
                                            .single_line()
                                            .w_full()
                                            .color(c_text_primary())
                                            .placeholder("Passphrase…", c_text_muted())
                                            .label("Encrypted backup passphrase")
                                            .on_edit(|s: &mut AppState| &mut s.backup_passphrase),
                                    ),
                            )
                            .child(
                                el()
                                    .key("bs-enc-export")
                                    .h(30.0)
                                    .px(12.0)
                                    .center()
                                    .radius(6.0)
                                    .fill(c_accent_pill())
                                    .hover(c_hover())
                                    .on_press(|s: &mut AppState| {
                                        let p = s.backup_passphrase.text.clone();
                                        s.export_encrypted_backup(&p);
                                    })
                                    .child(
                                        text("Export .enc")
                                            .font(ui_style(11.4, 650.0, false, false))
                                            .color(c_accent_text()),
                                    ),
                            )
                            .child(
                                el()
                                    .key("bs-enc-import")
                                    .h(30.0)
                                    .px(12.0)
                                    .center()
                                    .radius(6.0)
                                    .fill(c_canvas_bg())
                                    .border(1.0, c_border())
                                    .hover(c_hover())
                                    .on_press(|s: &mut AppState| {
                                        let p = s.backup_passphrase.text.clone();
                                        s.import_encrypted_backup(&p);
                                    })
                                    .child(
                                        text("Restore .enc")
                                            .font(ui_style(11.4, 600.0, false, false))
                                            .color(c_text_primary()),
                                    ),
                            ),
                    ),
            ),
        BackstageSection::Sync => {
            let active_label = s.sync_place_label();
            let dir_str = s
                .sync_config
                .dir
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "Not syncing (local workbook only)".into());
            col()
                .w_full()
                .gap(14.0)
                .child(
                    text("Cloud Folder Sync")
                        .font(ui_style(22.0, 700.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(8.0)
                        .radius(10.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .child(
                            text(format!(
                                "Live Share (E2E Co-Editing)  ·  {}",
                                match &s.collab.status {
                                    crate::collab::CollabStatus::Offline => "Offline".into(),
                                    crate::collab::CollabStatus::Hosting(a) => format!("Hosting at {a}"),
                                    crate::collab::CollabStatus::Connected(a) => format!("Connected to {a}"),
                                    crate::collab::CollabStatus::Error(e) => format!("Error: {e}"),
                                }
                            ))
                            .font(ui_style(13.5, 650.0, false, false))
                            .color(c_text_primary()),
                        )
                        .child(
                            text("Share colored cursors and live edits over LAN or your free-tier Cloudflare Durable Object relay (relay/cloudflare/). All frames are ChaCha20 + HMAC-SHA256 encrypted.")
                                .font(ui_style(11.0, 450.0, false, false))
                                .color(c_text_muted()),
                        )
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    row()
                                        .w(120.0)
                                        .h(28.0)
                                        .px(8.0)
                                        .items_center()
                                        .radius(6.0)
                                        .fill(c_canvas_bg())
                                        .border(1.0, c_border())
                                        .child(
                                            text_input(&s.collab_name, ui_style(11.8, 450.0, false, false))
                                                .key("collab-name")
                                                .single_line()
                                                .w_full()
                                                .color(c_text_primary())
                                                .placeholder("Your name", c_text_muted())
                                                .label("Display name")
                                                .on_edit(|s: &mut AppState| &mut s.collab_name),
                                        ),
                                )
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
                                            text_input(&s.collab_host_addr, ui_style(11.8, 450.0, false, true))
                                                .key("collab-addr")
                                                .single_line()
                                                .w_full()
                                                .color(c_text_primary())
                                                .placeholder("host:47890", c_text_muted())
                                                .label("Host address")
                                                .on_edit(|s: &mut AppState| &mut s.collab_host_addr),
                                        ),
                                )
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
                                            text_input(&s.collab_room_key, ui_style(11.8, 450.0, false, false))
                                                .key("collab-key")
                                                .single_line()
                                                .w_full()
                                                .color(c_text_primary())
                                                .placeholder("Room key / passphrase…", c_text_muted())
                                                .label("Room key")
                                                .on_edit(|s: &mut AppState| &mut s.collab_room_key),
                                        ),
                                ),
                        )
                        .child(
                            row()
                                .gap(6.0)
                                .child(
                                    el()
                                        .key("collab-host-btn")
                                        .h(26.0)
                                        .px(10.0)
                                        .center()
                                        .radius(6.0)
                                        .fill(c_accent_pill())
                                        .hover(c_hover())
                                        .on_press(|s: &mut AppState| s.start_collab_host())
                                        .child(text("Host LAN").font(ui_style(11.2, 650.0, false, false)).color(c_accent_text())),
                                )
                                .child(
                                    el()
                                        .key("collab-join-btn")
                                        .h(26.0)
                                        .px(10.0)
                                        .center()
                                        .radius(6.0)
                                        .fill(c_canvas_bg())
                                        .border(1.0, c_border())
                                        .hover(c_hover())
                                        .on_press(|s: &mut AppState| s.join_collab_room())
                                        .child(text("Join Room").font(ui_style(11.2, 600.0, false, false)).color(c_text_primary())),
                                )
                                .child(
                                    el()
                                        .key("collab-invite-btn")
                                        .h(26.0)
                                        .px(10.0)
                                        .center()
                                        .radius(6.0)
                                        .fill(c_canvas_bg())
                                        .border(1.0, c_border())
                                        .hover(c_hover())
                                        .on_press(|s: &mut AppState| s.copy_collab_invite())
                                        .child(text("Copy Invite").font(ui_style(11.2, 600.0, false, false)).color(c_text_primary())),
                                )
                                .child(
                                    el()
                                        .key("collab-stop-btn")
                                        .h(26.0)
                                        .px(10.0)
                                        .center()
                                        .radius(6.0)
                                        .fill(c_canvas_bg())
                                        .border(1.0, c_border())
                                        .hover(c_hover())
                                        .on_press(|s: &mut AppState| s.stop_collab())
                                        .child(text("Stop").font(ui_style(11.2, 600.0, false, false)).color(c_text_secondary())),
                                ),
                        ),
                )
                .child(
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(6.0)
                        .radius(10.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .child(
                            text(format!("Current Location: {active_label}"))
                                .font(ui_style(13.5, 650.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            text(dir_str)
                                .font(ui_style(11.6, 400.0, false, true))
                                .color(c_text_muted()),
                        ),
                )
                .child(
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(8.0)
                        .radius(10.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .child(
                            text("Shared Folder Name")
                                .font(ui_style(13.0, 650.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            text("Subfolder created inside the cloud drive you pick (defaults to Omabinder).")
                                .font(ui_style(11.6, 400.0, false, false))
                                .color(c_text_muted()),
                        )
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(
                                    row()
                                        .w(240.0)
                                        .h(32.0)
                                        .px(10.0)
                                        .items_center()
                                        .radius(7.0)
                                        .fill(c_canvas_bg())
                                        .border(1.0, c_border())
                                        .child(
                                            text_input(&s.sync_subfolder_edit, ui_style(12.4, 450.0, false, false))
                                                .key("bs-sync-subfolder-input")
                                                .single_line()
                                                .w_full()
                                                .color(c_text_primary())
                                                .placeholder(crate::sync::DEFAULT_SUBFOLDER, c_text_muted())
                                                .label("Shared folder name")
                                                .on_edit(|s: &mut AppState| &mut s.sync_subfolder_edit)
                                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.save_sync_subfolder()),
                                        ),
                                )
                                .child(
                                    bs_action_btn("bs-sync-subfolder-save", "Save", false)
                                        .on_press(|s: &mut AppState| s.save_sync_subfolder()),
                                ),
                        ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(bs_action_btn("bs-sync-choose", "Choose Folder…", true).on_press(|s: &mut AppState| s.choose_sync_folder_dialog()))
                        .child(bs_action_btn("bs-sync-now", "Sync Now", false).on_press(|s: &mut AppState| s.sync_now()))
                        .child(bs_action_btn("bs-sync-open", "Show Folder", false).on_press(|s: &mut AppState| s.open_sync_folder()))
                        .child(bs_action_btn("bs-sync-local", "Local Only", false).on_press(|s: &mut AppState| s.set_sync_folder(None))),
                )
        }
        BackstageSection::Options => {
            let mut skins = row().gap(8.0);
            for skin in ThemeSkin::available() {
                let active = s.theme_skin == skin;
                skins = skins.child(
                    row()
                        .key(format!("bs-skin-{}", skin.label()))
                        .h(38.0)
                        .px(14.0)
                        .gap(8.0)
                        .items_center()
                        .radius(8.0)
                        .fill(if active { c_accent_pill() } else { c_ribbon_bg() })
                        .border(if active { 2.0 } else { 1.0 }, if active { c_accent() } else { c_border() })
                        .hover(c_accent_pill())
                        .on_press(move |s: &mut AppState| s.set_theme_skin(skin))
                        .child(el().size(14.0, 14.0).radius(7.0).fill(Color::srgb(skin.swatch())))
                        .child(
                            text(skin.label())
                                .font(ui_style(12.2, if active { 650.0 } else { 500.0 }, false, false))
                                .color(c_text_primary()),
                        ),
                );
            }
            col()
                .w_full()
                .gap(16.0)
                .child(
                    text("Options & Theme")
                        .font(ui_style(22.0, 700.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(text("Theme Skin").font(ui_style(12.6, 650.0, false, false)).color(c_text_secondary()))
                        .child(skins),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(text("Ribbon Mode").font(ui_style(12.6, 650.0, false, false)).color(c_text_secondary()))
                        .child(
                            row()
                                .gap(8.0)
                                .child(bs_action_btn("bs-rm-full", "Full Ribbon", s.ribbon_mode == RibbonMode::Full).on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Full)))
                                .child(bs_action_btn("bs-rm-icons", "Icons Only", s.ribbon_mode == RibbonMode::Icons).on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Icons)))
                                .child(bs_action_btn("bs-rm-hide", "Hidden", s.ribbon_mode == RibbonMode::Hidden).on_press(|s: &mut AppState| s.set_ribbon_mode(RibbonMode::Hidden)))
                                .child(bs_action_btn("bs-rm-cust", "Customize Ribbon…", false).on_press(|s: &mut AppState| {
                                    s.close_backstage();
                                    s.open_customize_modal(CustomizePane::Ribbon);
                                })),
                        ),
                )
                .child({
                    use crate::updater::{CURRENT_VERSION, UpdateStatus};
                    let (status_text, can_install, busy) = match &s.update_status {
                        UpdateStatus::Idle => (format!("Current version: v{CURRENT_VERSION}"), false, false),
                        UpdateStatus::Checking => ("Checking GitHub Releases…".into(), false, true),
                        UpdateStatus::UpToDate => (format!("Omabinder v{CURRENT_VERSION} is up to date."), false, false),
                        UpdateStatus::Available(info) => (format!("Update available: v{} (current: v{CURRENT_VERSION})", info.version), true, false),
                        UpdateStatus::Downloading(ver) => (format!("Downloading and verifying v{ver}…"), false, true),
                        UpdateStatus::Installed(ver) => (format!("Updated to v{ver}. Restart Omabinder to use the new version."), false, false),
                        UpdateStatus::Error(err) => (err.clone(), false, false),
                    };
                    let mut actions = row().gap(8.0);
                    actions = actions.child(
                        bs_action_btn("bs-check-updates", if busy { "Checking…" } else { "Check for Updates" }, false)
                            .on_press(|s: &mut AppState| s.check_for_updates()),
                    );
                    if can_install {
                        actions = actions.child(
                            bs_action_btn("bs-install-update", "Download & Install", true)
                                .on_press(|s: &mut AppState| s.install_available_update()),
                        );
                    }
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(8.0)
                        .radius(10.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .child(
                            text("Updates")
                                .font(ui_style(13.0, 650.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(
                            text(status_text)
                                .font(ui_style(11.6, 400.0, false, false))
                                .color(c_text_muted()),
                        )
                        .child(actions)
                })
                .child({
                    let mut agent_row = row().gap(8.0);
                    if s.ai_agents.is_empty() {
                        agent_row = agent_row.child(
                            text("No CLI AI agents detected on PATH (checked: claude, codex, gemini, aider, opencode, llm, ollama).")
                                .font(ui_style(11.4, 400.0, false, false))
                                .color(c_text_muted()),
                        );
                    } else {
                        for agent in &s.ai_agents {
                            let bin = agent.binary.clone();
                            let active = s.ai_selected_agent.as_deref() == Some(bin.as_str())
                                || (s.ai_selected_agent.is_none()
                                    && s.ai_agents.first().is_some_and(|a| a.binary == bin));
                            agent_row = agent_row.child(
                                el()
                                    .key(format!("ai-agent-{}", agent.id))
                                    .h(28.0)
                                    .px(10.0)
                                    .center()
                                    .radius(6.0)
                                    .fill(if active { c_accent_pill() } else { c_canvas_bg() })
                                    .border(1.0, if active { c_accent() } else { c_border() })
                                    .hover(c_accent_pill())
                                    .on_press(move |s: &mut AppState| s.ai_selected_agent = Some(bin.clone()))
                                    .child(
                                        text(agent.label.clone())
                                            .font(ui_style(11.5, if active { 650.0 } else { 500.0 }, false, false))
                                            .color(if active { c_accent_text() } else { c_text_primary() }),
                                    ),
                            );
                        }
                    }
                    let mut card = col()
                        .w_full()
                        .padding(16.0)
                        .gap(8.0)
                        .radius(10.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_border())
                        .child(
                            text("AI Agents & Skills")
                                .font(ui_style(13.0, 650.0, false, false))
                                .color(c_text_primary()),
                        )
                        .child(agent_row)
                        .child(
                            row()
                                .gap(8.0)
                                .child(bs_action_btn("bs-ai-refresh", "Refresh Agents", false).on_press(|s: &mut AppState| s.ai_refresh_agents()))
                                .child(bs_action_btn("bs-ai-skill", "Install Skill (SKILL.md)", true).on_press(|s: &mut AppState| s.ai_install_skill())),
                        )
                        .child(
                            row()
                                .w_full()
                                .gap(8.0)
                                .items_center()
                                .child(
                                    row()
                                        .grow(1.0)
                                        .h(32.0)
                                        .px(10.0)
                                        .items_center()
                                        .radius(7.0)
                                        .fill(c_canvas_bg())
                                        .border(1.0, c_border())
                                        .child(
                                            text_input(&s.ai_prompt_edit, ui_style(12.2, 400.0, false, false))
                                                .key("bs-ai-prompt-input")
                                                .single_line()
                                                .w_full()
                                                .color(c_text_primary())
                                                .placeholder("Ask the selected agent about the active item…", c_text_muted())
                                                .label("AI prompt")
                                                .on_edit(|s: &mut AppState| &mut s.ai_prompt_edit)
                                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.ai_run_prompt()),
                                        ),
                                )
                                .child(bs_action_btn("bs-ai-run", "Ask AI", false).on_press(|s: &mut AppState| s.ai_run_prompt())),
                        );
                    if !s.ai_last_response.is_empty() {
                        card = card.child(
                            text(s.ai_last_response.clone())
                                .font(ui_style(11.4, 400.0, false, false))
                                .color(c_text_primary()),
                        );
                    }
                    card
                })
        }
    };

    row()
        .key("backstage-view")
        .w_full()
        .h_full()
        .fill(c_canvas_bg())
        .child(rail)
        .child(
            col()
                .grow(1.0)
                .h_full()
                .padding(32.0)
                .scroll(ScrollSpec::default())
                .child(content),
        )
}

fn bs_action_btn(key: &'static str, label: &'static str, primary: bool) -> El {
    el()
        .key(key)
        .h(32.0)
        .px(14.0)
        .center()
        .radius(7.0)
        .fill(if primary { c_accent() } else { c_ribbon_bg() })
        .border(1.0, if primary { c_accent() } else { c_ribbon_divider() })
        .hover(if primary { c_accent_dark() } else { c_accent_pill() })
        .child(
            text(label)
                .font(ui_style(12.0, 600.0, false, false))
                .color(if primary { Color::srgb(0xFFFFFF) } else { c_text_primary() }),
        )
}

fn bs_card(key: &'static str, ic: &'static rune::Icon, title: &'static str, subtitle: &'static str) -> El {
    row()
        .key(key)
        .w(280.0)
        .h(72.0)
        .px(16.0)
        .gap(12.0)
        .items_center()
        .radius(10.0)
        .fill(c_ribbon_bg())
        .border(1.0, c_border())
        .hover(c_accent_pill())
        .child(icon(ic, 22.0).color(c_accent()))
        .child(
            col()
                .gap(2.0)
                .child(
                    text(title)
                        .font(ui_style(13.0, 650.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    text(subtitle)
                        .font(ui_style(10.8, 400.0, false, false))
                        .color(c_text_muted()),
                ),
        )
}

// ── In-Grid Find Panel (Ctrl+F) ───────────────────────────────────────────────

fn find_panel_bar(s: &AppState) -> El {
    let hits = s.current_find_hits();
    let count_lbl = if s.find_query.text.trim().is_empty() {
        "Supports \"phrase\", AND, OR, col:val".to_string()
    } else if hits.is_empty() {
        "No matches".to_string()
    } else {
        format!("{} / {}", (s.find_match_idx.min(hits.len() - 1)) + 1, hits.len())
    };

    row()
        .key("find-panel")
        .w_full()
        .h(34.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_ribbon_divider())
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(icon(&icons::SEARCH, 13.0).color(c_accent()))
                .child(
                    row()
                        .w(270.0)
                        .h(24.0)
                        .px(8.0)
                        .items_center()
                        .radius(5.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_accent())
                        .child(
                            text_input(&s.find_query, ui_style(11.6, 400.0, false, false))
                                .key("find-input")
                                .single_line()
                                .grow(1.0)
                                .color(c_text_primary())
                                .placeholder("Find in sheet (e.g. city:lisbon OR 500)", c_text_muted())
                                .label("Find in sheet")
                                .on_edit(|s: &mut AppState| &mut s.find_query)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.find_step(1)),
                        ),
                )
                .child(
                    text(count_lbl)
                        .font(ui_style(11.0, 500.0, false, true))
                        .color(if hits.is_empty() && !s.find_query.text.trim().is_empty() {
                            c_error_text()
                        } else {
                            c_text_muted()
                        }),
                ),
        )
        .child(
            row()
                .gap(5.0)
                .items_center()
                .child(
                    el()
                        .key("find-prev")
                        .size(22.0, 22.0)
                        .center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .hover(c_hover())
                        .label("Previous match")
                        .on_press(|s: &mut AppState| s.find_step(-1))
                        .child(icon(&icons::CHEVRON_UP, 11.0).color(c_text_secondary())),
                )
                .child(
                    el()
                        .key("find-next")
                        .size(22.0, 22.0)
                        .center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .hover(c_hover())
                        .label("Next match")
                        .on_press(|s: &mut AppState| s.find_step(1))
                        .child(icon(&icons::CHEVRON_DOWN, 11.0).color(c_text_secondary())),
                )
                .child(
                    el()
                        .key("find-filter-mode")
                        .h(22.0)
                        .px(8.0)
                        .center()
                        .radius(4.0)
                        .fill(if s.find_filter_mode { c_accent_pill() } else { c_canvas_bg() })
                        .border(1.0, if s.find_filter_mode { c_accent() } else { c_ribbon_divider() })
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| {
                            s.find_filter_mode = !s.find_filter_mode;
                            s.find_match_idx = 0;
                        })
                        .child(
                            text("Filter Rows")
                                .font(ui_style(10.8, 550.0, false, false))
                                .color(if s.find_filter_mode { c_accent_text() } else { c_text_secondary() }),
                        ),
                )
                .child(
                    el()
                        .key("find-close")
                        .size(22.0, 22.0)
                        .center()
                        .radius(4.0)
                        .hover(c_hover())
                        .label("Close find panel")
                        .on_press(|s: &mut AppState| s.close_find_panel())
                        .child(icon(&icons::CLOSE, 11.0).color(c_text_muted())),
                ),
        )
}

// ── Pinned Summary Footer Row ─────────────────────────────────────────────────

fn summary_footer_bar(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let vis_cols = sheet.visible_cols();
    let last = sheet.last_data_row();
    let data_rows: Vec<usize> = (1..=last)
        .filter(|&r| {
            (!s.filter_enabled || sheet.row_passes_filters(r, &s.column_filters, &s.filter_text))
                && (!s.find_filter_mode || sheet.row_matches_find(r, &s.find_query.text, &vis_cols))
        })
        .collect();
    let z = s.zoom;
    let row_hdr_w = ROW_HDR_W * z;

    let mut r_el = row()
        .key("summary-footer")
        .w_full()
        .h(28.0)
        .fill(c_ribbon_bg())
        .border_sides([1.5, 0.0, 0.0, 0.0], c_accent())
        .child(
            el()
                .w(row_hdr_w)
                .h(28.0)
                .center()
                .border_sides([0.0, 1.0, 0.0, 0.0], c_grid_line())
                .child(text("Σ").font(ui_style(12.0, 700.0, false, false)).color(c_accent())),
        );

    for &c in &vis_cols {
        let w = sheet.col_width(c) * z;
        let kind = sheet.col_summaries.get(&c).copied().unwrap_or(SummaryKind::None);
        let label = sheet.format_summary_cell(c, kind, &data_rows);
        r_el = r_el.child(
            row()
                .key(format!("sum-cell-{c}"))
                .w(w)
                .h(28.0)
                .px(8.0 * z)
                .items_center()
                .justify_end()
                .border_sides([0.0, 1.0, 0.0, 0.0], c_grid_line())
                .hover(c_accent_pill())
                .on_press(move |s: &mut AppState| s.open_summary_menu(c))
                .child(
                    text(if label.is_empty() { "▾".to_string() } else { label })
                        .font(ui_style(11.0 * z, if kind != SummaryKind::None { 650.0 } else { 400.0 }, false, true))
                        .color(if kind != SummaryKind::None { c_accent_text() } else { c_text_muted() })
                        .truncate(),
                ),
        );
    }

    r_el
}

// ── Conditional Formatting Popover ────────────────────────────────────────────

fn cond_format_popover(s: &AppState) -> El {
    let col = s.active.col;
    let col_ltr = col_to_letters(col);
    let sheet = s.workbook.active();
    let rules: Vec<_> = sheet.cond_formats.clone();

    let mut m = menu_card("cond-fmt-menu", 280.0)
        .on_press(|_s: &mut AppState| {})
        .child(
            el().px(10.0).py(4.0).child(
                text(format!("Conditional Formatting · Col {col_ltr}"))
                    .font(ui_style(11.0, 650.0, false, false))
                    .color(c_text_primary()),
            ),
        )
        .child(el().w_full().h(1.0).my(2.0).fill(c_border()))
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(4.0)
                .gap(5.0)
                .child(
                    bs_small_chip("cf-bar-sage", "Data Bar").on_press(|s: &mut AppState| {
                        s.add_cond_rule(CondFormatKind::DataBar { color: 0x236B42 }, None, None);
                    }),
                )
                .child(
                    bs_small_chip("cf-bar-blue", "Blue Bar").on_press(|s: &mut AppState| {
                        s.add_cond_rule(CondFormatKind::DataBar { color: 0x2563EB }, None, None);
                    }),
                )
                .child(
                    bs_small_chip("cf-icons", "Icon Set").on_press(|s: &mut AppState| {
                        s.add_cond_rule(CondFormatKind::IconSet, None, None);
                    }),
                ),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(3.0)
                .gap(5.0)
                .child(
                    bs_small_chip("cf-scale", "Color Scale").on_press(|s: &mut AppState| {
                        s.add_cond_rule(
                            CondFormatKind::ColorScale {
                                min_color: 0xFBE4E4,
                                mid_color: 0xFDF1C2,
                                max_color: 0xD9F0DC,
                            },
                            None,
                            None,
                        );
                    }),
                )
                .child(
                    bs_small_chip("cf-dup", "Duplicates").on_press(|s: &mut AppState| {
                        s.add_cond_rule(CondFormatKind::Duplicates, Some(0xFDF1C2), Some(0x7C4A03));
                    }),
                )
                .child(
                    bs_small_chip("cf-top3", "Top 3").on_press(|s: &mut AppState| {
                        s.add_cond_rule(CondFormatKind::TopN(3), Some(0xD9F0DC), Some(0x1B5E34));
                    }),
                ),
        )
        .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(3.0)
                .gap(5.0)
                .items_center()
                .child(
                    row()
                        .grow(1.0)
                        .h(24.0)
                        .px(6.0)
                        .items_center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .child(
                            text_input(&s.cond_threshold_edit, ui_style(11.2, 400.0, false, true))
                                .key("cf-thr-input")
                                .single_line()
                                .grow(1.0)
                                .color(c_text_primary())
                                .placeholder("Number…", c_text_muted())
                                .on_edit(|s: &mut AppState| &mut s.cond_threshold_edit),
                        ),
                )
                .child(bs_small_chip("cf-gt", "> Val").on_press(|s: &mut AppState| s.add_cond_threshold_rule(true)))
                .child(bs_small_chip("cf-lt", "< Val").on_press(|s: &mut AppState| s.add_cond_threshold_rule(false))),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(3.0)
                .gap(5.0)
                .items_center()
                .child(
                    row()
                        .grow(1.0)
                        .h(24.0)
                        .px(6.0)
                        .items_center()
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_ribbon_divider())
                        .child(
                            text_input(&s.cond_text_edit, ui_style(11.2, 400.0, false, false))
                                .key("cf-txt-input")
                                .single_line()
                                .grow(1.0)
                                .color(c_text_primary())
                                .placeholder("Contains text…", c_text_muted())
                                .on_edit(|s: &mut AppState| &mut s.cond_text_edit),
                        ),
                )
                .child(bs_small_chip("cf-contains", "Match").on_press(|s: &mut AppState| s.add_cond_contains_rule())),
        );

    if !rules.is_empty() {
        m = m.child(el().w_full().h(1.0).my(3.0).fill(c_border())).child(
            row()
                .w_full()
                .px(10.0)
                .py(2.0)
                .justify_between()
                .items_center()
                .child(
                    text(format!("Active Rules ({})", rules.len()))
                        .font(ui_style(10.4, 600.0, false, false))
                        .color(c_text_muted()),
                )
                .child(
                    el()
                        .key("cf-clear-all")
                        .px(4.0)
                        .radius(3.0)
                        .hover(c_hover())
                        .on_press(|s: &mut AppState| s.clear_cond_rules())
                        .child(text("Clear All").font(ui_style(10.2, 600.0, false, false)).color(c_error_text())),
                ),
        );
        for rule in rules {
            let rid = rule.id;
            let label = format!(
                "{}: {}",
                col_to_letters(rule.col),
                crate::page_setup::cond_kind_label(&rule.kind)
            );
            m = m.child(
                row()
                    .key(format!("cf-rule-{rid}"))
                    .w_full()
                    .h(22.0)
                    .px(10.0)
                    .items_center()
                    .justify_between()
                    .child(
                        text(label)
                            .font(ui_style(10.8, 450.0, false, false))
                            .color(c_text_primary())
                            .truncate(),
                    )
                    .child(
                        el()
                            .size(18.0, 18.0)
                            .center()
                            .radius(3.0)
                            .hover(c_hover())
                            .on_press(move |s: &mut AppState| s.remove_cond_rule(rid))
                            .child(icon(&icons::CLOSE, 10.0).color(c_text_muted())),
                    ),
            );
        }
    }

    m
}

// ── Column Chooser Popover ────────────────────────────────────────────────────

fn column_chooser_popover(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let mut list = col().w_full().gap(1.0);
    for c in 0..sheet.col_count {
        let hidden = sheet.hidden_cols.contains(&c);
        let h = sheet.display_text(CellPos::new(c, 0));
        let lbl = if h.trim().is_empty() {
            col_to_letters(c)
        } else {
            format!("{} · {}", col_to_letters(c), h.trim())
        };
        list = list.child(
            row()
                .key(format!("col-vis-{c}"))
                .w_full()
                .h(25.0)
                .px(8.0)
                .gap(8.0)
                .items_center()
                .radius(5.0)
                .hover(c_hover())
                .on_press(move |s: &mut AppState| s.toggle_col_hidden(c))
                .child(
                    el()
                        .size(14.0, 14.0)
                        .center()
                        .radius(3.0)
                        .fill(if !hidden { c_accent() } else { c_canvas_bg() })
                        .border(1.0, if !hidden { c_accent() } else { c_ribbon_divider() })
                        .child(if !hidden {
                            icon(&icons::CHECK, 10.0).color(Color::srgb(0xFFFFFF))
                        } else {
                            el().size(1.0, 1.0)
                        }),
                )
                .child(
                    text(lbl)
                        .font(ui_style(11.3, if !hidden { 500.0 } else { 400.0 }, false, false))
                        .color(if !hidden { c_text_primary() } else { c_text_muted() })
                        .truncate(),
                ),
        );
    }

    menu_card("column-chooser-menu", 236.0)
        .on_press(|_s: &mut AppState| {})
        .child(
            row()
                .w_full()
                .px(10.0)
                .py(4.0)
                .justify_between()
                .items_center()
                .child(
                    text("Column Chooser")
                        .font(ui_style(11.0, 650.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    text(format!("{}/{}", sheet.visible_cols().len(), sheet.col_count))
                        .font(ui_style(10.4, 500.0, false, true))
                        .color(c_text_muted()),
                ),
        )
        .child(el().w_full().h(1.0).my(2.0).fill(c_border()))
        .child(if sheet.col_count <= 14 {
            list.w_full()
        } else {
            el().w_full().h(260.0).child(list.scroll(ScrollSpec::default()).w_full().h_full())
        })
        .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(2.0)
                .gap(6.0)
                .child(bs_small_chip("col-show-all", "Show All").on_press(|s: &mut AppState| s.show_all_cols()))
                .child(bs_small_chip("col-hide-empty", "Hide Empty").on_press(|s: &mut AppState| s.hide_empty_cols())),
        )
}

// ── Summary Footer Picker Popover ─────────────────────────────────────────────

fn summary_menu_popover(s: &AppState) -> El {
    let col = s.summary_menu_col;
    let cur = s.workbook.active().col_summaries.get(&col).copied().unwrap_or(SummaryKind::None);
    let mut m = menu_card("summary-menu", 162.0)
        .on_press(|_s: &mut AppState| {})
        .child(
            el().px(10.0).py(4.0).child(
                text(format!("Col {} Summary", col_to_letters(col)))
                    .font(ui_style(10.6, 600.0, false, false))
                    .color(c_text_muted()),
            ),
        );
    for &kind in SummaryKind::ALL {
        let active = kind == cur;
        m = m.child(
            menu_item_owned(format!("sum-opt-{}", kind.label()), kind.label().to_string(), active)
                .on_press(move |s: &mut AppState| s.set_col_summary(col, kind)),
        );
    }
    m
}

// ── Excel Page Setup & Scaling Popover ────────────────────────────────────────

fn page_setup_popover(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let setup = &sheet.page_setup;
    let (vis_cols, vis_rows_vec) = s.effective_print_bounds();
    let vis_rows = vis_rows_vec.len() + usize::from(s.show_summary_footer);
    let layout = sheet.page_layout(&vis_cols, vis_rows);
    let area_lbl = setup.print_area_a1().unwrap_or_else(|| "Entire sheet".into());

    let is_pct = matches!(setup.scale_mode, PageScaleMode::Percent(_));
    let is_1x1 = matches!(setup.scale_mode, PageScaleMode::FitTo { width_pages: Some(1), height_pages: Some(1) });
    let is_1xauto = matches!(setup.scale_mode, PageScaleMode::FitTo { width_pages: Some(1), height_pages: None });
    let is_fit = matches!(setup.scale_mode, PageScaleMode::FitTo { .. });

    let eff_lbl = format!(
        "Effective scale: {}%  ·  {}×{} pages ({} total)",
        layout.effective_pct(),
        layout.pages_wide,
        layout.pages_tall,
        layout.total_pages()
    );

    menu_card("page-setup-menu", 300.0)
        .on_press(|_s: &mut AppState| {})
        .child(
            row()
                .w_full()
                .px(10.0)
                .py(4.0)
                .justify_between()
                .items_center()
                .child(
                    text("Page Setup & Scaling")
                        .font(ui_style(11.4, 700.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    text(setup.scale_mode.short_label())
                        .font(ui_style(10.8, 650.0, false, true))
                        .color(c_accent()),
                ),
        )
        .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
        // Scaling quick presets
        .child(
            el().px(10.0).py(2.0).child(
                text("Scaling Presets")
                    .font(ui_style(10.2, 600.0, false, false))
                    .color(c_text_muted()),
            ),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(3.0)
                .gap(5.0)
                .child(
                    bs_pill_chip("ps-1x1", "1 Page", is_1x1)
                        .on_press(|s: &mut AppState| s.set_page_fit(Some(1), Some(1))),
                )
                .child(
                    bs_pill_chip("ps-1xauto", "1 × Auto", is_1xauto)
                        .on_press(|s: &mut AppState| s.set_page_fit(Some(1), None)),
                )
                .child(
                    bs_pill_chip("ps-1xx", "1 × X", matches!(setup.scale_mode, PageScaleMode::FitTo { width_pages: Some(1), height_pages: Some(h) } if h > 1))
                        .on_press(|s: &mut AppState| {
                            let h = s.page_fit_h.max(2);
                            s.set_page_fit(Some(1), Some(h));
                        }),
                )
                .child(
                    bs_pill_chip("ps-100", "100%", matches!(setup.scale_mode, PageScaleMode::Percent(100)))
                        .on_press(|s: &mut AppState| s.set_page_scale_pct(100)),
                ),
        )
        // Custom Fit To X × Y pages (e.g. 1 × X, X × 7)
        .child(
            row()
                .w_full()
                .px(10.0)
                .py(4.0)
                .gap(6.0)
                .items_center()
                .justify_between()
                .child(
                    text("Fit to:")
                        .font(ui_style(11.0, if is_fit { 650.0 } else { 450.0 }, false, false))
                        .color(if is_fit { c_accent_text() } else { c_text_primary() }),
                )
                .child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .child(ps_step_btn("ps-w-dec", "−").on_press(|s: &mut AppState| s.adjust_page_fit_w(-1)))
                        .child(
                            text(format!("{}", s.page_fit_w))
                                .font(ui_style(11.4, 650.0, false, true))
                                .color(c_text_primary()),
                        )
                        .child(ps_step_btn("ps-w-inc", "+").on_press(|s: &mut AppState| s.adjust_page_fit_w(1)))
                        .child(text("wide  ×").font(ui_style(10.4, 500.0, false, false)).color(c_text_muted()))
                        .child(ps_step_btn("ps-h-dec", "−").on_press(|s: &mut AppState| s.adjust_page_fit_h(-1)))
                        .child(
                            text(format!("{}", s.page_fit_h))
                                .font(ui_style(11.4, 650.0, false, true))
                                .color(c_text_primary()),
                        )
                        .child(ps_step_btn("ps-h-inc", "+").on_press(|s: &mut AppState| s.adjust_page_fit_h(1)))
                        .child(text("tall").font(ui_style(10.4, 500.0, false, false)).color(c_text_muted())),
                ),
        )
        // Custom Scale %
        .child(
            row()
                .w_full()
                .px(10.0)
                .py(4.0)
                .gap(6.0)
                .items_center()
                .justify_between()
                .child(
                    text("Scale %:")
                        .font(ui_style(11.0, if is_pct { 650.0 } else { 450.0 }, false, false))
                        .color(if is_pct { c_accent_text() } else { c_text_primary() }),
                )
                .child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .child(ps_step_btn("ps-pct-dec", "−").on_press(|s: &mut AppState| s.adjust_page_scale_pct(-5)))
                        .child(
                            text(format!("{}%", layout.effective_pct()))
                                .font(ui_style(11.4, 650.0, false, true))
                                .color(c_text_primary()),
                        )
                        .child(ps_step_btn("ps-pct-inc", "+").on_press(|s: &mut AppState| s.adjust_page_scale_pct(5)))
                        .child(bs_small_chip("ps-50", "50%").on_press(|s: &mut AppState| s.set_page_scale_pct(50)))
                        .child(bs_small_chip("ps-75", "75%").on_press(|s: &mut AppState| s.set_page_scale_pct(75))),
                ),
        )
        // Live feedback pill
        .child(
            el()
                .w_full()
                .px(8.0)
                .py(4.0)
                .child(
                    el()
                        .w_full()
                        .px(8.0)
                        .py(5.0)
                        .radius(5.0)
                        .fill(c_accent_pill())
                        .child(
                            text(eff_lbl)
                                .font(ui_style(10.4, 600.0, false, true))
                                .color(c_accent_text()),
                        ),
                ),
        )
        .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
        // Orientation & Paper
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(2.0)
                .gap(5.0)
                .child(
                    bs_pill_chip("ps-port", "Portrait", setup.orientation == PageOrientation::Portrait)
                        .on_press(|s: &mut AppState| s.set_page_orientation(PageOrientation::Portrait)),
                )
                .child(
                    bs_pill_chip("ps-land", "Landscape", setup.orientation == PageOrientation::Landscape)
                        .on_press(|s: &mut AppState| s.set_page_orientation(PageOrientation::Landscape)),
                ),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(2.0)
                .gap(4.0)
                .child(bs_pill_chip("ps-ltr", "Letter", setup.paper == PaperSize::Letter).on_press(|s: &mut AppState| s.set_page_paper(PaperSize::Letter)))
                .child(bs_pill_chip("ps-lgl", "Legal", setup.paper == PaperSize::Legal).on_press(|s: &mut AppState| s.set_page_paper(PaperSize::Legal)))
                .child(bs_pill_chip("ps-a4", "A4", setup.paper == PaperSize::A4).on_press(|s: &mut AppState| s.set_page_paper(PaperSize::A4)))
                .child(bs_pill_chip("ps-tab", "Tabloid", setup.paper == PaperSize::Tabloid).on_press(|s: &mut AppState| s.set_page_paper(PaperSize::Tabloid))),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(2.0)
                .gap(4.0)
                .child(bs_pill_chip("ps-mn", "Narrow", setup.margins == PageMargins::Narrow).on_press(|s: &mut AppState| s.set_page_margins(PageMargins::Narrow)))
                .child(bs_pill_chip("ps-mm", "Normal", setup.margins == PageMargins::Normal).on_press(|s: &mut AppState| s.set_page_margins(PageMargins::Normal)))
                .child(bs_pill_chip("ps-mw", "Wide", setup.margins == PageMargins::Wide).on_press(|s: &mut AppState| s.set_page_margins(PageMargins::Wide))),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(3.0)
                .gap(5.0)
                .child(bs_pill_chip("ps-grid", "Gridlines", setup.show_gridlines).on_press(|s: &mut AppState| s.toggle_page_gridlines()))
                .child(bs_pill_chip("ps-hdr", "Repeat Hdr", setup.repeat_header_row).on_press(|s: &mut AppState| s.toggle_page_repeat_header()))
                .child(bs_pill_chip("ps-pb", "Breaks", s.show_page_breaks).on_press(|s: &mut AppState| s.toggle_page_breaks())),
        )
        .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
        // Print Area selector
        .child(
            row()
                .w_full()
                .px(10.0)
                .py(3.0)
                .gap(5.0)
                .items_center()
                .justify_between()
                .child(
                    col()
                        .gap(1.0)
                        .child(text("Print Area").font(ui_style(10.2, 600.0, false, false)).color(c_text_muted()))
                        .child(
                            text(area_lbl)
                                .font(ui_style(11.0, 650.0, false, true))
                                .color(if setup.print_area.is_some() { c_accent_text() } else { c_text_primary() }),
                        ),
                )
                .child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .child(
                            bs_pill_chip("ps-set-area", "Set Selection", setup.print_area.is_some())
                                .on_press(|s: &mut AppState| s.set_print_area_from_selection()),
                        )
                        .child(
                            bs_small_chip("ps-clr-area", "Clear")
                                .on_press(|s: &mut AppState| s.clear_print_area()),
                        ),
                ),
        )
        .child(el().w_full().h(1.0).my(3.0).fill(c_border()))
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(2.0)
                .gap(6.0)
                .child(
                    el()
                        .key("ps-open-preview")
                        .grow(1.0)
                        .h(26.0)
                        .center()
                        .radius(5.0)
                        .fill(c_accent())
                        .hover(c_accent_dark())
                        .on_press(|s: &mut AppState| s.open_print_preview())
                        .child(text("Print Preview").font(ui_style(11.0, 650.0, false, false)).color(Color::srgb(0xFFFFFF))),
                )
                .child(
                    el()
                        .key("ps-export-html")
                        .grow(1.0)
                        .h(26.0)
                        .center()
                        .radius(5.0)
                        .fill(c_ribbon_bg())
                        .border(1.0, c_ribbon_divider())
                        .hover(c_accent_pill())
                        .on_press(|s: &mut AppState| s.export_print_html())
                        .child(text("Export HTML").font(ui_style(11.0, 600.0, false, false)).color(c_text_primary())),
                ),
        )
}

fn bs_small_chip(key: &'static str, label: &'static str) -> El {
    el()
        .key(key)
        .h(22.0)
        .px(7.0)
        .center()
        .radius(4.0)
        .fill(c_ribbon_bg())
        .border(1.0, c_ribbon_divider())
        .hover(c_accent_pill())
        .child(text(label).font(ui_style(10.4, 550.0, false, false)).color(c_text_primary()))
}

fn bs_pill_chip(key: &'static str, label: &'static str, active: bool) -> El {
    el()
        .key(key)
        .h(22.0)
        .px(7.0)
        .center()
        .radius(4.0)
        .fill(if active { c_accent_pill() } else { c_ribbon_bg() })
        .border(1.0, if active { c_accent() } else { c_ribbon_divider() })
        .hover(c_accent_pill())
        .child(
            text(label)
                .font(ui_style(10.4, if active { 650.0 } else { 500.0 }, false, false))
                .color(if active { c_accent_text() } else { c_text_primary() }),
        )
}

fn ps_step_btn(key: &'static str, label: &'static str) -> El {
    el()
        .key(key)
        .size(20.0, 20.0)
        .center()
        .radius(4.0)
        .fill(c_ribbon_bg())
        .border(1.0, c_ribbon_divider())
        .hover(c_accent_pill())
        .child(text(label).font(ui_style(12.0, 700.0, false, false)).color(c_text_primary()))
}

// ── Full-Pane Scaled Print Preview ────────────────────────────────────────────

fn print_preview_overlay(s: &AppState) -> El {
    let sheet = s.workbook.active();
    let (vis_cols, vis_rows) = s.effective_print_bounds();
    let data_rows: Vec<usize> = vis_rows.iter().copied().filter(|&r| r > 0).collect();
    let cond_map = sheet.eval_cond_formats(&data_rows);
    let setup = &sheet.page_setup;
    let area_tag = setup
        .print_area_a1()
        .map(|a| format!(" · Area {a}"))
        .unwrap_or_default();
    let layout = sheet.page_layout(&vis_cols, vis_rows.len() + usize::from(s.show_summary_footer));
    let total_pages = layout.total_pages();
    let p_idx = s.preview_page_idx.min(total_pages.saturating_sub(1));
    let cols_per_row_page = layout.col_slices.len().max(1);
    let rp = p_idx / cols_per_row_page;
    let cp = p_idx % cols_per_row_page;
    let (rs, re) = layout.row_slices.get(rp).copied().unwrap_or((0, vis_rows.len()));
    let (cs, ce) = layout.col_slices.get(cp).copied().unwrap_or((0, vis_cols.len()));
    let slice_cols = &vis_cols[cs.min(vis_cols.len())..ce.min(vis_cols.len())];
    let slice_rows = &vis_rows[rs.min(vis_rows.len())..re.min(vis_rows.len())];

    let toolbar = row()
        .key("preview-toolbar")
        .w_full()
        .h(46.0)
        .px(14.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    row()
                        .key("preview-close")
                        .h(28.0)
                        .px(10.0)
                        .gap(5.0)
                        .items_center()
                        .radius(6.0)
                        .fill(c_chrome_hover())
                        .hover(c_accent_dark())
                        .on_press(|s: &mut AppState| s.close_print_preview())
                        .child(icon(&icons::CHEVRON_LEFT, 12.0).color(Color::srgb(0xFFFFFF)))
                        .child(text("Back to Sheet").font(ui_style(11.6, 600.0, false, false)).color(Color::srgb(0xFFFFFF))),
                )
                .child(
                    text(format!("{} · {} ({}%){area_tag}", sheet.title, setup.scale_mode.short_label(), layout.effective_pct()))
                        .font(ui_style(12.2, 600.0, false, false))
                        .color(Color::srgb(0xFFFFFF)),
                )
                .child(
                    row()
                        .gap(4.0)
                        .items_center()
                        .child(
                            el()
                                .key("preview-zoom-out")
                                .h(24.0)
                                .px(7.0)
                                .center()
                                .radius(5.0)
                                .fill(c_chrome_hover())
                                .on_press(|s: &mut AppState| s.preview_zoom = (s.preview_zoom - 0.1).max(0.5))
                                .child(text("−").font(ui_style(12.0, 700.0, false, false)).color(Color::srgb(0xFFFFFF))),
                        )
                        .child(
                            text(format!("{:.0}%", s.preview_zoom * 100.0))
                                .font(ui_style(11.0, 600.0, false, true))
                                .color(Color::srgb(0xFFFFFF)),
                        )
                        .child(
                            el()
                                .key("preview-zoom-in")
                                .h(24.0)
                                .px(7.0)
                                .center()
                                .radius(5.0)
                                .fill(c_chrome_hover())
                                .on_press(|s: &mut AppState| s.preview_zoom = (s.preview_zoom + 0.1).min(2.0))
                                .child(text("+").font(ui_style(12.0, 700.0, false, false)).color(Color::srgb(0xFFFFFF))),
                        ),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(bs_pill_chip("pv-1p", "1 Page", matches!(setup.scale_mode, PageScaleMode::FitTo { width_pages: Some(1), height_pages: Some(1) }))
                    .on_press(|s: &mut AppState| s.set_page_fit(Some(1), Some(1))))
                .child(bs_pill_chip("pv-1xa", "1×Auto", matches!(setup.scale_mode, PageScaleMode::FitTo { width_pages: Some(1), height_pages: None }))
                    .on_press(|s: &mut AppState| s.set_page_fit(Some(1), None)))
                .child(bs_pill_chip("pv-port", "Portrait", setup.orientation == PageOrientation::Portrait)
                    .on_press(|s: &mut AppState| s.set_page_orientation(PageOrientation::Portrait)))
                .child(bs_pill_chip("pv-land", "Landscape", setup.orientation == PageOrientation::Landscape)
                    .on_press(|s: &mut AppState| s.set_page_orientation(PageOrientation::Landscape)))
                .child(bs_small_chip("pv-prev", "Prev").on_press(move |s: &mut AppState| s.preview_step(-1, total_pages)))
                .child(
                    text(format!("{} / {}", p_idx + 1, total_pages))
                        .font(ui_style(11.2, 600.0, false, true))
                        .color(Color::srgb(0xFFFFFF)),
                )
                .child(bs_small_chip("pv-next", "Next").on_press(move |s: &mut AppState| s.preview_step(1, total_pages)))
                .child(
                    el()
                        .key("pv-export-html")
                        .h(26.0)
                        .px(10.0)
                        .center()
                        .radius(5.0)
                        .fill(Color::srgb(0xFFFFFF))
                        .hover(c_accent_pill())
                        .on_press(|s: &mut AppState| s.export_print_html())
                        .child(text("Export HTML").font(ui_style(11.0, 650.0, false, false)).color(c_accent())),
                ),
        );

    // Paper canvas scaled proportionally to fit cleanly inside viewport height
    let aspect = (layout.page_h_pt / layout.page_w_pt).clamp(0.5, 1.8);
    let max_h = 590.0_f32;
    let base_w = if setup.orientation == PageOrientation::Landscape { 780.0 } else { 520.0 };
    let (paper_w, paper_h) = if base_w * aspect > max_h {
        (max_h / aspect, max_h)
    } else {
        (base_w, base_w * aspect)
    };
    let visual_scale = (paper_w / layout.page_w_pt) * 0.75 * layout.effective_scale;
    let margin_pad = (layout.margin_x_pt / layout.page_w_pt * paper_w).clamp(16.0, 56.0);
    let pv_row_h = (22.0 * visual_scale.clamp(0.45, 1.15)).max(13.0);
    let pv_font = (11.0 * visual_scale.clamp(0.45, 1.1)).max(7.0);
    let border_w = if setup.show_gridlines { 0.8 } else { 0.0 };

    let mut table = col().w_full().border(border_w, Color::srgb(0xD7DCD8));
    if setup.repeat_header_row && rs > 0 {
        if let Some(&hr) = vis_rows.first() {
            let mut hrow = row().w_full().h(pv_row_h).fill(Color::srgb(0xF1F3F1));
            for &c in slice_cols {
                let cw = sheet.col_width(c) * visual_scale;
                let txt = sheet.display_text(CellPos::new(c, hr));
                hrow = hrow.child(
                    el()
                        .w(cw)
                        .h(pv_row_h)
                        .px(4.0)
                        .items_center()
                        .border_sides([0.0, border_w, border_w, 0.0], Color::srgb(0xD7DCD8))
                        .child(text(txt).font(ui_style(pv_font, 650.0, false, false)).color(Color::srgb(0x1F2320)).truncate()),
                );
            }
            table = table.child(hrow);
        }
    }

    for &r in slice_rows {
        let mut trow = row().w_full().h(pv_row_h);
        for &c in slice_cols {
            let pos = CellPos::new(c, r);
            let cw = sheet.col_width(c) * visual_scale;
            let st = sheet.get_style(pos);
            let cond = cond_map.get(&pos).copied().unwrap_or_default();
            let bg = cond.bg_color.or(st.fill_color).map(Color::srgb).unwrap_or(Color::srgb(0xFFFFFF));
            let fg = cond.text_color.or(st.text_color).map(Color::srgb).unwrap_or(Color::srgb(0x1F2320));
            let txt = sheet.display_text(pos);
            let mut cell = el()
                .w(cw)
                .h(pv_row_h)
                .px(4.0)
                .items_center()
                .fill(bg)
                .border_sides([0.0, border_w, border_w, 0.0], Color::srgb(0xD7DCD8));
            cell = match sheet.effective_align(pos) {
                HAlign::Right => cell.justify_end(),
                HAlign::Center => cell.justify_center(),
                _ => cell.justify_start(),
            };
            if let Some((frac, bar_hex)) = cond.data_bar {
                let br = ((bar_hex >> 16) & 0xFF) as u8;
                let bg_c = ((bar_hex >> 8) & 0xFF) as u8;
                let bb = (bar_hex & 0xFF) as u8;
                cell = cell.child(
                    el()
                        .w(((cw - 3.0) * frac).max(2.0))
                        .h((pv_row_h - 4.0).max(6.0))
                        .fill(Color::srgba_u8(br, bg_c, bb, 0x3A))
                        .absolute(1.5, 2.0),
                );
            }
            cell = cell.child(
                text(txt)
                    .font(ui_style(pv_font, if st.bold { 650.0 } else { 400.0 }, st.italic, true))
                    .color(fg)
                    .truncate(),
            );
            trow = trow.child(cell);
        }
        table = table.child(trow);
    }

    if s.show_summary_footer && re >= vis_rows.len() {
        let mut frow = row().w_full().h(pv_row_h).fill(Color::srgb(0xEDF4EE)).border_sides([1.5, 0.0, 0.0, 0.0], c_accent());
        for &c in slice_cols {
            let cw = sheet.col_width(c) * visual_scale;
            let kind = sheet.col_summaries.get(&c).copied().unwrap_or(SummaryKind::None);
            let txt = sheet.format_summary_cell(c, kind, &data_rows);
            frow = frow.child(
                el()
                    .w(cw)
                    .h(pv_row_h)
                    .px(4.0)
                    .items_center()
                    .justify_end()
                    .border_sides([0.0, border_w, 0.0, 0.0], Color::srgb(0xD7DCD8))
                    .child(text(txt).font(ui_style(pv_font, 650.0, false, true)).color(c_accent_text()).truncate()),
            );
        }
        table = table.child(frow);
    }

    let paper = col()
        .key("preview-paper")
        .w(paper_w)
        .min_h(paper_h)
        .padding(margin_pad)
        .gap(8.0)
        .fill(Color::srgb(0xFFFFFF))
        .border(1.0, Color::srgb(0xCBD2CE))
        .child(
            row()
                .w_full()
                .justify_between()
                .child(text(&sheet.title).font(ui_style(10.0, 600.0, false, false)).color(Color::srgb(0x6B726D)))
                .child(
                    text(format!(
                        "Page {} of {} · {} ({:.0}%)",
                        p_idx + 1,
                        total_pages,
                        setup.paper.label(),
                        layout.effective_scale * 100.0
                    ))
                    .font(ui_style(9.6, 500.0, false, true))
                    .color(Color::srgb(0x6B726D)),
                ),
        )
        .child(table);

    col()
        .key("print-preview-overlay")
        .w_full()
        .h_full()
        .fill(Color::srgb(0x5A6360))
        .child(toolbar)
        .child(
            col()
                .grow(1.0)
                .w_full()
                .center()
                .padding(20.0)
                .child(paper),
        )
}
