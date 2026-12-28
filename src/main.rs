#![forbid(unsafe_code)]

mod ai;
mod barcode;
mod calendar;
mod calendar_state;
mod canvas;
mod canvas_state;
mod cards;
mod cards_state;
mod collab;
mod crypto;
mod deck;
mod deck_state;
mod datasource;
mod excel;
mod formula;
mod icons;
mod kanban;
mod kanban_state;
mod links;
mod model;
mod note;
mod note_state;
mod numbers;
mod online_templates;
mod page_setup;
mod pdf;
mod platform;
mod qfx;
mod report;
mod report_engine;
mod report_ui;
mod ribbon;
mod samples;
mod spell;
mod state;
mod sync;
mod udm;
mod udm_state;
mod updater;
mod syntax;
mod tray;
mod ui;

use formula::CellPos;
use rune::{AppSpec, Key, KeyEvent, TextEdit, Tx};
use state::{AppState, BackstageSection, PopoverKind, RibbonMode, RibbonTab};
use ribbon::CustomizePane;

fn handle_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let shift = ev.mods.shift;
    if tx.text_focused() {
        if s.show_command_palette {
            match &ev.key {
                Key::Escape => {
                    s.close_command_palette();
                    return true;
                }
                Key::Up => {
                    s.palette_selected = s.palette_selected.saturating_sub(1);
                    return true;
                }
                Key::Down => {
                    let max = s.palette_matches().len().saturating_sub(1);
                    s.palette_selected = (s.palette_selected + 1).min(max);
                    return true;
                }
                Key::Enter => {
                    s.run_palette_selected(tx);
                    return true;
                }
                _ => {}
            }
            return false;
        }
        if s.find_panel_open && !s.editing_cell {
            match &ev.key {
                Key::Escape => {
                    s.close_find_panel();
                    return true;
                }
                Key::Enter => {
                    s.find_step(if shift { -1 } else { 1 });
                    return true;
                }
                _ => {}
            }
        }
        // Excel-style interactive formula point mode: intercept arrows, Esc, Tab, and
        // finalize the active reference token when typing operators or delimiters.
        if s.editing_cell {
            match &ev.key {
                Key::Escape => {
                    s.cancel_formula_edit();
                    return true;
                }
                Key::Tab => {
                    s.commit_formula_edit();
                    s.move_active(if shift { -1 } else { 1 }, 0, false);
                    return true;
                }
                Key::Left if s.can_point_formula_ref() => {
                    s.point_formula_step(-1, 0, shift);
                    tx.focus("formula-input", false);
                    return true;
                }
                Key::Right if s.can_point_formula_ref() => {
                    s.point_formula_step(1, 0, shift);
                    tx.focus("formula-input", false);
                    return true;
                }
                Key::Up if s.can_point_formula_ref() => {
                    s.point_formula_step(0, -1, shift);
                    tx.focus("formula-input", false);
                    return true;
                }
                Key::Down if s.can_point_formula_ref() => {
                    s.point_formula_step(0, 1, shift);
                    tx.focus("formula-input", false);
                    return true;
                }
                Key::Backspace | Key::Delete => {
                    s.clear_formula_point();
                    return false;
                }
                Key::Text(t) => {
                    if s.formula_point_active {
                        let c = t.chars().next();
                        if matches!(
                            c,
                            Some('+' | '-' | '*' | '/' | '^' | '&' | ',' | ';' | '(' | ')' | '<' | '>' | '=' | ':' | ' ')
                        ) {
                            s.clear_formula_point();
                        } else if c.is_some_and(|ch| ch.is_ascii_alphabetic()) {
                            // User started typing a function/text after a ref — let them edit freely
                            s.clear_formula_point();
                        }
                    }
                    return false;
                }
                _ => {}
            }
        }
        return false;
    }

    // Flash cards study mode captures flip/navigation keys.
    if s.active_is_cards() && s.cards.studying {
        match &ev.key {
            Key::Escape => { s.cards_stop_study(); return true; }
            Key::Right | Key::Down => { s.cards_next(); return true; }
            Key::Left | Key::Up => { s.cards_prev(); return true; }
            Key::Enter => { s.cards_flip(); return true; }
            Key::Text(t) if t == " " => { s.cards_flip(); return true; }
            _ => return false,
        }
    }

    // Flash cards edit mode keeps text fields active alongside app-wide shortcuts.
    if s.active_is_cards() && !s.show_backstage && !s.show_report_writer && !s.show_file_new_modal && !s.show_new_folder_modal {
        if ev.mods.cmd {
            match &ev.key {
                Key::Command(c) if *c == 'k' => { s.open_command_palette(tx); return true; }
                Key::Command(c) if *c == 'n' => { s.new_sheet(); return true; }
                Key::Command(c) if *c == 's' => { s.save_now(); return true; }
                _ => {}
            }
        }
        if !matches!(ev.key, Key::Escape) {
            return false;
        }
    }

    // Full-screen presentation mode captures navigation keys.
    if s.active_is_deck() && s.deck.presenting {
        match &ev.key {
            Key::Escape => { s.deck_stop_present(); return true; }
            Key::Right | Key::Down => { s.deck_next_slide(); return true; }
            Key::Left | Key::Up => { s.deck_prev_slide(); return true; }
            Key::Text(t) if t == " " => { s.deck_next_slide(); return true; }
            _ => return false,
        }
    }

    // A presentation handles its own text fields; keep app-wide shortcuts active.
    if s.active_is_deck() && !s.show_backstage && !s.show_report_writer && !s.show_file_new_modal && !s.show_new_folder_modal {
        if ev.mods.cmd {
            match &ev.key {
                Key::Command(c) if *c == 'k' => { s.open_command_palette(tx); return true; }
                Key::Command(c) if *c == 'n' => { s.new_sheet(); return true; }
                Key::Command(c) if *c == 's' => { s.save_now(); return true; }
                _ => {}
            }
        }
        if !matches!(ev.key, Key::Escape) {
            return false;
        }
    }

    // A note handles its own keys; outside its text field, only app-wide shortcuts apply.
    if s.active_is_note() && !s.show_backstage && !s.show_report_writer {
        if s.note.menu != crate::note_state::NoteMenu::None && matches!(ev.key, Key::Escape) {
            s.note.menu = crate::note_state::NoteMenu::None;
            return true;
        }
        if ev.mods.cmd {
            match &ev.key {
                Key::Command(c) if *c == 'k' => { s.open_command_palette(tx); return true; }
                Key::Command(c) if *c == 'n' => { s.new_sheet(); return true; }
                Key::Command(c) if *c == 's' => { s.save_now(); return true; }
                _ => {}
            }
        }
        if !matches!(ev.key, Key::Escape) {
            return false;
        }
    }

    if s.show_keytips {
        if let Key::Escape = &ev.key {
            s.show_keytips = false;
            return true;
        }
        if let Key::Text(t) = &ev.key {
            if let Some(ch) = t.chars().next() {
                if s.handle_keytip_char(ch, tx) {
                    return true;
                }
            }
        }
    }

    // Cmd/Ctrl shortcuts
    if ev.mods.cmd {
        match &ev.key {
            Key::Command(c) if *c == 'k' => { s.open_command_palette(tx); return true; }
            Key::Command(c) if *c == 'f' => { s.toggle_find_panel(tx); return true; }
            Key::Command(c) if *c == 'p' => { s.open_print_preview(); return true; }
            Key::Command(c) if *c == 'm' => { s.toggle_radial_menu(); return true; }
            Key::Command(c) if *c == '/' => { s.toggle_keytips(); return true; }
            Key::Command(c) if *c == 'b' => { s.toggle_bold(); return true; }
            Key::Command(c) if *c == 'i' => { s.toggle_italic(); return true; }
            Key::Command(c) if *c == 'n' => { s.new_sheet(); return true; }
            Key::Command(c) if *c == 'c' && ev.mods.shift => { s.copy_active_with_headers(true); return true; }
            Key::Command(c) if *c == 'c' => { s.copy_active(); return true; }
            Key::Command(c) if *c == 'v' => { s.paste_active(); return true; }
            Key::Command(c) if *c == 'y' => { s.redo(); return true; }
            Key::Command(c) if *c == 'r' && ev.mods.shift => { s.cycle_ribbon_mode(); return true; }
            Key::Command(c) if *c == 's' => { s.save_now(); return true; }
            Key::Command(c) if *c == 'z' => {
                if shift { s.redo(); } else { s.undo(); }
                return true;
            }
            _ => {}
        }
    }

    match &ev.key {
        Key::Escape => {
            if s.show_ds_modal {
                s.close_data_sources_modal();
                return true;
            }
            if s.show_report_writer {
                s.close_report_writer();
                return true;
            }
            if s.show_print_preview {
                s.close_print_preview();
                return true;
            }
            if s.show_command_palette {
                s.close_command_palette();
                return true;
            }
            if s.show_radial_menu {
                s.show_radial_menu = false;
                return true;
            }
            if s.show_keytips {
                s.show_keytips = false;
                return true;
            }
            if s.show_backstage {
                s.close_backstage();
                return true;
            }
            if s.show_customize_modal {
                s.close_customize_modal();
                return true;
            }
            if s.show_templates_modal {
                s.close_templates_modal();
                return true;
            }
            if s.show_about_modal {
                s.close_about_modal();
                return true;
            }
            if s.show_file_new_modal {
                s.close_file_new_modal();
                return true;
            }
            if s.show_new_folder_modal {
                s.close_new_folder_modal();
                return true;
            }
            if s.popover != PopoverKind::None {
                s.popover = PopoverKind::None;
                return true;
            }
            false
        }
        Key::Left => { s.move_active(-1, 0, shift); true }
        Key::Right => { s.move_active(1, 0, shift); true }
        Key::Up => { s.move_active(0, -1, shift); true }
        Key::Down => { s.move_active(0, 1, shift); true }
        Key::Tab => {
            s.move_active(if shift { -1 } else { 1 }, 0, false);
            true
        }
        Key::Enter => {
            s.formula_orig_raw = s.workbook.active().get_raw(s.active).to_string();
            s.clear_formula_point();
            s.editing_cell = true;
            tx.focus("formula-input", false);
            true
        }
        Key::Backspace | Key::Delete => {
            s.clear_selected();
            true
        }
        Key::Text(t) if !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt => {
            if t == " " {
                let raw = s.workbook.active().get_raw(s.active).trim().to_ascii_uppercase();
                if raw == "TRUE" || raw == "FALSE" {
                    s.toggle_bool_at(s.active);
                    return true;
                }
            }
            if !t.is_empty() && t.chars().all(|c| !c.is_control()) {
                s.formula_orig_raw = s.workbook.active().get_raw(s.active).to_string();
                s.clear_formula_point();
                s.formula_edit = TextEdit::new(t.clone());
                s.editing_cell = true;
                tx.focus("formula-input", false);
                return true;
            }
            false
        }
        _ => false,
    }
}

fn scene_note(s: &mut AppState) {
    *s = AppState::with_samples();
    // Built by hand rather than with `new_note`, so the scene saves nothing to disk.
    let id = s.workbook.add_sheet("Trip Plan");
    if let Some(sheet) = s.workbook.sheets.iter_mut().find(|x| x.id == id) {
        sheet.cells.clear();
        let mut n = note::Note::new();
        n.markdown = "# Lisbon Trip\n\nA few notes before we go. The <span style=\"font-family:'Liberation Serif'; font-size:20pt; color:#3b82f6\">tram 28</span> is a **must**, and *pastéis de nata* are <u>mandatory</u>.\n\n## Packing\n\n- Comfortable shoes\n- Sunscreen\n  - SPF 50\n- ~~Umbrella~~\n\n1. Book the hotel\n2. Print tickets\n\n> Saudade: a longing for something loved.\n\n```\nflight TP 221 · 08:40\n```\n".into();
        sheet.note = Some(n);
    }
    s.sync_editors_from_active();
    s.note.edit.focused = false;
}

fn scene_lisbon(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.select_cell(CellPos::new(0, 0), false);
}

fn scene_budget(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.select_cell(CellPos::new(2, 7), false);
}

fn scene_formula(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.select_cell(CellPos::new(3, 8), false);
    s.editing_cell = true;
}

fn scene_charts(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.show_charts = true;
}

fn scene_biweekly(s: &mut AppState) {
    *s = AppState::with_samples();
    let id = s.workbook.next_id;
    s.workbook.next_id += 1;
    let sheet = samples::biweekly_budget(id);
    s.workbook.sheets.insert(0, sheet);
    s.workbook.active_id = id;
    s.show_charts = true;
    s.sync_editors_from_active();
}

fn scene_checkbook(s: &mut AppState) {
    *s = AppState::with_samples();
    let id = s.workbook.next_id;
    s.workbook.next_id += 1;
    let sheet = samples::checkbook_register(id);
    s.workbook.sheets.insert(0, sheet);
    s.workbook.active_id = id;
    s.show_charts = true;
    s.sync_editors_from_active();
}

fn scene_template_edit(s: &mut AppState) {
    *s = AppState::with_samples();
    s.edit_template(1);
}

fn scene_templates(s: &mut AppState) {
    *s = AppState::with_samples();
    s.show_templates_modal = true;
}

fn scene_new_folder(s: &mut AppState) {
    *s = AppState::with_samples();
    s.show_new_folder_modal = true;
    s.new_folder_name = TextEdit::new("New Folder");
}

fn scene_range(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.active = CellPos::new(3, 1);
    s.sel_end = CellPos::new(3, 7);
    s.formula_edit = TextEdit::new(s.workbook.active().get_raw(s.active).to_string());
}

fn scene_sync_menu(s: &mut AppState) {
    *s = AppState::with_samples();
    s.sync_drives = vec![
        ("Dropbox".into(), std::path::PathBuf::from("/home/demo/Dropbox")),
        ("Nextcloud".into(), std::path::PathBuf::from("/home/demo/Nextcloud")),
        ("Syncthing".into(), std::path::PathBuf::from("/home/demo/Sync")),
    ];
    s.popover = PopoverKind::SyncMenu;
}

fn scene_ribbon_icons(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.ribbon_mode = RibbonMode::Icons;
}

fn scene_ribbon_hidden(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.ribbon_mode = RibbonMode::Hidden;
}

fn scene_ribbon_menu(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.popover = PopoverKind::RibbonModeMenu;
}

fn scene_ribbon_insert(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.ribbon_tab = RibbonTab::Insert;
    s.active_tab_id = "insert".into();
    s.show_charts = true;
}

fn scene_ribbon_view(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.ribbon_tab = RibbonTab::View;
    s.active_tab_id = "view".into();
}

fn scene_customize_ribbon(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.open_customize_modal(CustomizePane::Ribbon);
}

fn scene_customize_qat(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.open_customize_modal(CustomizePane::QuickAccess);
}

fn scene_ribbon_data(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.set_ribbon_tab_id("data".into());
}

fn scene_ribbon_data_filter(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.set_ribbon_tab_id("data".into());
    s.filter_enabled = true;
    s.filter_col = 0;
}

fn scene_data_autofilter(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.set_ribbon_tab_id("data".into());
    s.filter_enabled = true;
    s.open_column_filter_menu(0);
}

fn scene_data_grouped(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.set_ribbon_tab_id("data".into());
    s.set_group_by(Some(0), None);
}

fn scene_date_picker(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(2);
    s.active = CellPos::new(0, 1);
    s.sel_end = s.active;
    s.workbook.active_mut().update_style(s.active, |st| st.format = crate::model::NumberFormat::Date);
    s.open_date_picker(s.active);
}

fn scene_devex_backstage(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.open_backstage(BackstageSection::Home);
}

fn scene_devex_palette(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.show_command_palette = true;
}

fn scene_devex_radial(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.show_radial_menu = true;
}

fn scene_devex_keytips(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.show_charts = true;
    s.filter_enabled = true;
    s.show_keytips = true;
}

fn scene_devex_dark(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.show_charts = true;
    s.theme_skin = crate::ribbon::ThemeSkin::Dark;
    s.active = CellPos::new(1, 1);
    s.sel_end = CellPos::new(2, 4);
}

fn scene_devex_blue(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.theme_skin = crate::ribbon::ThemeSkin::Blue;
    s.show_charts = true;
    s.set_ribbon_tab_id("ctx-charts".into());
}

fn scene_grid_pro(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    let sh = s.workbook.active_mut();
    sh.cond_formats.push(crate::model::CondFormatRule {
        id: 1, col: 2, kind: crate::model::CondFormatKind::DataBar { color: 0x236B42 }, bg_color: None, text_color: None,
    });
    sh.cond_formats.push(crate::model::CondFormatRule {
        id: 2, col: 3, kind: crate::model::CondFormatKind::ColorScale { min_color: 0xFBE4E4, mid_color: 0xFDF1C2, max_color: 0xD9F0DC }, bg_color: None, text_color: None,
    });
    sh.cond_formats.push(crate::model::CondFormatRule {
        id: 3, col: 4, kind: crate::model::CondFormatKind::IconSet, bg_color: None, text_color: None,
    });
    sh.col_summaries.insert(0, crate::model::SummaryKind::Count);
    sh.col_summaries.insert(1, crate::model::SummaryKind::Sum);
    sh.col_summaries.insert(2, crate::model::SummaryKind::Sum);
    sh.col_summaries.insert(3, crate::model::SummaryKind::Sum);
    sh.col_summaries.insert(4, crate::model::SummaryKind::Avg);
    s.show_summary_footer = true;
    s.find_panel_open = true;
    s.find_query = TextEdit::new("Groceries OR Rent");
}

fn scene_page_setup(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.set_ribbon_tab_id("view".into());
    let sh = s.workbook.active_mut();
    sh.page_setup.scale_mode = crate::page_setup::PageScaleMode::FitTo {
        width_pages: Some(1),
        height_pages: Some(7),
    };
    sh.page_setup.print_area = Some((CellPos::new(0, 0), CellPos::new(4, 7)));
    s.page_fit_w = 1;
    s.page_fit_h = 7;
    s.show_page_breaks = true;
    s.popover = PopoverKind::PageSetupMenu;
}

fn scene_print_preview(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    let sh = s.workbook.active_mut();
    sh.cond_formats.push(crate::model::CondFormatRule {
        id: 1, col: 2, kind: crate::model::CondFormatKind::DataBar { color: 0x236B42 }, bg_color: None, text_color: None,
    });
    sh.col_summaries.insert(1, crate::model::SummaryKind::Sum);
    sh.col_summaries.insert(2, crate::model::SummaryKind::Sum);
    sh.page_setup.scale_mode = crate::page_setup::PageScaleMode::FitTo {
        width_pages: Some(1),
        height_pages: Some(1),
    };
    sh.page_setup.print_area = Some((CellPos::new(0, 0), CellPos::new(4, 7)));
    s.show_summary_footer = true;
    s.show_print_preview = true;
}

fn scene_col_chooser(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.set_ribbon_tab_id("view".into());
    s.popover = PopoverKind::ColumnChooser;
}

fn scene_report_dashboard(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.open_report_writer();
    s.switch_report_template(crate::report::ReportTemplateKind::SalesDashboard);
    s.report_mode = crate::state::ReportMode::Preview;
}

fn scene_report_statement(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.open_report_writer();
    s.switch_report_template(crate::report::ReportTemplateKind::AccountStatement);
    s.report_mode = crate::state::ReportMode::Preview;
}

fn scene_report_design(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.open_report_writer();
    s.switch_report_template(crate::report::ReportTemplateKind::IncomeStatement);
    s.report_mode = crate::state::ReportMode::Design;
    s.report_formula_edit = TextEdit::new(r#"if {Actual} > {Budget} then "Over" else "Under""#);
}

fn scene_report_sql(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.open_report_writer();
    s.report_mode = crate::state::ReportMode::Sql;
}

fn scene_data_sources(s: &mut AppState) {
    *s = AppState::with_samples();
    s.switch_sheet(1);
    s.open_report_writer();
    s.open_data_sources_modal();
}

fn main() {
    let cli_args: Vec<String> = std::env::args().skip(1).collect();
    if ai::maybe_run_cli(&cli_args) {
        return;
    }
    // Wayland app_id: matches share/omabinder.desktop so Hyprland and the Omarchy
    // launcher pair the window with its launcher entry and icon.
    rune::set_app_id("omabinder");
    rune::prewarm_gpu();
    rune::run(AppSpec::<AppState> {
        min_size: Some((760.0, 480.0)),
        scenes: &[
            ("lisbon", scene_lisbon),
            ("note", scene_note),
            ("budget", scene_budget),
            ("formula", scene_formula),
            ("range", scene_range),
            ("new-folder", scene_new_folder),
            ("templates", scene_templates),
            ("template-edit", scene_template_edit),
            ("checkbook", scene_checkbook),
            ("biweekly", scene_biweekly),
            ("charts", scene_charts),
            ("sync-menu", scene_sync_menu),
            ("ribbon-icons", scene_ribbon_icons),
            ("ribbon-hidden", scene_ribbon_hidden),
            ("ribbon-menu", scene_ribbon_menu),
            ("ribbon-insert", scene_ribbon_insert),
            ("ribbon-view", scene_ribbon_view),
            ("customize-ribbon", scene_customize_ribbon),
            ("customize-qat", scene_customize_qat),
            ("ribbon-data", scene_ribbon_data),
            ("ribbon-data-filter", scene_ribbon_data_filter),
            ("data-autofilter", scene_data_autofilter),
            ("data-grouped", scene_data_grouped),
            ("date-picker", scene_date_picker),
            ("devex-backstage", scene_devex_backstage),
            ("devex-palette", scene_devex_palette),
            ("devex-radial", scene_devex_radial),
            ("devex-keytips", scene_devex_keytips),
            ("devex-dark", scene_devex_dark),
            ("devex-blue", scene_devex_blue),
            ("grid-pro", scene_grid_pro),
            ("page-setup", scene_page_setup),
            ("print-preview", scene_print_preview),
            ("col-chooser", scene_col_chooser),
            ("report-dashboard", scene_report_dashboard),
            ("report-statement", scene_report_statement),
            ("report-design", scene_report_design),
            ("report-sql", scene_report_sql),
            ("data-sources", scene_data_sources),
        ],
        setup: Some(|s, waker| {
            platform::watch_omarchy_theme(waker.clone());
            *s.note.image_cache.borrow_mut() = Some(rune::ImageCache::new(waker.clone()));
            s.start_sync(waker.clone());
            s.start_updater(waker.clone());
            s.start_online_templates(waker);
        }),
        poll: Some(|s, _t, _tx| {
            let theme_changed = platform::take_omarchy_theme_changed();
            s.poll_sync() | s.poll_updater() | s.poll_online_templates() | s.poll_collab() | theme_changed | s.note_poll() | s.deck_poll() | s.cards_poll()
        }),
        on_key: Some(handle_key),
        ..AppSpec::new("Omabinder", (1080.0, 700.0), AppState::default, ui::view)
    });
}
