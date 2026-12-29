use crate::excel::parse_excel_file;
use crate::formula::{CellPos, extract_refs, shift_formula_refs};
use crate::datasource::{
    DataSourceConfig, DataSourceKind, ExternalDataset, SchemaTable, dataset_to_virtual_sheet,
    list_tables as ds_list_tables, run_query as ds_run_query, test_connection as ds_test_connection,
};
use crate::model::{
    Cell, CellStyle, ChartKind, ChartSpec, CondFormatKind, CondFormatRule, CustomTemplate,
    GridLinesMode, HAlign, NumberFormat, Sheet, SummaryKind, VAlign, ValidationRule, Workbook,
    parse_csv,
};
use crate::page_setup::{PageMargins, PageOrientation, PageScaleMode, PaperSize, export_sheet_print_html};
use crate::report::{
    ReportControl, ReportControlKind, ReportDef, ReportTemplateKind, build_report_pages,
    create_report_from_template, export_report_html, import_crystal_rpt_best_effort,
};
use crate::numbers::parse_numbers_file;
use crate::qfx::{guess_category, parse_qfx};
use crate::ribbon::{CommandCategory, CommandId, CustomizePane, CustomizeTarget, RibbonConfig, ThemeSkin};
use crate::samples::default_workbook;
use crate::sync::{self, Msg as SyncMsg, Snapshot as SyncSnapshot, SyncConfig, SyncEvent, SyncHandle, To as SyncTo};
use rune::{TextEdit, Tx};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RibbonMode {
    #[default]
    Full,
    Icons,
    Hidden,
}

#[allow(dead_code)]
impl RibbonMode {
    pub fn label(&self) -> &'static str {
        match self {
            RibbonMode::Full => "Full Ribbon",
            RibbonMode::Icons => "Icons Only",
            RibbonMode::Hidden => "Hidden",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            RibbonMode::Full => "Full",
            RibbonMode::Icons => "Icons",
            RibbonMode::Hidden => "Hidden",
        }
    }

    pub fn next(&self) -> RibbonMode {
        match self {
            RibbonMode::Full => RibbonMode::Icons,
            RibbonMode::Icons => RibbonMode::Hidden,
            RibbonMode::Hidden => RibbonMode::Full,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RibbonTab {
    File,
    #[default]
    Home,
    Insert,
    Formulas,
    Data,
    View,
}

#[allow(dead_code)]
impl RibbonTab {
    pub const ALL: &'static [RibbonTab] = &[
        RibbonTab::File,
        RibbonTab::Home,
        RibbonTab::Insert,
        RibbonTab::Formulas,
        RibbonTab::Data,
        RibbonTab::View,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            RibbonTab::File => "File",
            RibbonTab::Home => "Home",
            RibbonTab::Insert => "Insert",
            RibbonTab::Formulas => "Formulas",
            RibbonTab::Data => "Data",
            RibbonTab::View => "View",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UiPrefs {
    #[serde(default)]
    pub ribbon_mode: RibbonMode,
    #[serde(default)]
    pub ribbon_tab: RibbonTab,
    #[serde(default = "default_tab_id")]
    pub active_tab_id: String,
    #[serde(default = "default_zoom")]
    pub zoom: f32,
    #[serde(default)]
    pub zebra_striping: bool,
    #[serde(default)]
    pub grid_lines: GridLinesMode,
    #[serde(default)]
    pub theme_skin: ThemeSkin,
    #[serde(default)]
    pub ribbon_config: RibbonConfig,
}

fn default_tab_id() -> String {
    "home".into()
}

fn default_zoom() -> f32 {
    1.0
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            ribbon_mode: RibbonMode::Full,
            ribbon_tab: RibbonTab::Home,
            active_tab_id: default_tab_id(),
            zoom: 1.0,
            zebra_striping: true,
            grid_lines: GridLinesMode::Both,
            theme_skin: ThemeSkin::platform_default(),
            ribbon_config: RibbonConfig::default(),
        }
    }
}

impl UiPrefs {
    /// UI settings live with the other settings in `$XDG_CONFIG_HOME/omabinder/`.
    pub fn storage_path() -> Option<PathBuf> {
        Some(crate::platform::app_config_dir()?.join("prefs.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::storage_path() else {
            return Self::default();
        };
        let Ok(data) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut prefs: Self = serde_json::from_str(&data).unwrap_or_default();
        prefs.zoom = prefs.zoom.clamp(0.8, 1.5);
        // Ensure upgraded prefs.json automatically picks up the new built-in Data tab
        if !prefs.ribbon_config.tabs.iter().any(|t| t.id == "data") {
            let data_tab = crate::ribbon::RibbonTabConfig {
                id: "data".into(),
                label: "Data".into(),
                visible: true,
                builtin: Some(RibbonTab::Data),
                groups: crate::ribbon::default_groups_for("data").unwrap_or_default(),
            };
            if let Some(pos) = prefs.ribbon_config.tabs.iter().position(|t| t.id == "view") {
                prefs.ribbon_config.tabs.insert(pos, data_tab);
            } else {
                prefs.ribbon_config.tabs.push(data_tab);
            }
        }
        // Ensure upgraded prefs.json picks up vertical alignment in Home -> Alignment
        if let Some(home_tab) = prefs.ribbon_config.tabs.iter_mut().find(|t| t.id == "home") {
            if let Some(align_grp) = home_tab.groups.iter_mut().find(|g| g.id == "home-alignment") {
                if align_grp.commands == [
                    CommandId::AlignLeft,
                    CommandId::AlignCenter,
                    CommandId::AlignRight,
                ] {
                    align_grp.commands = vec![
                        CommandId::AlignTop,
                        CommandId::AlignMiddle,
                        CommandId::AlignBottom,
                        CommandId::AlignLeft,
                        CommandId::AlignCenter,
                        CommandId::AlignRight,
                    ];
                }
            }
        }
        // Ensure upgraded prefs.json picks up the new built-in View -> Sheet Options group
        if let Some(view_tab) = prefs.ribbon_config.tabs.iter_mut().find(|t| t.id == "view") {
            if !view_tab.groups.iter().any(|g| g.id == "view-sheet") {
                if let Some(defs) = crate::ribbon::default_groups_for("view") {
                    if let Some(sheet_grp) = defs.into_iter().find(|g| g.id == "view-sheet") {
                        let at = view_tab.groups.len().saturating_sub(1);
                        view_tab.groups.insert(at, sheet_grp);
                    }
                }
            }
        }
        // Ensure upgraded prefs.json picks up the new built-in View -> Page Layout group
        if let Some(view_tab) = prefs.ribbon_config.tabs.iter_mut().find(|t| t.id == "view") {
            if !view_tab.groups.iter().any(|g| g.id == "view-page") {
                if let Some(defs) = crate::ribbon::default_groups_for("view") {
                    if let Some(page_grp) = defs.into_iter().find(|g| g.id == "view-page") {
                        let at = view_tab.groups.len().saturating_sub(1);
                        view_tab.groups.insert(at, page_grp);
                    }
                }
            }
        }
        prefs
    }

    pub fn save(&self) {
        let Some(path) = Self::storage_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewItemKind {
    Note,
    Sheet,
    Report,
    Deck,
    Cards,
    Udm,
    Kanban,
    Calendar,
    Canvas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverKind {
    None,
    FormatMenu,
    TextColor,
    FillColor,
    FunctionsMenu,
    MoreMenu,
    SyncMenu,
    RibbonModeMenu,
    RibbonModeStatusMenu,
    ValidationMenu,
    ColumnFilterMenu,
    GroupMenu,
    CellChoiceMenu,
    DatePickerMenu,
    StylesGalleryMenu,
    ThemeMenu,
    ScreenTipsMenu,
    CondFormatMenu,
    ColumnChooser,
    SummaryMenu,
    PageSetupMenu,
    NewMenu,
    NewSidebarMenu,
}

pub struct AppState {
    pub workbook: Workbook,
    /// Sidebar preference for full-width windows.
    pub sidebar_open: bool,
    /// Sidebar preference for narrow (tiled / half-screen) windows; hidden by default.
    pub sidebar_open_narrow: bool,
    pub active: CellPos,
    pub sel_end: CellPos,
    pub editing_cell: bool,
    pub formula_edit: TextEdit,
    pub title_edit: TextEdit,
    pub search_edit: TextEdit,
    pub popover: PopoverKind,
    pub show_new_folder_modal: bool,
    pub new_folder_name: TextEdit,
    pub new_folder_smart: bool,
    pub new_folder_filter: TextEdit,
    pub show_file_new_modal: bool,
    pub file_new_name: TextEdit,
    pub file_new_kind: NewItemKind,
    pub file_new_folder: Option<u64>,
    pub show_about_modal: bool,
    pub show_templates_modal: bool,
    pub show_charts: bool,
    pub editing_template_id: Option<u64>,
    pub editing_template_sheet_id: Option<u64>,
    pub pre_edit_sheet_id: Option<u64>,
    pub undo_stack: Vec<Workbook>,
    pub redo_stack: Vec<Workbook>,
    pub clipboard: Option<(String, CellStyle, CellPos)>,
    pub status_toast: Option<String>,
    pub sync_config: SyncConfig,
    pub sync_subfolder_edit: TextEdit,
    pub sync_trouble: Option<String>,
    pub sync_drives: Vec<(String, PathBuf)>,
    pub sync_handle: Option<SyncHandle>,
    pub updater_handle: Option<crate::updater::UpdaterHandle>,
    pub update_status: crate::updater::UpdateStatus,
    pub online_templates_handle: Option<crate::online_templates::OnlineTemplateHandle>,
    pub online_templates_status: crate::online_templates::OnlineTemplateStatus,
    pub online_templates_list: Vec<crate::online_templates::OnlineTemplate>,
    pub ai_agents: Vec<crate::ai::DetectedAgent>,
    pub ai_selected_agent: Option<String>,
    pub ai_prompt_edit: TextEdit,
    pub ai_last_response: String,
    pub kanban_new_card: TextEdit,
    pub kanban_selected_id: Option<u64>,
    pub kanban_edit_title: TextEdit,
    pub kanban_edit_summary: TextEdit,
    pub kanban_edit_due: TextEdit,
    pub kanban_edit_follow_up: TextEdit,
    pub calendar_new_event: TextEdit,
    pub calendar_new_time: TextEdit,
    pub canvas_new_note: TextEdit,
    pub backup_passphrase: TextEdit,
    pub collab: crate::collab::CollabSession,
    pub collab_name: TextEdit,
    pub collab_host_addr: TextEdit,
    pub collab_room_key: TextEdit,
    pub collab_waker: Option<rune::Waker>,
    pub ribbon_mode: RibbonMode,
    pub ribbon_tab: RibbonTab,
    pub active_tab_id: String,
    pub zoom: f32,
    pub ribbon_config: RibbonConfig,
    pub show_customize_modal: bool,
    pub customize_pane: CustomizePane,
    pub customize_draft: Option<RibbonConfig>,
    pub customize_category: CommandCategory,
    pub customize_show_cat_menu: bool,
    pub customize_show_more_menu: bool,
    pub customize_search: TextEdit,
    pub customize_selected_cmd: Option<CommandId>,
    pub customize_target: Option<CustomizeTarget>,
    pub customize_expanded_tabs: BTreeSet<String>,
    pub customize_expanded_groups: BTreeSet<String>,
    // Data tab live tools state
    pub filter_enabled: bool,
    pub filter_col: usize,
    pub filter_edit: TextEdit,
    pub filter_menu_col: Option<usize>,
    pub filter_search: TextEdit,
    pub column_filters: BTreeMap<usize, HashSet<String>>,
    pub filter_text: BTreeMap<usize, String>,
    pub sort_state: Option<(usize, bool)>,
    pub validation_col: usize,
    pub validation_rule: ValidationRule,
    pub freeze_header: bool,
    pub freeze_first_col: bool,
    pub zebra_striping: bool,
    pub grid_lines: GridLinesMode,
    pub group_by_col: Option<usize>,
    pub group_by_col_2: Option<usize>,
    pub collapsed_groups: HashSet<String>,
    pub sort_original_rows: Option<Vec<Vec<(usize, Cell)>>>,
    pub row_page: usize,
    pub choice_menu_pos: Option<CellPos>,
    pub date_picker_pos: Option<CellPos>,
    pub date_picker_year: i64,
    pub date_picker_month: i64,
    // Interactive Excel-style formula point mode
    pub formula_orig_raw: String,
    pub formula_point_active: bool,
    pub formula_point_origin: Option<CellPos>,
    pub formula_point_end: Option<CellPos>,
    pub formula_point_span: Option<(usize, usize)>,
    // DevExpress Bars features: skins, command palette, backstage, radial, keytips, mini toolbar
    pub theme_skin: ThemeSkin,
    pub show_command_palette: bool,
    pub palette_query: TextEdit,
    pub palette_selected: usize,
    pub show_backstage: bool,
    pub backstage_section: BackstageSection,
    pub show_radial_menu: bool,
    pub show_keytips: bool,
    pub hide_mini_toolbar: bool,
    // DevExpress Grid: Find Panel, Conditional Formatting, Summary Footer, Column Chooser
    pub find_panel_open: bool,
    pub find_query: TextEdit,
    pub find_filter_mode: bool,
    pub find_match_idx: usize,
    pub cond_threshold_edit: TextEdit,
    pub cond_text_edit: TextEdit,
    pub show_summary_footer: bool,
    pub summary_menu_col: usize,
    // Excel Page Scaling & Print Preview
    pub show_page_breaks: bool,
    pub show_print_preview: bool,
    pub preview_page_idx: usize,
    pub preview_zoom: f32,
    pub page_fit_w: u16,
    pub page_fit_h: u16,
    // Banded Report Writer (Crystal + DevExpress inspired)
    pub show_report_writer: bool,
    pub report_mode: ReportMode,
    pub report_left_tab: ReportLeftTab,
    pub report_right_tab: ReportRightTab,
    pub active_report_idx: usize,
    pub report_page_idx: usize,
    pub report_sel_band: Option<u64>,
    pub report_sel_ctrl: Option<(u64, u64)>,
    pub report_param_edit: TextEdit,
    pub report_find_edit: TextEdit,
    pub report_formula_edit: TextEdit,
    pub report_sql_edit: TextEdit,
    // External Data Sources (SQLite, SQL Server, Postgres, MySQL, ODBC, REST JSON/CSV)
    pub data_sources: Vec<DataSourceConfig>,
    pub ds_passwords: HashMap<u64, String>,
    pub active_data_source_id: Option<u64>,
    pub active_ext_dataset: Option<ExternalDataset>,
    pub active_ext_tables: Vec<SchemaTable>,
    pub show_ds_modal: bool,
    pub ds_selected_id: Option<u64>,
    pub ds_status_msg: Option<String>,
    pub ds_status_err: bool,
    pub ds_kind: DataSourceKind,
    pub ds_name_edit: TextEdit,
    pub ds_target_edit: TextEdit,
    pub ds_db_edit: TextEdit,
    pub ds_user_edit: TextEdit,
    pub ds_pass_edit: TextEdit,
    /// The open note's editor.
    pub note: crate::note_state::NoteSession,
    pub deck: crate::deck_state::DeckSession,
    pub cards: crate::cards_state::CardsSession,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReportMode {
    Design,
    #[default]
    Preview,
    Sql,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReportLeftTab {
    #[default]
    Groups,
    Parameters,
    Find,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReportRightTab {
    #[default]
    FieldExplorer,
    ReportExplorer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BackstageSection {
    #[default]
    Home,
    Templates,
    ImportExport,
    Sync,
    Options,
}

impl Default for AppState {
    fn default() -> Self {
        let workbook = Workbook::load_from_disk().unwrap_or_else(default_workbook);
        let prefs = UiPrefs::load();
        let active = CellPos::new(0, 0);
        let raw = workbook.active().get_raw(active).to_string();
        let title = workbook.active().title.clone();
        let mut expanded_tabs = BTreeSet::new();
        expanded_tabs.insert("home".into());
        let mut st = Self {
            workbook,
            sidebar_open: true,
            sidebar_open_narrow: false,
            active,
            sel_end: active,
            editing_cell: false,
            formula_edit: TextEdit::new(raw),
            title_edit: TextEdit::new(title),
            search_edit: TextEdit::new(""),
            popover: PopoverKind::None,
            show_new_folder_modal: false,
            new_folder_name: TextEdit::new("New Folder"),
            new_folder_smart: false,
            new_folder_filter: TextEdit::new(""),
            show_file_new_modal: false,
            file_new_name: TextEdit::new(""),
            file_new_kind: NewItemKind::Sheet,
            file_new_folder: None,
            show_about_modal: false,
            show_templates_modal: false,
            show_charts: false,
            editing_template_id: None,
            editing_template_sheet_id: None,
            pre_edit_sheet_id: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: None,
            status_toast: None,
            sync_config: SyncConfig::load(),
            sync_subfolder_edit: TextEdit::new(&SyncConfig::load().subfolder_name()),
            sync_trouble: None,
            sync_drives: sync::drives(),
            sync_handle: None,
            updater_handle: None,
            update_status: crate::updater::UpdateStatus::Idle,
            online_templates_handle: None,
            online_templates_status: crate::online_templates::OnlineTemplateStatus::Idle,
            online_templates_list: Vec::new(),
            ai_agents: crate::ai::detect_agents(),
            ai_selected_agent: None,
            ai_prompt_edit: TextEdit::new(""),
            ai_last_response: String::new(),
            kanban_new_card: TextEdit::new(""),
            kanban_selected_id: None,
            kanban_edit_title: TextEdit::new(""),
            kanban_edit_summary: TextEdit::new(""),
            kanban_edit_due: TextEdit::new(""),
            kanban_edit_follow_up: TextEdit::new(""),
            calendar_new_event: TextEdit::new(""),
            calendar_new_time: TextEdit::new(""),
            canvas_new_note: TextEdit::new(""),
            backup_passphrase: TextEdit::new(""),
            collab: crate::collab::CollabSession::default(),
            collab_name: TextEdit::new("Me"),
            collab_host_addr: TextEdit::new(&format!("127.0.0.1:{}", crate::collab::DEFAULT_LAN_PORT)),
            collab_room_key: TextEdit::new(""),
            collab_waker: None,
            ribbon_mode: prefs.ribbon_mode,
            ribbon_tab: prefs.ribbon_tab,
            active_tab_id: prefs.active_tab_id,
            zoom: prefs.zoom,
            ribbon_config: prefs.ribbon_config,
            show_customize_modal: false,
            customize_pane: CustomizePane::Ribbon,
            customize_draft: None,
            customize_category: CommandCategory::Popular,
            customize_show_cat_menu: false,
            customize_show_more_menu: false,
            customize_search: TextEdit::new(""),
            customize_selected_cmd: Some(CommandId::AutoSum),
            customize_target: Some(CustomizeTarget::Tab(1)),
            customize_expanded_tabs: expanded_tabs,
            customize_expanded_groups: BTreeSet::new(),
            filter_enabled: false,
            filter_col: 0,
            filter_edit: TextEdit::new(""),
            filter_menu_col: None,
            filter_search: TextEdit::new(""),
            column_filters: BTreeMap::new(),
            filter_text: BTreeMap::new(),
            sort_state: None,
            validation_col: 0,
            validation_rule: ValidationRule::None,
            freeze_header: false,
            freeze_first_col: false,
            zebra_striping: prefs.zebra_striping,
            grid_lines: prefs.grid_lines,
            group_by_col: None,
            group_by_col_2: None,
            collapsed_groups: HashSet::new(),
            sort_original_rows: None,
            row_page: 0,
            choice_menu_pos: None,
            date_picker_pos: None,
            date_picker_year: 2026,
            date_picker_month: 12,
            formula_orig_raw: String::new(),
            formula_point_active: false,
            formula_point_origin: None,
            formula_point_end: None,
            formula_point_span: None,
            theme_skin: prefs.theme_skin,
            show_command_palette: false,
            palette_query: TextEdit::new(""),
            palette_selected: 0,
            show_backstage: false,
            backstage_section: BackstageSection::Home,
            show_radial_menu: false,
            show_keytips: false,
            hide_mini_toolbar: false,
            find_panel_open: false,
            find_query: TextEdit::new(""),
            find_filter_mode: false,
            find_match_idx: 0,
            cond_threshold_edit: TextEdit::new("100"),
            cond_text_edit: TextEdit::new(""),
            show_summary_footer: false,
            summary_menu_col: 0,
            show_page_breaks: false,
            show_print_preview: false,
            preview_page_idx: 0,
            preview_zoom: 1.0,
            page_fit_w: 1,
            page_fit_h: 1,
            show_report_writer: false,
            report_mode: ReportMode::Preview,
            report_left_tab: ReportLeftTab::Groups,
            report_right_tab: ReportRightTab::FieldExplorer,
            active_report_idx: 0,
            report_page_idx: 0,
            report_sel_band: Some(1),
            report_sel_ctrl: None,
            report_param_edit: TextEdit::new(""),
            report_find_edit: TextEdit::new(""),
            report_formula_edit: TextEdit::new(""),
            report_sql_edit: TextEdit::new(""),
            data_sources: DataSourceConfig::load_all(),
            ds_passwords: HashMap::new(),
            active_data_source_id: None,
            active_ext_dataset: None,
            active_ext_tables: Vec::new(),
            show_ds_modal: false,
            ds_selected_id: None,
            ds_status_msg: None,
            ds_status_err: false,
            ds_kind: DataSourceKind::Sqlite,
            ds_name_edit: TextEdit::new("SQLite Database"),
            ds_target_edit: TextEdit::new(""),
            ds_db_edit: TextEdit::new(""),
            ds_user_edit: TextEdit::new(""),
            ds_pass_edit: TextEdit::new(""),
            note: crate::note_state::NoteSession::default(),
            deck: crate::deck_state::DeckSession::default(),
            cards: crate::cards_state::CardsSession::default(),
        };
        st.note_reload();
        st.deck_reload();
        st.cards_reload();
        st
    }
}

impl AppState {
    /// Fresh sample workbook (used by deterministic headless snapshot scenes).
    pub fn with_samples() -> Self {
        let workbook = default_workbook();
        let active = CellPos::new(0, 0);
        let raw = workbook.active().get_raw(active).to_string();
        let title = workbook.active().title.clone();
        let mut expanded_tabs = BTreeSet::new();
        expanded_tabs.insert("home".into());
        let mut st = Self {
            workbook,
            sidebar_open: true,
            sidebar_open_narrow: false,
            active,
            sel_end: active,
            editing_cell: false,
            formula_edit: TextEdit::new(raw),
            title_edit: TextEdit::new(title),
            search_edit: TextEdit::new(""),
            popover: PopoverKind::None,
            show_new_folder_modal: false,
            new_folder_name: TextEdit::new("New Folder"),
            new_folder_smart: false,
            new_folder_filter: TextEdit::new(""),
            show_file_new_modal: false,
            file_new_name: TextEdit::new(""),
            file_new_kind: NewItemKind::Sheet,
            file_new_folder: None,
            show_about_modal: false,
            show_templates_modal: false,
            show_charts: false,
            editing_template_id: None,
            editing_template_sheet_id: None,
            pre_edit_sheet_id: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: None,
            status_toast: None,
            sync_config: SyncConfig::default(),
            sync_subfolder_edit: TextEdit::new(sync::DEFAULT_SUBFOLDER),
            sync_trouble: None,
            sync_drives: Vec::new(),
            sync_handle: None,
            updater_handle: None,
            update_status: crate::updater::UpdateStatus::Idle,
            online_templates_handle: None,
            online_templates_status: crate::online_templates::OnlineTemplateStatus::Idle,
            online_templates_list: Vec::new(),
            ai_agents: crate::ai::detect_agents(),
            ai_selected_agent: None,
            ai_prompt_edit: TextEdit::new(""),
            ai_last_response: String::new(),
            kanban_new_card: TextEdit::new(""),
            kanban_selected_id: None,
            kanban_edit_title: TextEdit::new(""),
            kanban_edit_summary: TextEdit::new(""),
            kanban_edit_due: TextEdit::new(""),
            kanban_edit_follow_up: TextEdit::new(""),
            calendar_new_event: TextEdit::new(""),
            calendar_new_time: TextEdit::new(""),
            canvas_new_note: TextEdit::new(""),
            backup_passphrase: TextEdit::new(""),
            collab: crate::collab::CollabSession::default(),
            collab_name: TextEdit::new("Me"),
            collab_host_addr: TextEdit::new(&format!("127.0.0.1:{}", crate::collab::DEFAULT_LAN_PORT)),
            collab_room_key: TextEdit::new(""),
            collab_waker: None,
            ribbon_mode: RibbonMode::Full,
            ribbon_tab: RibbonTab::Home,
            active_tab_id: "home".into(),
            zoom: 1.0,
            ribbon_config: RibbonConfig::default(),
            show_customize_modal: false,
            customize_pane: CustomizePane::Ribbon,
            customize_draft: None,
            customize_category: CommandCategory::Popular,
            customize_show_cat_menu: false,
            customize_show_more_menu: false,
            customize_search: TextEdit::new(""),
            customize_selected_cmd: Some(CommandId::AutoSum),
            customize_target: Some(CustomizeTarget::Tab(1)),
            customize_expanded_tabs: expanded_tabs,
            customize_expanded_groups: BTreeSet::new(),
            filter_enabled: false,
            filter_col: 0,
            filter_edit: TextEdit::new(""),
            filter_menu_col: None,
            filter_search: TextEdit::new(""),
            column_filters: BTreeMap::new(),
            filter_text: BTreeMap::new(),
            sort_state: None,
            validation_col: 0,
            validation_rule: ValidationRule::None,
            freeze_header: false,
            freeze_first_col: false,
            zebra_striping: true,
            grid_lines: GridLinesMode::Both,
            group_by_col: None,
            group_by_col_2: None,
            collapsed_groups: HashSet::new(),
            sort_original_rows: None,
            row_page: 0,
            choice_menu_pos: None,
            date_picker_pos: None,
            date_picker_year: 2026,
            date_picker_month: 12,
            formula_orig_raw: String::new(),
            formula_point_active: false,
            formula_point_origin: None,
            formula_point_end: None,
            formula_point_span: None,
            theme_skin: ThemeSkin::Sage,
            show_command_palette: false,
            palette_query: TextEdit::new(""),
            palette_selected: 0,
            show_backstage: false,
            backstage_section: BackstageSection::Home,
            show_radial_menu: false,
            show_keytips: false,
            hide_mini_toolbar: false,
            find_panel_open: false,
            find_query: TextEdit::new(""),
            find_filter_mode: false,
            find_match_idx: 0,
            cond_threshold_edit: TextEdit::new("100"),
            cond_text_edit: TextEdit::new(""),
            show_summary_footer: false,
            summary_menu_col: 0,
            show_page_breaks: false,
            show_print_preview: false,
            preview_page_idx: 0,
            preview_zoom: 1.0,
            page_fit_w: 1,
            page_fit_h: 1,
            show_report_writer: false,
            report_mode: ReportMode::Preview,
            report_left_tab: ReportLeftTab::Groups,
            report_right_tab: ReportRightTab::FieldExplorer,
            active_report_idx: 0,
            report_page_idx: 0,
            report_sel_band: Some(1),
            report_sel_ctrl: None,
            report_param_edit: TextEdit::new(""),
            report_find_edit: TextEdit::new(""),
            report_formula_edit: TextEdit::new(""),
            report_sql_edit: TextEdit::new(""),
            data_sources: Vec::new(),
            ds_passwords: HashMap::new(),
            active_data_source_id: None,
            active_ext_dataset: None,
            active_ext_tables: Vec::new(),
            show_ds_modal: false,
            ds_selected_id: None,
            ds_status_msg: None,
            ds_status_err: false,
            ds_kind: DataSourceKind::Sqlite,
            ds_name_edit: TextEdit::new("SQLite Database"),
            ds_target_edit: TextEdit::new(""),
            ds_db_edit: TextEdit::new(""),
            ds_user_edit: TextEdit::new(""),
            ds_pass_edit: TextEdit::new(""),
            note: crate::note_state::NoteSession::default(),
            deck: crate::deck_state::DeckSession::default(),
            cards: crate::cards_state::CardsSession::default(),
        };
        st.note_reload();
        st.deck_reload();
        st.cards_reload();
        st
    }

    pub fn save_prefs(&self) {
        UiPrefs {
            ribbon_mode: self.ribbon_mode,
            ribbon_tab: self.ribbon_tab,
            active_tab_id: self.active_tab_id.clone(),
            zoom: self.zoom,
            zebra_striping: self.zebra_striping,
            grid_lines: self.grid_lines,
            theme_skin: self.theme_skin,
            ribbon_config: self.ribbon_config.clone(),
        }
        .save();
    }

    pub fn set_ribbon_mode(&mut self, mode: RibbonMode) {
        self.ribbon_mode = mode;
        self.popover = PopoverKind::None;
        self.save_prefs();
    }

    #[allow(dead_code)]
    pub fn cycle_ribbon_mode(&mut self) {
        self.set_ribbon_mode(self.ribbon_mode.next());
    }

    #[allow(dead_code)]
    pub fn set_ribbon_tab(&mut self, tab: RibbonTab) {
        self.ribbon_tab = tab;
        self.active_tab_id = match tab {
            RibbonTab::File => "file".into(),
            RibbonTab::Home => "home".into(),
            RibbonTab::Insert => "insert".into(),
            RibbonTab::Formulas => "formulas".into(),
            RibbonTab::Data => "data".into(),
            RibbonTab::View => "view".into(),
        };
        self.ribbon_mode = RibbonMode::Full;
        self.popover = PopoverKind::None;
        self.save_prefs();
    }

    pub fn set_ribbon_tab_id(&mut self, tab_id: String) {
        if let Some(t) = self.ribbon_config.tab_by_id(&tab_id) {
            if let Some(b) = t.builtin {
                self.ribbon_tab = b;
            }
        }
        self.active_tab_id = tab_id;
        self.ribbon_mode = RibbonMode::Full;
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_keytips = false;
        self.save_prefs();
    }

    pub fn set_theme_skin(&mut self, skin: ThemeSkin) {
        self.theme_skin = skin;
        self.popover = PopoverKind::None;
        self.save_prefs();
        self.status_toast = Some(format!("Theme: {}", skin.label()));
    }

    pub fn cycle_theme_skin(&mut self) {
        self.set_theme_skin(self.theme_skin.next());
    }

    pub fn open_command_palette(&mut self, tx: &mut Tx) {
        self.popover = PopoverKind::None;
        self.show_radial_menu = false;
        self.show_keytips = false;
        self.show_command_palette = true;
        self.palette_query = TextEdit::new("");
        self.palette_selected = 0;
        tx.focus("palette-search-input", false);
    }

    pub fn close_command_palette(&mut self) {
        self.show_command_palette = false;
    }

    pub fn palette_matches(&self) -> Vec<CommandId> {
        let q = self.palette_query.text.trim().to_lowercase();
        CommandId::ALL
            .iter()
            .copied()
            .filter(|cmd| {
                if q.is_empty() {
                    return cmd.is_popular() || matches!(cmd, CommandId::CycleTheme | CommandId::ToggleRadialMenu | CommandId::OpenBackstage | CommandId::CustomizeRibbon);
                }
                cmd.label().to_lowercase().contains(&q)
                    || cmd.short_label().to_lowercase().contains(&q)
                    || cmd.description().to_lowercase().contains(&q)
                    || cmd.category().label().to_lowercase().contains(&q)
            })
            .take(12)
            .collect()
    }

    pub fn run_palette_selected(&mut self, tx: &mut Tx) {
        let matches = self.palette_matches();
        if let Some(&cmd) = matches.get(self.palette_selected).or_else(|| matches.first()) {
            self.show_command_palette = false;
            self.execute_command(cmd, tx);
        }
    }

    pub fn open_backstage(&mut self, section: BackstageSection) {
        self.popover = PopoverKind::None;
        self.show_radial_menu = false;
        self.show_command_palette = false;
        self.show_keytips = false;
        self.backstage_section = section;
        self.show_backstage = true;
    }

    pub fn close_backstage(&mut self) {
        self.show_backstage = false;
    }

    pub fn toggle_radial_menu(&mut self) {
        self.popover = PopoverKind::None;
        self.show_keytips = false;
        self.show_command_palette = false;
        self.show_radial_menu = !self.show_radial_menu;
    }

    pub fn toggle_keytips(&mut self) {
        self.popover = PopoverKind::None;
        self.show_radial_menu = false;
        self.show_command_palette = false;
        self.show_keytips = !self.show_keytips;
    }

    pub fn handle_keytip_char(&mut self, ch: char, tx: &mut Tx) -> bool {
        let c = ch.to_ascii_lowercase();
        self.show_keytips = false;
        match c {
            'f' => { self.open_backstage(BackstageSection::Home); true }
            'h' => { self.set_ribbon_tab_id("home".into()); true }
            'n' => { self.set_ribbon_tab_id("insert".into()); true }
            'm' => { self.set_ribbon_tab_id("formulas".into()); true }
            'd' => { self.set_ribbon_tab_id("data".into()); true }
            'v' => { self.set_ribbon_tab_id("view".into()); true }
            'k' => { self.open_command_palette(tx); true }
            'r' => { self.toggle_radial_menu(); true }
            'c' if self.show_charts => { self.set_ribbon_tab_id("ctx-charts".into()); true }
            't' if self.filter_enabled || self.group_by_col.is_some() => {
                self.set_ribbon_tab_id("ctx-table".into());
                true
            }
            '1' => {
                if let Some(&cmd) = self.ribbon_config.qat.first() {
                    self.execute_command(cmd, tx);
                    return true;
                }
                false
            }
            '2' => {
                if let Some(&cmd) = self.ribbon_config.qat.get(1) {
                    self.execute_command(cmd, tx);
                    return true;
                }
                false
            }
            '3' => {
                if let Some(&cmd) = self.ribbon_config.qat.get(2) {
                    self.execute_command(cmd, tx);
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    pub fn open_customize_modal(&mut self, pane: CustomizePane) {
        self.popover = PopoverKind::None;
        self.show_customize_modal = true;
        self.customize_pane = pane;
        self.customize_draft = Some(self.ribbon_config.clone());
        self.customize_show_cat_menu = false;
        self.customize_show_more_menu = false;
        self.customize_search = TextEdit::new("");
        self.customize_selected_cmd = Some(CommandId::AutoSum);
        self.customize_target = match pane {
            CustomizePane::Ribbon => {
                if self.ribbon_config.tabs.len() > 1 {
                    Some(CustomizeTarget::Tab(1))
                } else {
                    Some(CustomizeTarget::Tab(0))
                }
            }
            CustomizePane::QuickAccess => {
                (!self.ribbon_config.qat.is_empty()).then_some(CustomizeTarget::QatItem(0))
            }
        };
    }

    pub fn close_customize_modal(&mut self) {
        self.show_customize_modal = false;
        self.customize_draft = None;
        self.customize_show_cat_menu = false;
        self.customize_show_more_menu = false;
    }

    pub fn apply_customize(&mut self) {
        if let Some(draft) = self.customize_draft.take() {
            self.ribbon_config = draft;
            let active_visible = self
                .ribbon_config
                .tab_by_id(&self.active_tab_id)
                .is_some_and(|t| t.visible);
            if !active_visible {
                self.active_tab_id = self.ribbon_config.first_visible_tab_id();
            }
            self.save_prefs();
            self.status_toast = Some("Saved ribbon and toolbar layout".into());
        }
        self.show_customize_modal = false;
        self.customize_show_cat_menu = false;
        self.customize_show_more_menu = false;
    }

    pub fn revert_customize(&mut self) {
        self.customize_draft = Some(self.ribbon_config.clone());
        self.customize_show_cat_menu = false;
        self.customize_show_more_menu = false;
    }

    pub fn reset_customize_defaults(&mut self) {
        self.customize_draft = Some(RibbonConfig::default());
        self.customize_expanded_tabs.clear();
        self.customize_expanded_tabs.insert("home".into());
        self.customize_expanded_groups.clear();
        self.customize_target = match self.customize_pane {
            CustomizePane::Ribbon => Some(CustomizeTarget::Tab(1)),
            CustomizePane::QuickAccess => Some(CustomizeTarget::QatItem(0)),
        };
        self.customize_show_more_menu = false;
    }

    pub fn customize_add_selected(&mut self) {
        let Some(cmd) = self.customize_selected_cmd else { return };
        let Some(draft) = self.customize_draft.as_mut() else { return };
        match self.customize_pane {
            CustomizePane::QuickAccess => {
                if !draft.qat.contains(&cmd) {
                    let pos = match self.customize_target {
                        Some(CustomizeTarget::QatItem(i)) if i < draft.qat.len() => i + 1,
                        _ => draft.qat.len(),
                    };
                    draft.qat.insert(pos, cmd);
                    self.customize_target = Some(CustomizeTarget::QatItem(pos));
                }
            }
            CustomizePane::Ribbon => {
                let (ti, gi) = match self.customize_target {
                    Some(CustomizeTarget::Group(t, g)) => (t, g),
                    Some(CustomizeTarget::GroupCmd(t, g, _)) => (t, g),
                    Some(CustomizeTarget::Tab(t)) => {
                        if let Some(tab) = draft.tabs.get_mut(t) {
                            if tab.groups.is_empty() {
                                let n = draft.next_custom_id;
                                draft.next_custom_id += 1;
                                tab.groups.push(crate::ribbon::RibbonGroupConfig {
                                    id: format!("custom-grp-{n}"),
                                    label: "Custom".into(),
                                    visible: true,
                                    builtin_key: None,
                                    commands: Vec::new(),
                                });
                            }
                            (t, tab.groups.len() - 1)
                        } else {
                            return;
                        }
                    }
                    _ => return,
                };
                if let Some(tab) = draft.tabs.get_mut(ti) {
                    if let Some(grp) = tab.groups.get_mut(gi) {
                        grp.commands.push(cmd);
                        self.customize_expanded_tabs.insert(tab.id.clone());
                        self.customize_expanded_groups.insert(grp.id.clone());
                        self.customize_target =
                            Some(CustomizeTarget::GroupCmd(ti, gi, grp.commands.len() - 1));
                    }
                }
            }
        }
    }

    pub fn customize_remove_selected(&mut self) {
        let Some(draft) = self.customize_draft.as_mut() else { return };
        let Some(target) = self.customize_target.clone() else { return };
        match (self.customize_pane, target) {
            (CustomizePane::QuickAccess, CustomizeTarget::QatItem(i)) => {
                if i < draft.qat.len() {
                    draft.qat.remove(i);
                    self.customize_target = if draft.qat.is_empty() {
                        None
                    } else {
                        Some(CustomizeTarget::QatItem(i.min(draft.qat.len() - 1)))
                    };
                }
            }
            (CustomizePane::Ribbon, CustomizeTarget::GroupCmd(ti, gi, ci)) => {
                if let Some(grp) = draft.tabs.get_mut(ti).and_then(|t| t.groups.get_mut(gi)) {
                    if ci < grp.commands.len() {
                        grp.commands.remove(ci);
                        self.customize_target = if grp.commands.is_empty() {
                            Some(CustomizeTarget::Group(ti, gi))
                        } else {
                            Some(CustomizeTarget::GroupCmd(ti, gi, ci.min(grp.commands.len() - 1)))
                        };
                    }
                }
            }
            (CustomizePane::Ribbon, CustomizeTarget::Group(ti, gi)) => {
                if let Some(tab) = draft.tabs.get_mut(ti) {
                    if gi < tab.groups.len() {
                        if tab.groups[gi].builtin_key.is_none() {
                            tab.groups.remove(gi);
                            self.customize_target = if tab.groups.is_empty() {
                                Some(CustomizeTarget::Tab(ti))
                            } else {
                                Some(CustomizeTarget::Group(ti, gi.min(tab.groups.len() - 1)))
                            };
                        } else {
                            tab.groups[gi].visible = false;
                        }
                    }
                }
            }
            (CustomizePane::Ribbon, CustomizeTarget::Tab(ti)) => {
                if ti < draft.tabs.len() {
                    if draft.tabs[ti].builtin.is_none() {
                        draft.tabs.remove(ti);
                        self.customize_target = if draft.tabs.is_empty() {
                            None
                        } else {
                            Some(CustomizeTarget::Tab(ti.min(draft.tabs.len() - 1)))
                        };
                    } else {
                        draft.tabs[ti].visible = false;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn customize_move_selected(&mut self, dir: isize) {
        let Some(draft) = self.customize_draft.as_mut() else { return };
        let Some(target) = self.customize_target.clone() else { return };
        match (self.customize_pane, target) {
            (CustomizePane::QuickAccess, CustomizeTarget::QatItem(i)) => {
                let ni = i as isize + dir;
                if ni >= 0 && (ni as usize) < draft.qat.len() {
                    draft.qat.swap(i, ni as usize);
                    self.customize_target = Some(CustomizeTarget::QatItem(ni as usize));
                }
            }
            (CustomizePane::Ribbon, CustomizeTarget::Tab(ti)) => {
                let nt = ti as isize + dir;
                if nt >= 0 && (nt as usize) < draft.tabs.len() {
                    draft.tabs.swap(ti, nt as usize);
                    self.customize_target = Some(CustomizeTarget::Tab(nt as usize));
                }
            }
            (CustomizePane::Ribbon, CustomizeTarget::Group(ti, gi)) => {
                if let Some(tab) = draft.tabs.get_mut(ti) {
                    let ng = gi as isize + dir;
                    if ng >= 0 && (ng as usize) < tab.groups.len() {
                        tab.groups.swap(gi, ng as usize);
                        self.customize_target = Some(CustomizeTarget::Group(ti, ng as usize));
                    }
                }
            }
            (CustomizePane::Ribbon, CustomizeTarget::GroupCmd(ti, gi, ci)) => {
                if let Some(grp) = draft.tabs.get_mut(ti).and_then(|t| t.groups.get_mut(gi)) {
                    let nc = ci as isize + dir;
                    if nc >= 0 && (nc as usize) < grp.commands.len() {
                        grp.commands.swap(ci, nc as usize);
                        self.customize_target = Some(CustomizeTarget::GroupCmd(ti, gi, nc as usize));
                    }
                }
            }
            _ => {}
        }
    }

    pub fn customize_toggle_tab_visible(&mut self, ti: usize) {
        if let Some(tab) = self.customize_draft.as_mut().and_then(|d| d.tabs.get_mut(ti)) {
            tab.visible = !tab.visible;
        }
    }

    pub fn customize_toggle_group_visible(&mut self, ti: usize, gi: usize) {
        if let Some(grp) = self
            .customize_draft
            .as_mut()
            .and_then(|d| d.tabs.get_mut(ti))
            .and_then(|t| t.groups.get_mut(gi))
        {
            grp.visible = !grp.visible;
        }
    }

    pub fn customize_toggle_expand_tab(&mut self, id: String) {
        if !self.customize_expanded_tabs.remove(&id) {
            self.customize_expanded_tabs.insert(id);
        }
    }

    pub fn customize_toggle_expand_group(&mut self, id: String) {
        if !self.customize_expanded_groups.remove(&id) {
            self.customize_expanded_groups.insert(id);
        }
    }

    pub fn customize_add_group(&mut self) {
        let Some(draft) = self.customize_draft.as_mut() else { return };
        let ti = match self.customize_target {
            Some(CustomizeTarget::Tab(t))
            | Some(CustomizeTarget::Group(t, _))
            | Some(CustomizeTarget::GroupCmd(t, _, _)) => t,
            _ => 1.min(draft.tabs.len().saturating_sub(1)),
        };
        if let Some((t, g)) = draft.add_custom_group(ti) {
            let tab_id = draft.tabs[t].id.clone();
            self.customize_expanded_tabs.insert(tab_id);
            self.customize_target = Some(CustomizeTarget::Group(t, g));
        }
        self.customize_show_more_menu = false;
    }

    pub fn customize_add_tab(&mut self) {
        let Some(draft) = self.customize_draft.as_mut() else { return };
        let ti = draft.add_custom_tab();
        let tab_id = draft.tabs[ti].id.clone();
        self.customize_expanded_tabs.insert(tab_id);
        self.customize_target = Some(CustomizeTarget::Group(ti, 0));
        self.customize_show_more_menu = false;
    }

    pub fn execute_command(&mut self, cmd: CommandId, tx: &mut Tx) {
        match cmd {
            CommandId::Save => self.save_now(),
            CommandId::Undo => self.undo(),
            CommandId::Redo => self.redo(),
            CommandId::NewSheet => self.new_sheet(),
            CommandId::DuplicateSheet => self.duplicate_active_sheet(),
            CommandId::DeleteSheet => self.delete_active_sheet(),
            CommandId::Templates => self.open_templates_modal(),
            CommandId::SaveAsTemplate => self.save_active_as_template(),
            CommandId::ImportQfx => self.import_qfx_dialog(),
            CommandId::ExportCsv => self.export_active_csv(),
            CommandId::NewFolder => self.open_new_folder_modal(tx),
            CommandId::SyncMenu => self.open_sync_menu(),
            CommandId::SyncNow => self.sync_now(),
            CommandId::ShowSyncFolder => self.open_sync_folder(),
            CommandId::Paste => self.paste_active(),
            CommandId::Cut => self.cut_active(),
            CommandId::Copy => self.copy_active(),
            CommandId::ClearCell => self.clear_selected(),
            CommandId::ClearFormatting => self.clear_formatting_selected(),
            CommandId::FormatMenu => self.toggle_popover(PopoverKind::FormatMenu),
            CommandId::Bold => self.toggle_bold(),
            CommandId::Italic => self.toggle_italic(),
            CommandId::TextColor => self.toggle_popover(PopoverKind::TextColor),
            CommandId::FillColor => self.toggle_popover(PopoverKind::FillColor),
            CommandId::FormatCurrency => self.set_format(NumberFormat::Currency),
            CommandId::FormatPercent => self.set_format(NumberFormat::Percent),
            CommandId::FormatNumber => self.set_format(NumberFormat::Number),
            CommandId::FormatAuto => self.set_format(NumberFormat::Automatic),
            CommandId::AlignTop => self.set_valign(VAlign::Top),
            CommandId::AlignMiddle => self.set_valign(VAlign::Middle),
            CommandId::AlignBottom => self.set_valign(VAlign::Bottom),
            CommandId::AlignLeft => self.set_align(HAlign::Left),
            CommandId::AlignCenter => self.set_align(HAlign::Center),
            CommandId::AlignRight => self.set_align(HAlign::Right),
            CommandId::InsertRow => self.insert_row_at_active(),
            CommandId::DeleteRow => self.delete_row_at_active(),
            CommandId::InsertCol => self.insert_col_at_active(),
            CommandId::DeleteCol => self.delete_col_at_active(),
            CommandId::StyleHeader => self.apply_preset_style("header"),
            CommandId::StyleTotal => self.apply_preset_style("total"),
            CommandId::StyleHighlight => self.apply_preset_style("accent"),
            CommandId::StyleNote => self.apply_preset_style("note"),
            CommandId::AutoSum => self.insert_function_snippet("=SUM(D2:D8)", tx),
            CommandId::FnAverage => self.insert_function_snippet("=AVERAGE(D2:D8)", tx),
            CommandId::FnCount => self.insert_function_snippet("=COUNT(D2:D8)", tx),
            CommandId::FnMax => self.insert_function_snippet("=MAX(D2:D8)", tx),
            CommandId::FnIf => self.insert_function_snippet("=IF(D2>100, \"High\", \"Low\")", tx),
            CommandId::FnCountIf => self.insert_function_snippet("=COUNTIF(E2:E8, \"Booked\")", tx),
            CommandId::FnSumIf => self.insert_function_snippet("=SUMIF(E2:E8, \"Booked\", D2:D8)", tx),
            CommandId::FnVlookup => self.insert_function_snippet("=VLOOKUP(\"Booked\", E2:E8, 1, FALSE)", tx),
            CommandId::FnToday => self.insert_function_snippet("=TODAY()", tx),
            CommandId::FnDays => self.insert_function_snippet("=DAYS(\"Apr 18, 2027\", \"Apr 10, 2027\")", tx),
            CommandId::FunctionsMenu => self.toggle_popover(PopoverKind::FunctionsMenu),
            CommandId::ImportCsv => self.import_csv_dialog(),
            CommandId::RefreshAll => self.refresh_all_data(),
            CommandId::SortAsc => self.sort_active_col(true),
            CommandId::SortDesc => self.sort_active_col(false),
            CommandId::ToggleFilter => self.toggle_filter(),
            CommandId::ClearFilter => self.clear_filter(),
            CommandId::ReapplyFilter => self.reapply_filter(),
            CommandId::RemoveDuplicates => self.remove_duplicates_active(),
            CommandId::TextToColumns => self.text_to_columns_active(),
            CommandId::TrimSpaces => self.trim_selected(),
            CommandId::FillDown => self.fill_down_selected(),
            CommandId::DataValidation => self.toggle_popover(PopoverKind::ValidationMenu),
            CommandId::SubtotalRow => self.add_subtotal_active(),
            CommandId::FreezeHeader => self.toggle_freeze_header(),
            CommandId::FreezeFirstCol => self.toggle_freeze_first_col(),
            CommandId::ColumnStats => self.show_column_stats_toast(),
            CommandId::GroupRows => self.toggle_popover(PopoverKind::GroupMenu),
            CommandId::AutoFitCol => self.auto_fit_active_col(),
            CommandId::AutoFitAllCols => self.auto_fit_all_cols(),
            CommandId::MoveColLeft => self.move_active_col(-1),
            CommandId::MoveColRight => self.move_active_col(1),
            CommandId::ZebraStriping => self.toggle_zebra_striping(),
            CommandId::CycleGridLines => self.cycle_grid_lines(),
            CommandId::CopyWithHeaders => self.copy_active_with_headers(true),
            CommandId::FindPanel => self.toggle_find_panel(tx),
            CommandId::CondFormatMenu => self.toggle_popover(PopoverKind::CondFormatMenu),
            CommandId::ToggleSummaryFooter => self.toggle_summary_footer(),
            CommandId::ColumnChooser => self.toggle_popover(PopoverKind::ColumnChooser),
            CommandId::PageSetupMenu => self.toggle_page_setup_menu(),
            CommandId::PrintPreview => self.open_print_preview(),
            CommandId::TogglePageBreaks => self.toggle_page_breaks(),
            CommandId::SetPrintArea => self.set_print_area_from_selection(),
            CommandId::ClearPrintArea => self.clear_print_area(),
            CommandId::ExportPrintHtml => self.export_print_html(),
            CommandId::OpenReportWriter => self.open_report_writer(),
            CommandId::ImportCrystalRpt => self.import_crystal_rpt_dialog(),
            CommandId::ExportReportHtml => self.export_active_report_html(),
            CommandId::AddChart => self.add_chart_from_selection(),
            CommandId::ToggleCharts => {
                if self.workbook.active().charts.is_empty() && !self.show_charts {
                    self.add_chart_from_selection();
                } else {
                    self.toggle_charts();
                }
            }
            CommandId::ToggleSidebar => self.toggle_sidebar(),
            CommandId::RibbonFull => self.set_ribbon_mode(RibbonMode::Full),
            CommandId::RibbonIcons => self.set_ribbon_mode(RibbonMode::Icons),
            CommandId::RibbonHidden => self.set_ribbon_mode(RibbonMode::Hidden),
            CommandId::ZoomOut => self.adjust_zoom(-0.1),
            CommandId::ZoomReset => self.set_zoom(1.0),
            CommandId::ZoomIn => self.adjust_zoom(0.1),
            CommandId::MoreMenu => self.toggle_popover(PopoverKind::MoreMenu),
            CommandId::CustomizeRibbon => self.open_customize_modal(CustomizePane::Ribbon),
            CommandId::CommandPalette => self.open_command_palette(tx),
            CommandId::ToggleRadialMenu => self.toggle_radial_menu(),
            CommandId::ToggleKeyTips => self.toggle_keytips(),
            CommandId::OpenBackstage => self.open_backstage(BackstageSection::Home),
            CommandId::CheckUpdates => {
                self.open_backstage(BackstageSection::Options);
                self.check_for_updates();
            }
            CommandId::About => self.open_about_modal(),
            CommandId::BackupBinder => self.backup_binder(),
            CommandId::RestoreBinder => self.restore_binder(),
            CommandId::SpellCheck => self.spell_check_active(),
            CommandId::OnlineTemplates => {
                self.open_backstage(BackstageSection::Templates);
                self.refresh_online_templates();
            }
            CommandId::AiInstallSkill => self.ai_install_skill(),
            CommandId::ExportPdf => self.export_active_pdf(),
            CommandId::CycleTheme => self.cycle_theme_skin(),
            CommandId::ThemeSage => self.set_theme_skin(ThemeSkin::Sage),
            CommandId::ThemeBlue => self.set_theme_skin(ThemeSkin::Blue),
            CommandId::ThemeSlate => self.set_theme_skin(ThemeSkin::Slate),
            CommandId::ThemePlum => self.set_theme_skin(ThemeSkin::Plum),
            CommandId::ThemeDark => self.set_theme_skin(ThemeSkin::Dark),
        }
    }

    pub fn command_is_active(&self, cmd: CommandId) -> bool {
        let style = self.workbook.active().get_style(self.active);
        let align = self.workbook.active().effective_align(self.active);
        match cmd {
            CommandId::Bold => style.bold,
            CommandId::Italic => style.italic,
            CommandId::TextColor => self.popover == PopoverKind::TextColor,
            CommandId::FillColor => self.popover == PopoverKind::FillColor,
            CommandId::FormatMenu => self.popover == PopoverKind::FormatMenu,
            CommandId::FormatCurrency => style.format == NumberFormat::Currency,
            CommandId::FormatPercent => style.format == NumberFormat::Percent,
            CommandId::FormatNumber => style.format == NumberFormat::Number,
            CommandId::FormatAuto => style.format == NumberFormat::Automatic,
            CommandId::AlignTop => style.valign == VAlign::Top,
            CommandId::AlignMiddle => style.valign == VAlign::Middle,
            CommandId::AlignBottom => style.valign == VAlign::Bottom,
            CommandId::AlignLeft => align == HAlign::Left,
            CommandId::AlignCenter => align == HAlign::Center,
            CommandId::AlignRight => align == HAlign::Right,
            CommandId::FunctionsMenu => self.popover == PopoverKind::FunctionsMenu,
            CommandId::ToggleFilter => self.filter_enabled,
            CommandId::DataValidation => self.validation_rule != ValidationRule::None || self.popover == PopoverKind::ValidationMenu,
            CommandId::FreezeHeader => self.freeze_header,
            CommandId::FreezeFirstCol => self.freeze_first_col,
            CommandId::ZebraStriping => self.zebra_striping,
            CommandId::FindPanel => self.find_panel_open,
            CommandId::CondFormatMenu => self.popover == PopoverKind::CondFormatMenu || !self.workbook.active().cond_formats.is_empty(),
            CommandId::ToggleSummaryFooter => self.show_summary_footer,
            CommandId::ColumnChooser => self.popover == PopoverKind::ColumnChooser || !self.workbook.active().hidden_cols.is_empty(),
            CommandId::PageSetupMenu => self.popover == PopoverKind::PageSetupMenu,
            CommandId::PrintPreview => self.show_print_preview,
            CommandId::OpenReportWriter => self.show_report_writer,
            CommandId::TogglePageBreaks => self.show_page_breaks,
            CommandId::SetPrintArea => self.workbook.active().page_setup.print_area.is_some(),
            CommandId::GroupRows => self.group_by_col.is_some() || self.popover == PopoverKind::GroupMenu,
            CommandId::ToggleCharts => self.show_charts,
            CommandId::ToggleSidebar => self.sidebar_visible(),
            CommandId::RibbonFull => self.ribbon_mode == RibbonMode::Full,
            CommandId::RibbonIcons => self.ribbon_mode == RibbonMode::Icons,
            CommandId::RibbonHidden => self.ribbon_mode == RibbonMode::Hidden,
            CommandId::SyncMenu => self.sync_config.dir.is_some(),
            CommandId::MoreMenu => self.popover == PopoverKind::MoreMenu,
            _ => false,
        }
    }

    // --- Excel-style Data Tab Operations ---

    pub fn sort_active_col(&mut self, ascending: bool) {
        self.sort_col(self.active.col, ascending);
    }

    pub fn sort_col(&mut self, col: usize, ascending: bool) {
        self.push_undo();
        if self.sort_original_rows.is_none() {
            self.sort_original_rows = Some(self.workbook.active().snapshot_data_rows());
        }
        let hdr = self.workbook.active().display_text(CellPos::new(col, 0));
        let col_name = if hdr.is_empty() { crate::formula::col_to_letters(col) } else { hdr };
        self.workbook.active_mut().sort_by_column(col, ascending);
        self.sort_state = Some((col, ascending));
        self.sync_editors_from_active();
        self.persist();
        let dir = if ascending { "A–Z" } else { "Z–A" };
        self.status_toast = Some(format!("Sorted by \"{col_name}\" ({dir})"));
    }

    /// 3-state sort cycle: Unsorted -> Ascending -> Descending -> Original Order.
    pub fn cycle_sort_col(&mut self, col: usize) {
        match self.sort_state {
            Some((sc, true)) if sc == col => self.sort_col(col, false),
            Some((sc, false)) if sc == col => self.clear_sort(),
            _ => self.sort_col(col, true),
        }
    }

    pub fn clear_sort(&mut self) {
        if let Some(orig) = self.sort_original_rows.take() {
            self.push_undo();
            self.workbook.active_mut().restore_data_rows(&orig);
            self.sort_state = None;
            self.sync_editors_from_active();
            self.persist();
            self.status_toast = Some("Restored original row order".into());
        } else {
            self.sort_state = None;
        }
    }

    pub fn toggle_freeze_first_col(&mut self) {
        self.freeze_first_col = !self.freeze_first_col;
        self.status_toast = Some(if self.freeze_first_col {
            "First column pinned".into()
        } else {
            "First column unpinned".into()
        });
    }

    // ── In-Grid Find Panel (Ctrl+F) ───────────────────────────────────────────

    pub fn toggle_find_panel(&mut self, tx: &mut Tx) {
        self.find_panel_open = !self.find_panel_open;
        if self.find_panel_open {
            self.popover = PopoverKind::None;
            tx.focus("find-input", false);
        } else {
            self.find_match_idx = 0;
        }
    }

    pub fn close_find_panel(&mut self) {
        self.find_panel_open = false;
        self.find_filter_mode = false;
        self.find_match_idx = 0;
    }

    pub fn current_find_hits(&self) -> Vec<CellPos> {
        let q = self.find_query.text.trim();
        if !self.find_panel_open || q.is_empty() {
            return Vec::new();
        }
        let sheet = self.workbook.active();
        let vis_cols = sheet.visible_cols();
        let last = sheet.last_data_row();
        let rows: Vec<usize> = (0..=last)
            .filter(|&r| {
                r == 0 || !self.filter_enabled || sheet.row_passes_filters(r, &self.column_filters, &self.filter_text)
            })
            .collect();
        sheet.find_matches(q, &rows, &vis_cols)
    }

    pub fn find_step(&mut self, delta: isize) {
        let hits = self.current_find_hits();
        if hits.is_empty() {
            self.status_toast = Some("No matching cells found".into());
            return;
        }
        let len = hits.len() as isize;
        let next = (self.find_match_idx as isize + delta).rem_euclid(len) as usize;
        self.find_match_idx = next;
        let pos = hits[next];
        self.active = pos;
        self.sel_end = pos;
        self.row_page = pos.row / 100;
        self.formula_edit = TextEdit::new(self.workbook.active().get_raw(pos).to_string());
    }

    // ── Conditional Formatting ────────────────────────────────────────────────

    pub fn add_cond_rule(&mut self, kind: CondFormatKind, bg_color: Option<u32>, text_color: Option<u32>) {
        self.push_undo();
        let col = self.active.col;
        let sheet = self.workbook.active_mut();
        let next_id = sheet.cond_formats.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        sheet.cond_formats.push(CondFormatRule {
            id: next_id,
            col,
            kind,
            bg_color,
            text_color,
        });
        self.persist();
        self.status_toast = Some(format!("Added conditional format on col {}", crate::formula::col_to_letters(col)));
    }

    pub fn add_cond_threshold_rule(&mut self, greater: bool) {
        let raw = self.cond_threshold_edit.text.trim().replace(['$', ','], "");
        let Ok(thr) = raw.parse::<f64>() else {
            self.status_toast = Some("Enter a numeric threshold first".into());
            return;
        };
        if greater {
            self.add_cond_rule(CondFormatKind::GreaterThan(thr), Some(0xD9F0DC), Some(0x1B5E34));
        } else {
            self.add_cond_rule(CondFormatKind::LessThan(thr), Some(0xFBE4E4), Some(0xB42318));
        }
    }

    pub fn add_cond_contains_rule(&mut self) {
        let q = self.cond_text_edit.text.trim().to_string();
        if q.is_empty() {
            self.status_toast = Some("Enter text to match first".into());
            return;
        }
        self.add_cond_rule(CondFormatKind::Contains(q), Some(0xFDF1C2), Some(0x7C4A03));
    }

    pub fn remove_cond_rule(&mut self, id: u64) {
        self.push_undo();
        self.workbook.active_mut().cond_formats.retain(|r| r.id != id);
        self.persist();
    }

    pub fn clear_cond_rules(&mut self) {
        self.push_undo();
        self.workbook.active_mut().cond_formats.clear();
        self.persist();
        self.status_toast = Some("Cleared all conditional formats".into());
    }

    // ── Pinned Summary Footer Row ─────────────────────────────────────────────

    pub fn toggle_summary_footer(&mut self) {
        self.show_summary_footer = !self.show_summary_footer;
        if self.show_summary_footer && self.workbook.active().col_summaries.is_empty() {
            let sheet = self.workbook.active_mut();
            let last = sheet.last_data_row();
            let rows: Vec<usize> = (1..=last).collect();
            for c in 0..sheet.col_count {
                let kind = sheet.default_summary_for_col(c, &rows);
                if kind != SummaryKind::None {
                    sheet.col_summaries.insert(c, kind);
                }
            }
            self.persist();
        }
    }

    pub fn open_summary_menu(&mut self, col: usize) {
        self.summary_menu_col = col;
        self.popover = PopoverKind::SummaryMenu;
    }

    pub fn set_col_summary(&mut self, col: usize, kind: SummaryKind) {
        self.push_undo();
        let sheet = self.workbook.active_mut();
        if kind == SummaryKind::None {
            sheet.col_summaries.remove(&col);
        } else {
            sheet.col_summaries.insert(col, kind);
        }
        self.popover = PopoverKind::None;
        self.persist();
    }

    // ── Column Chooser (Show / Hide Columns) ──────────────────────────────────

    pub fn toggle_col_hidden(&mut self, col: usize) {
        let sheet = self.workbook.active_mut();
        if sheet.hidden_cols.contains(&col) {
            sheet.hidden_cols.remove(&col);
        } else if sheet.visible_cols().len() > 1 {
            sheet.hidden_cols.insert(col);
            if self.active.col == col {
                if let Some(&first_vis) = sheet.visible_cols().first() {
                    self.active.col = first_vis;
                    self.sel_end.col = first_vis;
                }
            }
        } else {
            self.status_toast = Some("At least one column must stay visible".into());
            return;
        }
        self.persist();
    }

    pub fn show_all_cols(&mut self) {
        self.workbook.active_mut().hidden_cols.clear();
        self.persist();
    }

    pub fn hide_empty_cols(&mut self) {
        let sheet = self.workbook.active_mut();
        let mut hidden = 0usize;
        for c in 0..sheet.col_count {
            if !sheet.col_has_any_data(c) && sheet.visible_cols().len() > 1 {
                sheet.hidden_cols.insert(c);
                hidden += 1;
            }
        }
        self.persist();
        self.status_toast = Some(if hidden == 0 {
            "No empty columns to hide".into()
        } else {
            format!("Hidden {hidden} empty column(s)")
        });
    }

    // ── Excel Page Scaling & Print Preview ────────────────────────────────────

    pub fn toggle_page_setup_menu(&mut self) {
        if let PageScaleMode::FitTo { width_pages, height_pages } = self.workbook.active().page_setup.scale_mode {
            if let Some(w) = width_pages { self.page_fit_w = w; }
            if let Some(h) = height_pages { self.page_fit_h = h; }
        }
        self.toggle_popover(PopoverKind::PageSetupMenu);
    }

    pub fn set_page_orientation(&mut self, orientation: PageOrientation) {
        self.workbook.active_mut().page_setup.orientation = orientation;
        self.preview_page_idx = 0;
        self.persist();
    }

    pub fn set_page_paper(&mut self, paper: PaperSize) {
        self.workbook.active_mut().page_setup.paper = paper;
        self.preview_page_idx = 0;
        self.persist();
    }

    pub fn set_page_margins(&mut self, margins: PageMargins) {
        self.workbook.active_mut().page_setup.margins = margins;
        self.preview_page_idx = 0;
        self.persist();
    }

    pub fn set_page_scale_pct(&mut self, pct: u16) {
        self.workbook.active_mut().page_setup.scale_mode =
            PageScaleMode::Percent(pct.clamp(10, 400));
        self.preview_page_idx = 0;
        self.persist();
    }

    pub fn adjust_page_scale_pct(&mut self, delta: i16) {
        let cur = match self.workbook.active().page_setup.scale_mode {
            PageScaleMode::Percent(p) => p as i16,
            PageScaleMode::FitTo { .. } => {
                let sheet = self.workbook.active();
                let vis = sheet.visible_cols();
                let rows = sheet.last_data_row() + 1;
                sheet.page_layout(&vis, rows).effective_pct() as i16
            }
        };
        let next = (cur + delta).clamp(10, 400) as u16;
        self.set_page_scale_pct(next);
    }

    pub fn set_page_fit(&mut self, width_pages: Option<u16>, height_pages: Option<u16>) {
        if let Some(w) = width_pages { self.page_fit_w = w.clamp(1, 50); }
        if let Some(h) = height_pages { self.page_fit_h = h.clamp(1, 50); }
        self.workbook.active_mut().page_setup.scale_mode = PageScaleMode::FitTo {
            width_pages: width_pages.map(|v| v.clamp(1, 50)),
            height_pages: height_pages.map(|v| v.clamp(1, 50)),
        };
        self.preview_page_idx = 0;
        self.persist();
    }

    pub fn adjust_page_fit_w(&mut self, delta: i16) {
        let next = (self.page_fit_w as i16 + delta).clamp(1, 50) as u16;
        self.page_fit_w = next;
        let cur_h = match self.workbook.active().page_setup.scale_mode {
            PageScaleMode::FitTo { height_pages, .. } => height_pages,
            _ => Some(self.page_fit_h),
        };
        self.set_page_fit(Some(next), cur_h);
    }

    pub fn adjust_page_fit_h(&mut self, delta: i16) {
        let next = (self.page_fit_h as i16 + delta).clamp(1, 50) as u16;
        self.page_fit_h = next;
        let cur_w = match self.workbook.active().page_setup.scale_mode {
            PageScaleMode::FitTo { width_pages, .. } => width_pages,
            _ => Some(self.page_fit_w),
        };
        self.set_page_fit(cur_w, Some(next));
    }

    pub fn toggle_page_gridlines(&mut self) {
        let sh = self.workbook.active_mut();
        sh.page_setup.show_gridlines = !sh.page_setup.show_gridlines;
        self.persist();
    }

    pub fn toggle_page_repeat_header(&mut self) {
        let sh = self.workbook.active_mut();
        sh.page_setup.repeat_header_row = !sh.page_setup.repeat_header_row;
        self.persist();
    }

    pub fn toggle_page_breaks(&mut self) {
        self.show_page_breaks = !self.show_page_breaks;
        self.status_toast = Some(if self.show_page_breaks {
            "Showing dashed page break lines".into()
        } else {
            "Page break lines hidden".into()
        });
    }

    pub fn set_print_area_from_selection(&mut self) {
        let (a, b) = self.selected_bounds();
        self.workbook.active_mut().page_setup.print_area = Some((a, b));
        self.preview_page_idx = 0;
        self.persist();
        let lbl = self.workbook.active().page_setup.print_area_a1().unwrap_or_default();
        self.status_toast = Some(format!("Print area set to {lbl}"));
    }

    pub fn clear_print_area(&mut self) {
        self.workbook.active_mut().page_setup.print_area = None;
        self.preview_page_idx = 0;
        self.persist();
        self.status_toast = Some("Print area cleared (printing entire sheet)".into());
    }

    /// Returns `(visible_cols, visible_rows)` filtered by AutoFilter, Find Filter,
    /// hidden columns, and the active `page_setup.print_area` (if set).
    pub fn effective_print_bounds(&self) -> (Vec<usize>, Vec<usize>) {
        let sheet = self.workbook.active();
        let mut vis_cols = sheet.visible_cols();
        let last = sheet.last_data_row();
        let mut vis_rows: Vec<usize> = (0..=last)
            .filter(|&r| {
                r == 0
                    || ((!self.filter_enabled
                        || sheet.row_passes_filters(r, &self.column_filters, &self.filter_text))
                        && (!self.find_filter_mode
                            || sheet.row_matches_find(r, &self.find_query.text, &vis_cols)))
            })
            .collect();
        if let Some((a, b)) = sheet.page_setup.print_area {
            vis_cols.retain(|&c| c >= a.col && c <= b.col);
            vis_rows.retain(|&r| r >= a.row && r <= b.row);
            if vis_cols.is_empty() {
                vis_cols = (a.col..=b.col.min(sheet.col_count.saturating_sub(1))).collect();
            }
            if vis_rows.is_empty() {
                vis_rows = (a.row..=b.row.min(sheet.row_count.saturating_sub(1))).collect();
            }
        }
        (vis_cols, vis_rows)
    }

    pub fn open_print_preview(&mut self) {
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_print_preview = true;
        self.preview_page_idx = 0;
    }

    pub fn close_print_preview(&mut self) {
        self.show_print_preview = false;
    }

    // ── Banded Report Writer (Crystal + DevExpress inspired) ──────────────────

    pub fn open_report_writer(&mut self) {
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_print_preview = false;
        if self.workbook.active().reports.is_empty() {
            let rep = create_report_from_template(1, ReportTemplateKind::IncomeStatement, self.workbook.active());
            self.workbook.active_mut().reports.push(rep);
            self.persist();
        }
        self.active_report_idx = self.active_report_idx.min(self.workbook.active().reports.len().saturating_sub(1));
        if self.report_sql_edit.text.trim().is_empty() {
            let def_sql = crate::syntax::default_sql_for_sheet(self.workbook.active());
            self.report_sql_edit = TextEdit::new(def_sql);
        }
        self.report_page_idx = 0;
        self.show_report_writer = true;
    }

    pub fn set_sql_preset(&mut self, preset: &str) {
        let sheet = self.workbook.active();
        let sql = match preset {
            "all" => format!("-- All rows from {}\nSELECT *\nFROM \"{}\"", sheet.title, sheet.title),
            "top5" => {
                let col = sheet.display_text(CellPos::new(1, 0)).trim().to_string();
                let ord = if col.is_empty() { "B".to_string() } else { col };
                format!("-- Top 5 by {ord}\nSELECT *\nFROM \"{}\"\nORDER BY {ord} DESC\nLIMIT 5", sheet.title)
            }
            "agg" => {
                let col = sheet.display_text(CellPos::new(1, 0)).trim().to_string();
                let c = if col.is_empty() { "B".to_string() } else { col };
                format!("-- Aggregate summary\nSELECT COUNT(*) AS Rows, SUM({c}) AS Total, AVG({c}) AS Average, MIN({c}) AS Low, MAX({c}) AS High\nFROM \"{}\"", sheet.title)
            }
            _ => crate::syntax::default_sql_for_sheet(sheet),
        };
        self.report_sql_edit = TextEdit::new(sql);
        self.report_mode = ReportMode::Sql;
    }

    pub fn close_report_writer(&mut self) {
        self.show_report_writer = false;
    }

    pub fn new_report(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_print_preview = false;
        let next_id = self
            .workbook
            .active()
            .reports
            .iter()
            .map(|r| r.id)
            .max()
            .unwrap_or(0)
            + 1;
        let mut rep = create_report_from_template(next_id, ReportTemplateKind::IncomeStatement, self.workbook.active());
        if next_id > 1 {
            rep.title = format!("Report {next_id}");
        }
        self.workbook.active_mut().reports.push(rep);
        self.active_report_idx = self.workbook.active().reports.len().saturating_sub(1);
        if self.report_sql_edit.text.trim().is_empty() {
            let def_sql = crate::syntax::default_sql_for_sheet(self.workbook.active());
            self.report_sql_edit = TextEdit::new(def_sql);
        }
        self.report_page_idx = 0;
        self.report_sel_band = Some(1);
        self.report_sel_ctrl = None;
        self.report_mode = ReportMode::Design;
        self.show_report_writer = true;
        self.persist();
    }

    pub fn active_report(&self) -> Option<&ReportDef> {
        let reps = &self.workbook.active().reports;
        reps.get(self.active_report_idx).or_else(|| reps.first())
    }

    fn active_report_mut(&mut self) -> Option<&mut ReportDef> {
        let idx = self.active_report_idx;
        let reps = &mut self.workbook.active_mut().reports;
        if idx < reps.len() {
            Some(&mut reps[idx])
        } else {
            reps.first_mut()
        }
    }

    pub fn switch_report_template(&mut self, template: ReportTemplateKind) {
        let id = self.active_report().map(|r| r.id).unwrap_or(1);
        let rep = create_report_from_template(id, template, self.workbook.active());
        if let Some(slot) = self.active_report_mut() {
            *slot = rep;
        } else {
            self.workbook.active_mut().reports.push(rep);
        }
        self.report_page_idx = 0;
        self.report_sel_band = Some(1);
        self.report_sel_ctrl = None;
        self.persist();
    }

    pub fn cycle_report_group_col(&mut self) {
        let max_col = self.workbook.active().col_count.min(6);
        if let Some(rep) = self.active_report_mut() {
            rep.group_by_col = match rep.group_by_col {
                None => Some(0),
                Some(c) if c + 1 < max_col => Some(c + 1),
                Some(_) => None,
            };
            let has_grp = rep.group_by_col.is_some();
            for b in &mut rep.bands {
                if matches!(b.kind, crate::report::BandKind::GroupHeader | crate::report::BandKind::GroupFooter) {
                    b.visible = has_grp;
                }
            }
        }
        self.report_page_idx = 0;
        self.persist();
    }

    pub fn toggle_report_orientation(&mut self) {
        if let Some(rep) = self.active_report_mut() {
            rep.orientation = match rep.orientation {
                PageOrientation::Portrait => PageOrientation::Landscape,
                PageOrientation::Landscape => PageOrientation::Portrait,
            };
        }
        self.persist();
    }

    pub fn set_report_accent(&mut self, hex: u32) {
        if let Some(rep) = self.active_report_mut() {
            rep.accent_color = hex;
            for b in &mut rep.bands {
                if b.kind == crate::report::BandKind::PageHeader {
                    b.bg = Some(hex);
                }
            }
        }
        self.persist();
    }

    pub fn report_page_step(&mut self, delta: isize, total_pages: usize) {
        if total_pages == 0 {
            self.report_page_idx = 0;
            return;
        }
        let next = (self.report_page_idx as isize + delta).clamp(0, total_pages as isize - 1);
        self.report_page_idx = next as usize;
    }

    pub fn apply_report_param(&mut self) {
        let val = self.report_param_edit.text.clone();
        if let Some(rep) = self.active_report_mut() {
            if let Some(p) = rep.parameters.first_mut() {
                p.value = val;
            }
        }
        self.report_page_idx = 0;
        self.persist();
    }

    pub fn clear_report_param(&mut self) {
        self.report_param_edit = TextEdit::new("");
        self.apply_report_param();
    }

    pub fn select_report_band(&mut self, band_id: u64) {
        self.report_sel_band = Some(band_id);
        self.report_sel_ctrl = None;
    }

    pub fn select_report_control(&mut self, band_id: u64, ctrl_id: u64) {
        self.report_sel_band = Some(band_id);
        self.report_sel_ctrl = Some((band_id, ctrl_id));
    }

    pub fn toggle_report_band_visible(&mut self, band_id: u64) {
        if let Some(rep) = self.active_report_mut() {
            if let Some(b) = rep.bands.iter_mut().find(|b| b.id == band_id) {
                b.visible = !b.visible;
            }
        }
        self.persist();
    }

    pub fn add_report_control(&mut self, kind: ReportControlKind) {
        let target_band = self.report_sel_band.unwrap_or(1);
        if let Some(rep) = self.active_report_mut() {
            let next_id = rep
                .bands
                .iter()
                .flat_map(|b| b.controls.iter().map(|c| c.id))
                .max()
                .unwrap_or(0)
                + 1;
            if let Some(b) = rep.bands.iter_mut().find(|b| b.id == target_band) {
                b.controls.push(ReportControl {
                    id: next_id,
                    kind,
                    w_pct: 25.0,
                    x: 0.0,
                    y: 0.0,
                    w: 120.0,
                    h: 24.0,
                    bold: false,
                    italic: false,
                    font_size: 10.0,
                    align: HAlign::Left,
                    color: None,
                    bg: None,
                    suppress_if: String::new(),
                    color_if_positive: None,
                    color_if_negative: None,
                });
                self.report_sel_ctrl = Some((target_band, next_id));
            }
        }
        self.persist();
    }

    pub fn delete_selected_report_control(&mut self) {
        let Some((bid, cid)) = self.report_sel_ctrl else {
            return;
        };
        if let Some(rep) = self.active_report_mut() {
            if let Some(b) = rep.bands.iter_mut().find(|b| b.id == bid) {
                b.controls.retain(|c| c.id != cid);
            }
        }
        self.report_sel_ctrl = None;
        self.persist();
    }

    pub fn export_report_vector_pdf(&mut self) {
        let Some(rep) = self.active_report().cloned() else {
            return;
        };
        let sheet = self.workbook.active();
        let rows: Vec<usize> = (1..sheet.row_count).collect();
        let pdf_bytes = crate::report_engine::render_vector_report_pdf(&rep, sheet, &rows);
        let fname = format!("{}-report.pdf", crate::platform::sanitize_filename(&rep.title));
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Vector Report PDF to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, pdf_bytes) {
            Ok(()) => self.status_toast = Some(format!("Exported vector PDF to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Vector PDF export failed: {e}")),
        }
    }

    pub fn toggle_report_snap_grid(&mut self) {
        if let Some(rep) = self.active_report_mut() {
            rep.snap_to_grid = !rep.snap_to_grid;
            let on = rep.snap_to_grid;
            self.status_toast = Some(if on { "Snap-to-grid ON".into() } else { "Snap-to-grid OFF".into() });
        }
        self.persist();
    }

    pub fn add_report_running_total(&mut self) {
        let col = self.active.col;
        if let Some(rep) = self.active_report_mut() {
            let id = rep.running_totals.iter().map(|r| r.id).max().unwrap_or(0) + 1;
            let reset = rep
                .groups
                .first()
                .map(|g| crate::report::RunningTotalReset::OnGroup(g.col))
                .unwrap_or(crate::report::RunningTotalReset::Never);
            rep.running_totals.push(crate::report::RunningTotalDef {
                id,
                name: format!("RT_{id}"),
                col,
                agg: crate::report::ReportAgg::Sum,
                reset,
            });
            self.status_toast = Some(format!("Added Running Total RT_{id}"));
        }
        self.persist();
    }

    pub fn add_nested_report_group(&mut self) {
        let col = self.active.col;
        if let Some(rep) = self.active_report_mut() {
            if !rep.groups.iter().any(|g| g.col == col) {
                rep.groups.push(crate::report::GroupSpec {
                    col,
                    descending: false,
                    new_page_before: false,
                    keep_together: true,
                });
                let lvl = rep.groups.len();
                self.status_toast = Some(format!("Added nested group GH{lvl} on col {}", col + 1));
            }
        }
        self.persist();
    }

    pub fn suggest_report_joins_from_udm(&mut self) {
        let suggested: Vec<crate::report::ReportJoin> = self
            .workbook
            .sheets
            .iter()
            .filter_map(|s| s.udm.as_ref())
            .flat_map(crate::report_engine::suggest_joins_from_udm)
            .collect();
        if suggested.is_empty() {
            self.status_toast = Some("No UDM foreign-key relations found to suggest joins.".into());
            return;
        }
        let n = suggested.len();
        if let Some(rep) = self.active_report_mut() {
            rep.joins = suggested;
        }
        self.status_toast = Some(format!("Added {n} SQL JOIN(s) from UDM relations."));
        self.persist();
    }

    pub fn nudge_selected_report_control(&mut self, dx: f32, dy: f32, dw: f32, dh: f32) {
        let Some((bid, cid)) = self.report_sel_ctrl else {
            return;
        };
        let Some(rep) = self.active_report_mut() else {
            return;
        };
        let step = if rep.snap_to_grid && rep.grid_size > 0.0 {
            rep.grid_size
        } else {
            1.0
        };
        let snap = |v: f32| (v / step).round() * step;
        if let Some(b) = rep.bands.iter_mut().find(|b| b.id == bid) {
            if let Some(ctrl) = b.controls.iter_mut().find(|c| c.id == cid) {
                ctrl.x = snap((ctrl.x + dx).max(0.0));
                ctrl.y = snap((ctrl.y + dy).max(0.0));
                ctrl.w = snap((ctrl.w + dw).max(24.0));
                ctrl.h = snap((ctrl.h + dh).max(16.0));
                self.status_toast = Some(format!(
                    "Control: ({:.0}, {:.0}) {:.0}×{:.0}",
                    ctrl.x, ctrl.y, ctrl.w, ctrl.h
                ));
            }
        }
        self.persist();
    }

    pub fn cycle_selected_barcode_kind(&mut self) {
        let Some((bid, cid)) = self.report_sel_ctrl else {
            return;
        };
        use crate::barcode::BarcodeKind;
        const ALL: [BarcodeKind; 10] = [
            BarcodeKind::Code39,
            BarcodeKind::Code128,
            BarcodeKind::QrCode,
            BarcodeKind::Ean13,
            BarcodeKind::UpcA,
            BarcodeKind::Itf14,
            BarcodeKind::Codabar,
            BarcodeKind::DataMatrix,
            BarcodeKind::Pdf417,
            BarcodeKind::Aztec,
        ];
        if let Some(rep) = self.active_report_mut() {
            if let Some(b) = rep.bands.iter_mut().find(|b| b.id == bid) {
                if let Some(ctrl) = b.controls.iter_mut().find(|c| c.id == cid) {
                    if let crate::report::ReportControlKind::Barcode { kind, .. } = &mut ctrl.kind {
                        let idx = ALL.iter().position(|k| k == kind).unwrap_or(0);
                        *kind = ALL[(idx + 1) % ALL.len()];
                        self.status_toast = Some(format!("Barcode format: {}", kind.label()));
                    }
                }
            }
        }
        self.persist();
    }

    pub fn update_selected_barcode_value(&mut self) {
        let Some((bid, cid)) = self.report_sel_ctrl else {
            return;
        };
        let val = self.report_formula_edit.text.trim().to_string();
        if val.is_empty() {
            self.status_toast = Some("Enter a barcode value in the formula box first.".into());
            return;
        }
        if let Some(rep) = self.active_report_mut() {
            if let Some(b) = rep.bands.iter_mut().find(|b| b.id == bid) {
                if let Some(ctrl) = b.controls.iter_mut().find(|c| c.id == cid) {
                    if let crate::report::ReportControlKind::Barcode { value, .. } = &mut ctrl.kind {
                        *value = val;
                        self.status_toast = Some("Updated barcode value.".into());
                    }
                }
            }
        }
        self.persist();
    }

    /// Exports an encrypted backup envelope using `crate::crypto` (ChaCha20 + HMAC-SHA256)
    /// with restrictive `0o600` permissions on Unix.
    pub fn export_encrypted_backup(&mut self, passphrase: &str) {
        if passphrase.trim().is_empty() {
            self.status_toast = Some("Enter a passphrase before saving an encrypted backup.".into());
            return;
        }
        let Ok(json) = serde_json::to_string_pretty(&self.workbook) else {
            self.status_toast = Some("Could not serialize workbook.".into());
            return;
        };
        let envelope = match crate::crypto::encrypt_text(&json, passphrase) {
            Ok(e) => e,
            Err(err) => {
                self.status_toast = Some(format!("Encryption failed: {err}"));
                return;
            }
        };
        let Ok(Some(dir)) = crate::platform::pick_folder("Save encrypted backup to folder") else {
            return;
        };
        let path = dir.join("omabinder-backup.enc");
        let write_res = {
            use std::io::Write;
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            opts.open(&path).and_then(|mut f| f.write_all(envelope.as_bytes()))
        };
        match write_res {
            Ok(()) => self.status_toast = Some(format!("Saved encrypted backup to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Backup write failed: {e}")),
        }
    }

    /// Restores a workbook from an encrypted `.enc` backup file.
    pub fn import_encrypted_backup(&mut self, passphrase: &str) {
        if passphrase.trim().is_empty() {
            self.status_toast = Some("Enter the backup passphrase first.".into());
            return;
        }
        let Ok(Some(path)) = crate::platform::pick_file(
            "Open encrypted Omabinder backup",
            &[("Encrypted backup", &["enc"])],
        ) else {
            return;
        };
        let raw = match std::fs::read_to_string(&path) {
            Ok(r) => r,
            Err(e) => {
                self.status_toast = Some(format!("Could not read backup: {e}"));
                return;
            }
        };
        if !crate::crypto::is_encrypted(&raw) {
            self.status_toast = Some("Selected file is not an encrypted Omabinder backup (.enc).".into());
            return;
        }
        let json = match crate::crypto::decrypt_text(&raw, passphrase) {
            Ok(j) => j,
            Err(e) => {
                self.status_toast = Some(format!("Decrypt failed: {e}"));
                return;
            }
        };
        let wb: Workbook = match serde_json::from_str(&json) {
            Ok(w) => w,
            Err(e) => {
                self.status_toast = Some(format!("Invalid backup workbook JSON: {e}"));
                return;
            }
        };
        self.push_undo();
        self.workbook = wb;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(format!("Restored encrypted backup from {}", path.display()));
    }

    pub fn start_collab_host(&mut self) {
        let key = self.collab_room_key.text.trim().to_string();
        if key.is_empty() {
            self.status_toast = Some("Enter a room passphrase/key first.".into());
            return;
        }
        let Some(waker) = self.collab_waker.clone() else {
            self.status_toast = Some("Collab waker not initialized.".into());
            return;
        };
        let name = self.collab_name.text.trim();
        if !name.is_empty() {
            self.collab.display_name = name.to_string();
        }
        let bind = format!("0.0.0.0:{}", crate::collab::DEFAULT_LAN_PORT);
        match crate::collab::start_lan_host(&bind, key, waker) {
            Ok((handle, addr)) => {
                self.collab.handle = Some(handle);
                self.collab.status = crate::collab::CollabStatus::Hosting(addr.clone());
                self.status_toast = Some(format!("Live Share hosting on {addr}"));
                self.broadcast_collab_presence(false);
            }
            Err(e) => {
                self.collab.status = crate::collab::CollabStatus::Error(e.clone());
                self.status_toast = Some(e);
            }
        }
    }

    pub fn join_collab_room(&mut self) {
        let key = self.collab_room_key.text.trim().to_string();
        let addr = self.collab_host_addr.text.trim().to_string();
        if key.is_empty() || addr.is_empty() {
            self.status_toast = Some("Enter both host address and room key.".into());
            return;
        }
        let Some(waker) = self.collab_waker.clone() else {
            self.status_toast = Some("Collab waker not initialized.".into());
            return;
        };
        let name = self.collab_name.text.trim();
        if !name.is_empty() {
            self.collab.display_name = name.to_string();
        }
        match crate::collab::connect_lan_peer(&addr, key, waker) {
            Ok(handle) => {
                self.collab.handle = Some(handle);
                self.collab.status = crate::collab::CollabStatus::Connected(addr.clone());
                self.status_toast = Some(format!("Joined Live Share room at {addr}"));
                self.broadcast_collab_presence(false);
            }
            Err(e) => {
                self.collab.status = crate::collab::CollabStatus::Error(e.clone());
                self.status_toast = Some(e);
            }
        }
    }

    pub fn stop_collab(&mut self) {
        if let Some(h) = self.collab.handle.take() {
            let _ = h.tx.send(crate::collab::CollabMsg::Leave {
                user_id: self.collab.user_id.clone(),
            });
        }
        self.collab.peers.clear();
        self.collab.status = crate::collab::CollabStatus::Offline;
        self.status_toast = Some("Live Share stopped.".into());
    }

    pub fn copy_collab_invite(&mut self) {
        let room = self.collab_host_addr.text.trim();
        let key = self.collab_room_key.text.trim();
        if room.is_empty() || key.is_empty() {
            self.status_toast = Some("Enter host address and room key first.".into());
            return;
        }
        let link = crate::collab::format_invite_link(room, key);
        if crate::platform::clipboard_write(&link) {
            self.status_toast = Some("Copied E2E Live Share invite link.".into());
        } else {
            self.status_toast = Some(format!("Invite link: {link}"));
        }
    }

    pub fn broadcast_collab_presence(&mut self, typing: bool) {
        let Some(h) = self.collab.handle.as_ref() else { return };
        let msg = crate::collab::CollabMsg::Presence(crate::collab::PeerPresence {
            user_id: self.collab.user_id.clone(),
            name: self.collab.display_name.clone(),
            color: self.collab.color,
            sheet_id: self.workbook.active().id,
            cell: Some((self.active.col, self.active.row)),
            text_cursor: None,
            pointer: None,
            typing,
            last_seen_ms: crate::collab::now_ms(),
        });
        let _ = h.tx.send(msg);
    }

    pub fn poll_collab(&mut self) -> bool {
        let mut events = Vec::new();
        if let Some(h) = self.collab.handle.as_ref() {
            while let Ok(ev) = h.rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return false;
        }
        let mut dirty = false;
        for ev in events {
            match ev {
                crate::collab::CollabEvent::Status(st) => {
                    self.collab.status = st;
                    dirty = true;
                }
                crate::collab::CollabEvent::Msg(msg) => {
                    match msg {
                        crate::collab::CollabMsg::Presence(mut p) => {
                            if p.user_id != self.collab.user_id {
                                p.last_seen_ms = crate::collab::now_ms();
                                self.collab.peers.insert(p.user_id.clone(), p);
                                dirty = true;
                            }
                        }
                        crate::collab::CollabMsg::CellEdit(edit) => {
                            if edit.user_id != self.collab.user_id {
                                let k = (edit.sheet_id, edit.col, edit.row);
                                let prev = self.collab.cell_clocks.get(&k);
                                let wins = prev.is_none_or(|(ts, uid)| edit.wins_over(*ts, uid));
                                if wins {
                                    self.collab.cell_clocks.insert(k, (edit.ts, edit.user_id.clone()));
                                    self.collab.lamport = self.collab.lamport.max(edit.ts + 1);
                                    if let Some(sh) = self.workbook.sheets.iter_mut().find(|s| s.id == edit.sheet_id) {
                                        sh.set_raw(CellPos::new(edit.col, edit.row), edit.raw);
                                        sh.recalc();
                                        dirty = true;
                                    }
                                }
                            }
                        }
                        crate::collab::CollabMsg::Leave { user_id } => {
                            if self.collab.peers.remove(&user_id).is_some() {
                                dirty = true;
                            }
                        }
                    }
                }
            }
        }
        self.collab.prune_stale(30_000);
        dirty
    }

    fn export_downloads_path(&self, filename: &str) -> Option<PathBuf> {
        let mut dir = downloads_dir()?;
        if !dir.exists() {
            dir.pop();
        }
        Some(dir.join(filename))
    }

    pub fn export_report_json(&mut self) {
        let Some(rep) = self.active_report() else { return };
        let safe: String = rep
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
            .collect();
        let Ok(json) = serde_json::to_string_pretty(rep) else { return };
        if let Some(path) = self.export_downloads_path(&format!("{safe}.nsreport.json")) {
            match std::fs::write(&path, json) {
                Ok(()) => self.status_toast = Some(format!("Saved report JSON to {}", path.display())),
                Err(e) => self.status_toast = Some(format!("Save failed: {e}")),
            }
        }
    }

    pub fn export_active_report_html(&mut self) {
        let Some(rep) = self.active_report().cloned() else { return };
        let virt = self.effective_report_sheet_owned();
        let rendered = build_report_pages(&rep, &virt, &self.report_find_edit.text, 24);
        let html = export_report_html(&rep, &virt, &rendered);
        let safe: String = rep
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
            .collect();
        if let Some(path) = self.export_downloads_path(&format!("{safe}.html")) {
            match std::fs::write(&path, html) {
                Ok(()) => self.status_toast = Some(format!("Exported report HTML to {}", path.display())),
                Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
            }
        }
    }

    // ── External Data Sources (SQLite, SQL Server, Postgres, MySQL, ODBC, REST) ──

    pub fn effective_report_sheet_owned(&self) -> Sheet {
        if let Some(ds) = &self.active_ext_dataset {
            if ds.error.is_none() && !ds.columns.is_empty() {
                return dataset_to_virtual_sheet(ds, self.workbook.active().id);
            }
        }
        self.workbook.active().clone()
    }

    pub fn active_ds_name(&self) -> String {
        if let Some(id) = self.active_data_source_id {
            if let Some(cfg) = self.data_sources.iter().find(|d| d.id == id) {
                return format!("{} ({})", cfg.name, cfg.kind.label());
            }
        }
        format!("Sheet: {}", self.workbook.active().title)
    }

    pub fn open_data_sources_modal(&mut self) {
        self.show_ds_modal = true;
        self.ds_status_msg = None;
        self.ds_status_err = false;
        if let Some(id) = self.ds_selected_id.or(self.active_data_source_id).or_else(|| self.data_sources.first().map(|d| d.id)) {
            self.load_ds_draft_from_id(id);
        }
    }

    pub fn close_data_sources_modal(&mut self) {
        self.show_ds_modal = false;
    }

    fn load_ds_draft_from_id(&mut self, id: u64) {
        if let Some(cfg) = self.data_sources.iter().find(|d| d.id == id).cloned() {
            let pw = self.ds_passwords.get(&id).cloned().unwrap_or_default();
            self.ds_selected_id = Some(id);
            self.ds_kind = cfg.kind;
            self.ds_name_edit = TextEdit::new(cfg.name);
            self.ds_target_edit = TextEdit::new(cfg.target);
            self.ds_db_edit = TextEdit::new(cfg.database);
            self.ds_user_edit = TextEdit::new(cfg.username);
            self.ds_pass_edit = TextEdit::new(pw);
        }
    }

    pub fn select_ds_profile(&mut self, id: u64) {
        self.ds_status_msg = None;
        self.ds_status_err = false;
        self.load_ds_draft_from_id(id);
    }

    pub fn set_ds_draft_kind(&mut self, kind: DataSourceKind) {
        self.ds_kind = kind;
        self.ds_status_msg = None;
        if self.ds_target_edit.text.trim().is_empty() {
            let def = DataSourceConfig::default_new(0, kind);
            self.ds_target_edit = TextEdit::new(def.target);
        }
        if self.ds_name_edit.text.trim().is_empty() {
            self.ds_name_edit = TextEdit::new(format!("{} Source", kind.label()));
        }
    }

    pub fn new_ds_profile(&mut self, kind: DataSourceKind) {
        let next_id = self.data_sources.iter().map(|d| d.id).max().unwrap_or(0) + 1;
        let cfg = DataSourceConfig::default_new(next_id, kind);
        self.data_sources.push(cfg);
        DataSourceConfig::save_all(&self.data_sources);
        self.load_ds_draft_from_id(next_id);
        self.ds_status_msg = Some(format!("Created new {} profile", kind.label()));
        self.ds_status_err = false;
    }

    pub fn delete_selected_ds(&mut self) {
        let Some(id) = self.ds_selected_id else { return };
        self.data_sources.retain(|d| d.id != id);
        self.ds_passwords.remove(&id);
        if self.active_data_source_id == Some(id) {
            self.active_data_source_id = None;
            self.active_ext_dataset = None;
            self.active_ext_tables.clear();
        }
        DataSourceConfig::save_all(&self.data_sources);
        self.ds_selected_id = self.data_sources.first().map(|d| d.id);
        if let Some(nid) = self.ds_selected_id {
            self.load_ds_draft_from_id(nid);
        }
        self.ds_status_msg = Some("Connection removed".into());
        self.ds_status_err = false;
    }

    fn current_ds_draft(&mut self) -> (DataSourceConfig, String) {
        let id = self.ds_selected_id.unwrap_or_else(|| {
            self.data_sources.iter().map(|d| d.id).max().unwrap_or(0) + 1
        });
        let cfg = DataSourceConfig {
            id,
            name: if self.ds_name_edit.text.trim().is_empty() {
                format!("{} Source", self.ds_kind.label())
            } else {
                self.ds_name_edit.text.trim().to_string()
            },
            kind: self.ds_kind,
            target: self.ds_target_edit.text.trim().to_string(),
            database: self.ds_db_edit.text.trim().to_string(),
            username: self.ds_user_edit.text.trim().to_string(),
            trust_cert: true,
            max_rows: 500,
        };
        let pw = self.ds_pass_edit.text.clone();
        (cfg, pw)
    }

    pub fn save_ds_draft(&mut self) -> DataSourceConfig {
        let (cfg, pw) = self.current_ds_draft();
        let id = cfg.id;
        if let Some(slot) = self.data_sources.iter_mut().find(|d| d.id == id) {
            *slot = cfg.clone();
        } else {
            self.data_sources.push(cfg.clone());
        }
        self.ds_selected_id = Some(id);
        self.ds_passwords.insert(id, pw);
        DataSourceConfig::save_all(&self.data_sources);
        cfg
    }

    pub fn pick_ds_file_dialog(&mut self) {
        let (title, filter, mac) = match self.ds_kind {
            DataSourceKind::Sqlite => (
                "Select SQLite Database",
                "SQLite databases",
                &["db", "sqlite", "sqlite3"][..],
            ),
            _ => (
                "Select JSON or CSV File",
                "Data files",
                &["json", "csv"][..],
            ),
        };
        if let Some(path) = Self::pick_file_dialog(title, filter, mac) {
            self.ds_target_edit = TextEdit::new(path.to_string_lossy().into_owned());
        }
    }

    pub fn test_ds_draft(&mut self) {
        let cfg = self.save_ds_draft();
        let pw = self.ds_passwords.get(&cfg.id).cloned().unwrap_or_default();
        match ds_test_connection(&cfg, &pw, self.workbook.active()) {
            Ok(msg) => {
                self.ds_status_msg = Some(msg);
                self.ds_status_err = false;
            }
            Err(e) => {
                self.ds_status_msg = Some(e);
                self.ds_status_err = true;
            }
        }
    }

    pub fn connect_and_bind_ds(&mut self) {
        let cfg = self.save_ds_draft();
        let pw = self.ds_passwords.get(&cfg.id).cloned().unwrap_or_default();
        if cfg.kind == DataSourceKind::WorkbookSheet {
            self.bind_active_sheet_to_report();
            self.show_ds_modal = false;
            return;
        }
        if cfg.kind == DataSourceKind::RestJsonCsv {
            let ds = ds_run_query(&cfg, &pw, "", self.workbook.active());
            if let Some(err) = ds.error {
                self.ds_status_msg = Some(err);
                self.ds_status_err = true;
                return;
            }
            self.active_ext_tables = vec![SchemaTable {
                name: cfg.name.clone(),
                columns: ds.columns.clone(),
            }];
            self.active_data_source_id = Some(cfg.id);
            self.active_ext_dataset = Some(ds);
            self.show_ds_modal = false;
            self.report_page_idx = 0;
            self.status_toast = Some(format!("Connected report to {}", cfg.name));
            return;
        }
        match ds_list_tables(&cfg, &pw, self.workbook.active()) {
            Ok(tables) => {
                let first_sql = tables.first().map(|t| {
                    if cfg.kind == DataSourceKind::SqlServer {
                        format!("SELECT TOP 200 * FROM {}", t.name)
                    } else {
                        format!("SELECT * FROM {} LIMIT 200", t.name)
                    }
                });
                self.active_ext_tables = tables;
                self.active_data_source_id = Some(cfg.id);
                if let Some(sql) = first_sql {
                    self.report_sql_edit = TextEdit::new(sql.clone());
                    let ds = ds_run_query(&cfg, &pw, &sql, self.workbook.active());
                    self.active_ext_dataset = if ds.error.is_none() { Some(ds) } else { None };
                }
                self.show_ds_modal = false;
                self.report_mode = ReportMode::Sql;
                self.status_toast = Some(format!("Connected {} ({} table(s))", cfg.name, self.active_ext_tables.len()));
            }
            Err(e) => {
                self.ds_status_msg = Some(e);
                self.ds_status_err = true;
            }
        }
    }

    pub fn bind_active_sheet_to_report(&mut self) {
        self.active_data_source_id = None;
        self.active_ext_dataset = None;
        self.active_ext_tables.clear();
        self.report_sql_edit = TextEdit::new(crate::syntax::default_sql_for_sheet(self.workbook.active()));
        self.report_page_idx = 0;
        self.status_toast = Some("Report bound to active sheet".into());
    }

    pub fn load_ds_table_to_report(&mut self, table_name: String) {
        let Some(id) = self.active_data_source_id else { return };
        let Some(cfg) = self.data_sources.iter().find(|d| d.id == id).cloned() else { return };
        let pw = self.ds_passwords.get(&id).cloned().unwrap_or_default();
        let sql = if cfg.kind == DataSourceKind::SqlServer {
            format!("SELECT TOP 200 * FROM {table_name}")
        } else {
            format!("SELECT * FROM {table_name} LIMIT 200")
        };
        self.report_sql_edit = TextEdit::new(sql.clone());
        let mut ds = ds_run_query(&cfg, &pw, &sql, self.workbook.active());
        ds.table_name = table_name.clone();
        if let Some(err) = ds.error {
            self.status_toast = Some(err);
        } else {
            let n = ds.rows.len();
            self.active_ext_dataset = Some(ds);
            self.report_page_idx = 0;
            self.status_toast = Some(format!("Loaded {n} row(s) from {table_name}"));
        }
    }

    pub fn run_report_sql_query(&mut self) {
        let sql = self.report_sql_edit.text.clone();
        let Some(id) = self.active_data_source_id else {
            let res = crate::syntax::execute_sql_query(&sql, self.workbook.active());
            self.status_toast = Some(res.error.unwrap_or(res.message));
            return;
        };
        let Some(cfg) = self.data_sources.iter().find(|d| d.id == id).cloned() else { return };
        let pw = self.ds_passwords.get(&id).cloned().unwrap_or_default();
        let ds = ds_run_query(&cfg, &pw, &sql, self.workbook.active());
        if let Some(err) = ds.error {
            self.status_toast = Some(err);
        } else {
            self.status_toast = Some(ds.message.clone());
            self.active_ext_dataset = Some(ds);
            self.report_page_idx = 0;
        }
    }

    pub fn import_ext_dataset_to_sheet(&mut self) {
        let ds = if let Some(ds) = self.active_ext_dataset.clone() {
            ds
        } else {
            let res = crate::syntax::execute_sql_query(&self.report_sql_edit.text, self.workbook.active());
            if res.error.is_some() || res.columns.is_empty() {
                self.status_toast = Some("Run a valid query first".into());
                return;
            }
            ExternalDataset {
                source_name: format!("{} Query", self.workbook.active().title),
                table_name: String::new(),
                columns: res.columns,
                rows: res.rows,
                message: res.message,
                error: None,
            }
        };
        let new_id = self.workbook.next_id;
        self.workbook.next_id += 1;
        let sheet = dataset_to_virtual_sheet(&ds, new_id);
        let title = sheet.title.clone();
        self.workbook.sheets.insert(0, sheet);
        self.workbook.active_id = new_id;
        self.show_report_writer = false;
        self.active = CellPos::new(0, 0);
        self.sel_end = CellPos::new(0, 0);
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(format!("Imported query to new sheet \"{title}\""));
    }

    pub fn import_crystal_rpt_dialog(&mut self) {
        let Some(path) = Self::pick_file_dialog(
            "Import Crystal Reports (.rpt) — Best-Effort",
            "Crystal Reports",
            &["rpt"],
        ) else {
            return;
        };
        let Ok(bytes) = std::fs::read(&path) else {
            self.status_toast = Some("Could not read selected .rpt file".into());
            return;
        };
        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("report.rpt");
        let next_id = self.workbook.active().reports.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        let (rep, msg) = import_crystal_rpt_best_effort(&bytes, fname, self.workbook.active(), next_id);
        self.workbook.active_mut().reports.push(rep);
        self.active_report_idx = self.workbook.active().reports.len().saturating_sub(1);
        self.show_report_writer = true;
        self.report_mode = ReportMode::Design;
        self.report_page_idx = 0;
        self.status_toast = Some(msg);
        self.persist();
    }

    pub fn preview_step(&mut self, delta: isize, total_pages: usize) {
        if total_pages == 0 {
            self.preview_page_idx = 0;
            return;
        }
        let next = (self.preview_page_idx as isize + delta).clamp(0, total_pages as isize - 1);
        self.preview_page_idx = next as usize;
    }

    pub fn export_print_html(&mut self) {
        let (vis_cols, vis_rows) = self.effective_print_bounds();
        let sheet = self.workbook.active();
        let html = export_sheet_print_html(
            sheet,
            &vis_cols,
            &vis_rows,
            &sheet.page_setup,
            self.show_summary_footer,
        );
        let safe_name: String = sheet
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
            .collect();
        if let Some(mut dir) = downloads_dir() {
            if !dir.exists() {
                dir.pop();
            }
            let out_path = dir.join(format!("{safe_name} (Print).html"));
            match std::fs::write(&out_path, html) {
                Ok(()) => {
                    self.status_toast = Some(format!("Saved print HTML to {}", out_path.display()));
                }
                Err(e) => {
                    self.status_toast = Some(format!("Export failed: {e}"));
                }
            }
        }
        self.popover = PopoverKind::None;
    }

    pub fn toggle_zebra_striping(&mut self) {
        self.zebra_striping = !self.zebra_striping;
        self.save_prefs();
    }

    pub fn cycle_grid_lines(&mut self) {
        self.grid_lines = self.grid_lines.next();
        self.save_prefs();
        self.status_toast = Some(format!("Grid lines: {}", self.grid_lines.label()));
    }

    pub fn auto_fit_active_col(&mut self) {
        self.push_undo();
        let col = self.active.col;
        let pad = if self.filter_enabled { 20.0 } else { 0.0 };
        let w = self.workbook.active_mut().auto_fit_column(col, pad);
        self.persist();
        self.status_toast = Some(format!(
            "Auto-fit column {} ({:.0}px)",
            crate::formula::col_to_letters(col),
            w
        ));
    }

    pub fn auto_fit_all_cols(&mut self) {
        self.push_undo();
        let pad = if self.filter_enabled { 20.0 } else { 0.0 };
        self.workbook.active_mut().auto_fit_all_columns(pad);
        self.persist();
        self.status_toast = Some("Auto-fit all columns".into());
    }

    pub fn resize_col(&mut self, col: usize, delta: f32) {
        self.push_undo();
        let cur = self.workbook.active().col_width(col);
        self.workbook.active_mut().set_col_width(col, cur + delta);
        self.persist();
    }

    pub fn move_active_col(&mut self, delta: isize) {
        let from = self.active.col;
        let to_i = from as isize + delta;
        let max_c = self.workbook.active().col_count;
        if to_i < 0 || (to_i as usize) >= max_c {
            return;
        }
        let to = to_i as usize;
        self.push_undo();
        self.workbook.active_mut().move_column(from, to);
        self.active.col = to;
        self.sel_end.col = to;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(format!(
            "Moved column {} → {}",
            crate::formula::col_to_letters(from),
            crate::formula::col_to_letters(to)
        ));
    }

    pub fn set_group_by(&mut self, primary: Option<usize>, secondary: Option<usize>) {
        self.group_by_col = primary;
        self.group_by_col_2 = if primary.is_some() && secondary != primary {
            secondary
        } else {
            None
        };
        self.collapsed_groups.clear();
        self.popover = PopoverKind::None;
        if let Some(c) = primary {
            let hdr = self.workbook.active().display_text(CellPos::new(c, 0));
            let name = if hdr.is_empty() { crate::formula::col_to_letters(c) } else { hdr };
            self.status_toast = Some(format!("Grouped rows by \"{name}\""));
        } else {
            self.status_toast = Some("Grouping cleared".into());
        }
    }

    pub fn toggle_group_collapsed(&mut self, key: String) {
        if !self.collapsed_groups.remove(&key) {
            self.collapsed_groups.insert(key);
        }
    }

    pub fn expand_all_groups(&mut self) {
        self.collapsed_groups.clear();
    }

    pub fn collapse_all_groups(&mut self, keys: Vec<String>) {
        self.collapsed_groups = keys.into_iter().collect();
    }

    pub fn toggle_bool_at(&mut self, pos: CellPos) {
        let raw = self.workbook.active().get_raw(pos).trim().to_ascii_uppercase();
        let next = if raw == "TRUE" { "FALSE" } else { "TRUE" };
        self.push_undo();
        self.workbook.active_mut().set_raw(pos, next.into());
        if self.active == pos {
            self.formula_edit = TextEdit::new(next);
        }
        self.persist();
    }

    pub fn open_cell_choice_menu(&mut self, pos: CellPos) {
        self.select_cell(pos, false);
        self.choice_menu_pos = Some(pos);
        self.popover = PopoverKind::CellChoiceMenu;
    }

    pub fn apply_cell_choice(&mut self, value: String) {
        if let Some(pos) = self.choice_menu_pos.take() {
            self.push_undo();
            self.workbook.active_mut().set_raw(pos, value.clone());
            self.formula_edit = TextEdit::new(value);
            self.persist();
        }
        self.popover = PopoverKind::None;
    }

    pub fn open_date_picker(&mut self, pos: CellPos) {
        self.select_cell(pos, false);
        let sheet = self.workbook.active();
        let serial = match sheet.get_value(pos) {
            crate::formula::Value::Number(n) if n > 1.0 => Some(n),
            _ => crate::formula::parse_date_text(sheet.get_raw(pos)),
        }
        .unwrap_or_else(crate::formula::now_serial);
        let (y, m, _) = crate::formula::date_civil(serial).unwrap_or((2026, 12, 24));
        self.date_picker_pos = Some(pos);
        self.date_picker_year = y;
        self.date_picker_month = m;
        self.popover = PopoverKind::DatePickerMenu;
    }

    pub fn shift_date_picker_month(&mut self, delta: i64) {
        let total = self.date_picker_year * 12 + (self.date_picker_month - 1) + delta;
        self.date_picker_year = total.div_euclid(12);
        self.date_picker_month = total.rem_euclid(12) + 1;
    }

    pub fn pick_date(&mut self, y: i64, m: i64, d: i64) {
        let Some(pos) = self.date_picker_pos.take() else { return };
        let iso = format!("{y:04}-{m:02}-{d:02}");
        self.push_undo();
        let sheet = self.workbook.active_mut();
        sheet.update_style(pos, |st| st.format = NumberFormat::Date);
        sheet.set_raw(pos, iso.clone());
        self.formula_edit = TextEdit::new(iso);
        self.persist();
        self.popover = PopoverKind::None;
    }

    pub fn pick_today(&mut self) {
        let (y, m, d) = crate::formula::date_civil(crate::formula::now_serial()).unwrap_or((2026, 12, 24));
        self.pick_date(y, m, d);
    }

    pub fn clear_picked_date(&mut self) {
        if let Some(pos) = self.date_picker_pos.take() {
            self.push_undo();
            self.workbook.active_mut().set_raw(pos, String::new());
            self.formula_edit = TextEdit::new("");
            self.persist();
        }
        self.popover = PopoverKind::None;
    }

    pub fn row_page_step(&mut self, delta: isize) {
        let total = self.workbook.active().row_count;
        let max_page = total.saturating_sub(1) / 100;
        let next = (self.row_page as isize + delta).clamp(0, max_page as isize) as usize;
        self.row_page = next;
    }

    pub fn toggle_filter(&mut self) {
        self.filter_enabled = !self.filter_enabled;
        self.popover = if self.popover == PopoverKind::ColumnFilterMenu {
            PopoverKind::None
        } else {
            self.popover
        };
        if self.filter_enabled {
            self.filter_col = self.active.col;
            self.status_toast = Some("AutoFilter enabled — click ▾ on any header to sort or filter".into());
        } else {
            self.filter_edit = TextEdit::new("");
            self.filter_search = TextEdit::new("");
            self.filter_menu_col = None;
            self.column_filters.clear();
            self.filter_text.clear();
        }
    }

    pub fn open_column_filter_menu(&mut self, col: usize) {
        if self.popover == PopoverKind::ColumnFilterMenu && self.filter_menu_col == Some(col) {
            self.popover = PopoverKind::None;
            self.filter_menu_col = None;
        } else {
            let existing = self.filter_text.get(&col).cloned().unwrap_or_default();
            self.filter_search = TextEdit::new(existing);
            self.filter_menu_col = Some(col);
            self.filter_col = col;
            self.popover = PopoverKind::ColumnFilterMenu;
        }
    }

    pub fn col_has_active_filter(&self, col: usize) -> bool {
        let has_excl = self.column_filters.get(&col).is_some_and(|s| !s.is_empty());
        let has_txt = self.filter_text.get(&col).is_some_and(|t| !t.trim().is_empty());
        has_excl || has_txt
    }

    pub fn active_filter_count(&self) -> usize {
        let sheet = self.workbook.active();
        (0..sheet.col_count)
            .filter(|&c| self.col_has_active_filter(c))
            .count()
    }

    pub fn toggle_filter_value(&mut self, col: usize, val_key: String) {
        let entry = self.column_filters.entry(col).or_default();
        if !entry.remove(&val_key) {
            entry.insert(val_key);
        }
        if entry.is_empty() {
            self.column_filters.remove(&col);
        }
    }

    pub fn toggle_filter_select_all(&mut self, col: usize) {
        let unique = self.workbook.active().unique_values_in_col(col);
        let excluded_len = self.column_filters.get(&col).map(|s| s.len()).unwrap_or(0);
        if excluded_len == 0 {
            // Uncheck all values
            let all_keys: HashSet<String> = unique.into_iter().map(|v| v.to_lowercase()).collect();
            self.column_filters.insert(col, all_keys);
        } else {
            // Re-check all values
            self.column_filters.remove(&col);
        }
    }

    pub fn apply_filter_search_text(&mut self, col: usize) {
        let q = self.filter_search.text.trim().to_string();
        if q.is_empty() {
            self.filter_text.remove(&col);
        } else {
            self.filter_text.insert(col, q);
        }
    }

    pub fn clear_column_filter(&mut self, col: usize) {
        self.column_filters.remove(&col);
        self.filter_text.remove(&col);
        self.filter_search = TextEdit::new("");
        self.popover = PopoverKind::None;
        self.filter_menu_col = None;
    }

    pub fn clear_filter(&mut self) {
        self.filter_edit = TextEdit::new("");
        self.filter_search = TextEdit::new("");
        self.column_filters.clear();
        self.filter_text.clear();
        self.filter_menu_col = None;
        if self.popover == PopoverKind::ColumnFilterMenu {
            self.popover = PopoverKind::None;
        }
        self.status_toast = Some("All filters cleared".into());
    }

    pub fn reapply_filter(&mut self) {
        self.filter_enabled = true;
        let count = self.active_filter_count();
        self.status_toast = Some(if count > 0 {
            format!("Reapplied {count} column filter{}", if count == 1 { "" } else { "s" })
        } else {
            "AutoFilter ready — click ▾ on any header".into()
        });
    }

    pub fn remove_duplicates_active(&mut self) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let key_cols: Vec<usize> = if a.col == b.col {
            vec![self.active.col]
        } else {
            (a.col..=b.col).collect()
        };
        let removed = self.workbook.active_mut().remove_duplicate_rows(&key_cols);
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(if removed == 0 {
            "No duplicate rows found".into()
        } else {
            format!("Removed {removed} duplicate row{}", if removed == 1 { "" } else { "s" })
        });
    }

    pub fn text_to_columns_active(&mut self) {
        self.push_undo();
        let col = self.active.col;
        let split = self.workbook.active_mut().text_to_columns(col);
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(if split == 0 {
            "No delimited values found in this column".into()
        } else {
            format!("Split {split} row{} into columns", if split == 1 { "" } else { "s" })
        });
    }

    pub fn trim_selected(&mut self) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let (r0, r1, c0, c1) = if a == b {
            let last = self.workbook.active().last_data_row().max(a.row);
            (0, last, a.col, a.col)
        } else {
            (a.row, b.row, a.col, b.col)
        };
        let changed = self.workbook.active_mut().trim_range(CellPos::new(c0, r0), CellPos::new(c1, r1));
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(if changed == 0 {
            "Spaces already clean".into()
        } else {
            format!("Trimmed whitespace in {changed} cell{}", if changed == 1 { "" } else { "s" })
        });
    }

    pub fn fill_down_selected(&mut self) {
        let (a, b) = self.selected_bounds();
        if a.row == b.row && a.row == 0 {
            return;
        }
        self.push_undo();
        let src_row = if a.row == b.row { a.row - 1 } else { a.row };
        let start_dst = if a.row == b.row { a.row } else { a.row + 1 };
        let sheet = self.workbook.active_mut();
        for c in a.col..=b.col {
            let src = CellPos::new(c, src_row);
            let raw = sheet.get_raw(src).to_string();
            let style = sheet.get_style(src);
            for r in start_dst..=b.row {
                let dr = r as isize - src_row as isize;
                let filled = if raw.starts_with('=') {
                    shift_formula_refs(&raw, 0, dr)
                } else {
                    raw.clone()
                };
                sheet.set_cell(c, r, filled, style);
            }
        }
        sheet.recalc();
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some("Filled down".into());
    }

    pub fn set_validation_rule(&mut self, rule: ValidationRule) {
        self.validation_col = self.active.col;
        self.validation_rule = rule;
        self.popover = PopoverKind::None;
        let bad = self.workbook.active().invalid_cells_for_rule(self.validation_col, rule);
        self.status_toast = Some(match rule {
            ValidationRule::None => "Data validation cleared".into(),
            _ if bad.is_empty() => format!("Validation \"{}\" — all cells valid", rule.label()),
            _ => format!("Validation \"{}\" — {} invalid cell{}", rule.label(), bad.len(), if bad.len() == 1 { "" } else { "s" }),
        });
    }

    pub fn add_subtotal_active(&mut self) {
        self.push_undo();
        let col = self.active.col;
        if let Some(row) = self.workbook.active_mut().add_subtotal_row(col) {
            self.active = CellPos::new(col, row);
            self.sel_end = self.active;
            self.sync_editors_from_active();
            self.persist();
            self.status_toast = Some(format!("Added subtotal row at row {}", row + 1));
        }
    }

    pub fn toggle_freeze_header(&mut self) {
        self.freeze_header = !self.freeze_header;
        self.status_toast = Some(if self.freeze_header {
            "Header row pinned".into()
        } else {
            "Header row unpinned".into()
        });
    }

    pub fn show_column_stats_toast(&mut self) {
        let sheet = self.workbook.active();
        let col = self.active.col;
        let last = sheet.last_data_row();
        if last == 0 {
            self.status_toast = Some("No data in this column".into());
            return;
        }
        let stats = sheet.selection_stats(CellPos::new(col, 1), CellPos::new(col, last));
        let letter = crate::formula::col_to_letters(col);
        if stats.num_count > 0 {
            let avg = stats.avg.unwrap_or(0.0);
            let min = stats.min.unwrap_or(0.0);
            let max = stats.max.unwrap_or(0.0);
            self.status_toast = Some(format!(
                "Col {letter}: Count {} · Sum {:.2} · Avg {:.2} · Min {:.2} · Max {:.2}",
                stats.num_count, stats.sum, avg, min, max
            ));
        } else {
            self.status_toast = Some(format!("Col {letter}: {} non-empty cells", stats.count));
        }
    }

    pub fn refresh_all_data(&mut self) {
        self.workbook.recalc_all();
        if self.sync_config.dir.is_some() {
            self.sync_now();
            self.status_toast = Some("Refreshed all sheets & triggered sync".into());
        } else {
            self.status_toast = Some("Refreshed & recalculated all sheets".into());
        }
    }

    pub fn import_csv_dialog(&mut self) {
        self.popover = PopoverKind::None;
        let path_str = match crate::platform::pick_file(
            "Import CSV File",
            &[("CSV files", &["csv"][..]), ("Text files", &["txt", "tsv"][..])],
        ) {
            Ok(Some(p)) => p.to_string_lossy().into_owned(),
            Ok(None) => return,
            Err(e) => {
                self.status_toast = Some(format!("Could not open file picker: {e}"));
                return;
            }
        };
        if path_str.is_empty() {
            return;
        }
        let path = std::path::Path::new(&path_str);
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "import.csv".into());
        let Ok(content) = std::fs::read_to_string(path) else {
            self.status_toast = Some(format!("Failed to read {file_name}"));
            return;
        };
        self.import_csv_content(&content, &file_name);
    }

    pub fn import_csv_content(&mut self, content: &str, source_name: &str) {
        let rows = parse_csv(content);
        if rows.is_empty() {
            self.status_toast = Some(format!("No data rows found in {source_name}"));
            return;
        }
        self.push_undo();
        let id = self.workbook.next_id;
        self.workbook.next_id += 1;
        let title = source_name
            .trim_end_matches(".csv")
            .trim_end_matches(".CSV")
            .to_string();
        let mut sheet = crate::model::Sheet::new(id, title, "Just now");
        let max_cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(12);
        sheet.col_count = max_cols;
        sheet.row_count = (rows.len() + 15).max(35);
        sheet.col_widths = vec![118.0; max_cols];
        for (r_idx, r) in rows.iter().enumerate() {
            for (c_idx, val) in r.iter().enumerate() {
                let style = if r_idx == 0 {
                    CellStyle {
                        bold: true,
                        fill_color: Some(0xDCECE0),
                        ..CellStyle::default()
                    }
                } else {
                    CellStyle::default()
                };
                sheet.set_cell(c_idx, r_idx, val.clone(), style);
            }
        }
        sheet.recalc();
        if let Some(fid) = self.workbook.active_folder {
            if self.workbook.folders.iter().any(|f| f.id == fid && !f.is_smart) {
                sheet.folder_id = Some(fid);
            }
        }
        self.workbook.sheets.insert(0, sheet);
        self.workbook.active_id = id;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(format!("Imported {} rows from {source_name}", rows.len()));
    }

    /// Whether the sidebar is shown at the current window width. Narrow windows
    /// (e.g. tiled side by side) keep their own preference, hidden by default.
    pub fn sidebar_visible(&self) -> bool {
        if crate::ui::window_is_narrow() { self.sidebar_open_narrow } else { self.sidebar_open }
    }

    pub fn set_sidebar_visible(&mut self, on: bool) {
        if crate::ui::window_is_narrow() {
            self.sidebar_open_narrow = on;
        } else {
            self.sidebar_open = on;
        }
    }

    pub fn toggle_sidebar(&mut self) {
        self.set_sidebar_visible(!self.sidebar_visible());
    }

    pub fn adjust_zoom(&mut self, delta: f32) {
        let next = ((self.zoom + delta) * 10.0).round() / 10.0;
        self.set_zoom(next);
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.8, 1.5);
        self.save_prefs();
    }

    pub fn save_now(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.persist();
        self.status_toast = Some("Saved".into());
    }

    pub fn cut_active(&mut self) {
        self.copy_active();
        self.clear_selected();
    }

    pub fn clear_formatting_selected(&mut self) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active_mut();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                sheet.clear_formatting(CellPos::new(c, r));
            }
        }
        self.persist();
    }

    pub fn apply_preset_style(&mut self, preset: &str) {
        match preset {
            "header" => self.apply_style_change(|st| {
                st.bold = true;
                st.italic = false;
                st.fill_color = Some(0xDCECE0);
                st.text_color = Some(0x1B1F1C);
            }),
            "subheader" => self.apply_style_change(|st| {
                st.bold = true;
                st.italic = false;
                st.fill_color = Some(0xEAF1EB);
                st.text_color = Some(0x2E5A3E);
            }),
            "total" => self.apply_style_change(|st| {
                st.bold = true;
                st.italic = false;
                st.fill_color = Some(0xF1F3F1);
                st.text_color = Some(0x236B42);
            }),
            "good" => self.apply_style_change(|st| {
                st.bold = false;
                st.italic = false;
                st.fill_color = Some(0xD9F0DC);
                st.text_color = Some(0x1B5E34);
            }),
            "warning" => self.apply_style_change(|st| {
                st.bold = false;
                st.italic = false;
                st.fill_color = Some(0xFEF3C7);
                st.text_color = Some(0x92400E);
            }),
            "bad" => self.apply_style_change(|st| {
                st.bold = false;
                st.italic = false;
                st.fill_color = Some(0xFBE4E4);
                st.text_color = Some(0x991B1B);
            }),
            "input" => self.apply_style_change(|st| {
                st.bold = false;
                st.italic = false;
                st.fill_color = Some(0xFFFBEB);
                st.text_color = Some(0x1D4ED8);
            }),
            "accent" => self.apply_style_change(|st| {
                st.bold = true;
                st.italic = false;
                st.fill_color = Some(0xFDF1C2);
                st.text_color = Some(0x9A6700);
            }),
            "note" => self.apply_style_change(|st| {
                st.bold = false;
                st.italic = true;
                st.fill_color = Some(0xDCE7FA);
                st.text_color = Some(0x2557A7);
            }),
            _ => self.clear_formatting_selected(),
        }
    }

    pub fn insert_row_at_active(&mut self) {
        self.push_undo();
        self.workbook.active_mut().insert_row(self.active.row);
        self.persist();
    }

    pub fn delete_row_at_active(&mut self) {
        self.push_undo();
        self.workbook.active_mut().delete_row(self.active.row);
        let max_r = self.workbook.active().row_count.saturating_sub(1);
        self.active.row = self.active.row.min(max_r);
        self.sel_end.row = self.sel_end.row.min(max_r);
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn insert_col_at_active(&mut self) {
        self.push_undo();
        self.workbook.active_mut().insert_col(self.active.col);
        self.persist();
    }

    pub fn delete_col_at_active(&mut self) {
        self.push_undo();
        self.workbook.active_mut().delete_col(self.active.col);
        let max_c = self.workbook.active().col_count.saturating_sub(1);
        self.active.col = self.active.col.min(max_c);
        self.sel_end.col = self.sel_end.col.min(max_c);
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn persist(&self) {
        self.workbook.save_to_disk();
        self.notify_sync_saved();
    }

    pub fn start_sync(&mut self, waker: rune::Waker) {
        if self.sync_handle.is_some() {
            return;
        }
        let init_snap = self.sync_snapshot();
        self.sync_handle = Some(sync::start(init_snap, waker));
    }

    pub fn start_updater(&mut self, waker: rune::Waker) {
        let handle = crate::updater::start(waker);
        let _ = handle.tx.send(crate::updater::UpdateMsg::Check { silent: true });
        self.updater_handle = Some(handle);
    }

    pub fn start_online_templates(&mut self, waker: rune::Waker) {
        self.collab_waker = Some(waker.clone());
        self.online_templates_handle = Some(crate::online_templates::start(waker));
    }

    pub fn ai_refresh_agents(&mut self) {
        self.ai_agents = crate::ai::detect_agents();
        if self.ai_selected_agent.is_none() {
            self.ai_selected_agent = self.ai_agents.first().map(|a| a.binary.clone());
        }
        self.status_toast = Some(format!("Detected {} AI agent(s) on PATH", self.ai_agents.len()));
    }

    pub fn ai_install_skill(&mut self) {
        match crate::ai::install_bundled_skill() {
            Ok(path) => self.status_toast = Some(format!("Installed AI skill to {}", path.display())),
            Err(err) => self.status_toast = Some(err),
        }
    }

    pub fn ai_run_prompt(&mut self) {
        let instruction = self.ai_prompt_edit.text.trim().to_string();
        if instruction.is_empty() {
            self.status_toast = Some("Enter a prompt first".into());
            return;
        }
        let binary = self
            .ai_selected_agent
            .clone()
            .or_else(|| self.ai_agents.first().map(|a| a.binary.clone()));
        let Some(binary) = binary else {
            self.status_toast = Some("No AI CLI agents detected on PATH".into());
            return;
        };
        let prompt = crate::ai::build_context_prompt(self.workbook.active(), &instruction);
        match crate::ai::run_agent_prompt(&binary, &prompt) {
            Ok(out) => {
                self.ai_last_response = out;
                self.status_toast = Some(format!("AI response received from {binary}"));
            }
            Err(err) => {
                self.ai_last_response = err.clone();
                self.status_toast = Some(err);
            }
        }
    }

    pub fn refresh_online_templates(&mut self) {
        if let Some(handle) = &self.online_templates_handle {
            self.online_templates_status = crate::online_templates::OnlineTemplateStatus::Loading;
            let _ = handle.tx.send(crate::online_templates::OnlineTemplateMsg::Refresh);
        }
    }

    pub fn install_online_template(&mut self, entry: crate::online_templates::OnlineTemplate) {
        if let Some(handle) = &self.online_templates_handle {
            let _ = handle.tx.send(crate::online_templates::OnlineTemplateMsg::Install(entry));
        }
    }

    pub fn poll_online_templates(&mut self) -> bool {
        let mut events = Vec::new();
        if let Some(handle) = &self.online_templates_handle {
            while let Ok(ev) = handle.rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return false;
        }
        for ev in events {
            match ev {
                crate::online_templates::OnlineTemplateEvent::Status(status) => {
                    if let crate::online_templates::OnlineTemplateStatus::Loaded(list) = &status {
                        self.online_templates_list = list.clone();
                    }
                    if let crate::online_templates::OnlineTemplateStatus::Error(err) = &status {
                        self.status_toast = Some(err.clone());
                    }
                    self.online_templates_status = status;
                }
                crate::online_templates::OnlineTemplateEvent::Downloaded { entry, body } => {
                    self.apply_online_template(&entry, &body);
                    self.online_templates_status =
                        crate::online_templates::OnlineTemplateStatus::Loaded(
                            self.online_templates_list.clone(),
                        );
                }
            }
        }
        true
    }

    fn apply_online_template(&mut self, entry: &crate::online_templates::OnlineTemplate, body: &str) {
        self.note_commit();
        self.deck_commit();
        self.cards_commit();
        self.show_backstage = false;
        self.active_tab_id = "home".into();
        match entry.kind.as_str() {
            "note" => {
                let id = self.workbook.add_sheet(entry.name.clone());
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    let mut n = crate::note::Note::new();
                    n.markdown = body.to_string();
                    sheet.note = Some(n);
                    sheet.cells.clear();
                }
                self.note_reload();
                self.persist();
                self.status_toast = Some(format!("Installed online note \"{}\"", entry.name));
            }
            "deck" => match serde_json::from_str::<crate::deck::SlideDeck>(body) {
                Ok(deck) => {
                    let id = self.workbook.add_sheet(entry.name.clone());
                    if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                        sheet.deck = Some(deck);
                        sheet.cells.clear();
                    }
                    self.deck_reload();
                    self.persist();
                    self.status_toast = Some(format!("Installed online deck \"{}\"", entry.name));
                }
                Err(e) => self.status_toast = Some(format!("Invalid deck template: {e}")),
            },
            "cards" => match serde_json::from_str::<crate::cards::FlashCardDeck>(body) {
                Ok(cards) => {
                    let id = self.workbook.add_sheet(entry.name.clone());
                    if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                        sheet.cards = Some(cards);
                        sheet.cells.clear();
                    }
                    self.cards_reload();
                    self.persist();
                    self.status_toast = Some(format!("Installed online cards \"{}\"", entry.name));
                }
                Err(e) => self.status_toast = Some(format!("Invalid flash card template: {e}")),
            },
            _ => match serde_json::from_str::<Sheet>(body) {
                Ok(mut sheet) => {
                    let id = self.workbook.next_id;
                    self.workbook.next_id += 1;
                    sheet.id = id;
                    sheet.title = entry.name.clone();
                    self.workbook.sheets.insert(0, sheet);
                    self.workbook.active_id = id;
                    self.sync_editors_from_active();
                    self.persist();
                    self.status_toast = Some(format!("Installed online sheet \"{}\"", entry.name));
                }
                Err(e) => self.status_toast = Some(format!("Invalid sheet template: {e}")),
            },
        }
    }

    pub fn check_for_updates(&mut self) {
        if let Some(handle) = &self.updater_handle {
            self.update_status = crate::updater::UpdateStatus::Checking;
            let _ = handle.tx.send(crate::updater::UpdateMsg::Check { silent: false });
        }
    }

    pub fn install_available_update(&mut self) {
        if let crate::updater::UpdateStatus::Available(info) = self.update_status.clone() {
            if let Some(handle) = &self.updater_handle {
                self.update_status = crate::updater::UpdateStatus::Downloading(info.version.clone());
                let _ = handle.tx.send(crate::updater::UpdateMsg::Install(info));
            }
        }
    }

    pub fn poll_updater(&mut self) -> bool {
        let mut events = Vec::new();
        if let Some(handle) = &self.updater_handle {
            while let Ok(ev) = handle.rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return false;
        }
        for crate::updater::UpdateEvent::Status(status, silent) in events {
            match &status {
                crate::updater::UpdateStatus::Available(info) => {
                    if silent {
                        self.status_toast = Some(format!(
                            "Update v{} available — open File → Options to install",
                            info.version
                        ));
                    }
                }
                crate::updater::UpdateStatus::UpToDate if !silent => {
                    self.status_toast = Some(format!(
                        "Omabinder v{} is up to date",
                        crate::updater::CURRENT_VERSION
                    ));
                }
                crate::updater::UpdateStatus::Installed(ver) => {
                    self.status_toast = Some(format!(
                        "Updated to v{ver} — restart Omabinder to use the new version"
                    ));
                }
                crate::updater::UpdateStatus::Error(err) if !silent => {
                    self.status_toast = Some(err.clone());
                }
                _ => {}
            }
            self.update_status = status;
        }
        true
    }

    fn sync_snapshot(&self) -> Option<SyncSnapshot> {
        let dir = self.sync_config.dir.clone()?;
        Some(SyncSnapshot::from_workbook(
            &self.workbook,
            dir,
            self.sync_config.synced.clone(),
        ))
    }

    pub fn notify_sync_saved(&self) {
        if let Some(handle) = &self.sync_handle {
            let _ = handle.tx.send(SyncMsg::Saved(self.sync_snapshot()));
        }
    }

    pub fn sync_place_label(&self) -> String {
        let sub = self.sync_config.subfolder_name();
        self.sync_config
            .dir
            .as_deref()
            .map(|d| sync::place_label(d, &sub))
            .unwrap_or_else(|| "Local".into())
    }

    pub fn open_sync_menu(&mut self) {
        if self.popover == PopoverKind::SyncMenu {
            self.popover = PopoverKind::None;
        } else {
            self.sync_drives = sync::drives();
            self.popover = PopoverKind::SyncMenu;
        }
    }

    pub fn set_sync_folder(&mut self, dir: Option<PathBuf>) {
        self.sync_trouble = None;
        self.popover = PopoverKind::None;
        if dir == self.sync_config.dir {
            return;
        }
        self.sync_config.dir = dir.clone();
        self.sync_config.synced.clear();
        self.sync_config.save();
        self.notify_sync_saved();
        if let Some(d) = dir {
            let label = sync::place_label(&d, &self.sync_config.subfolder_name());
            self.status_toast = Some(format!("Syncing sheets with {label}"));
            if let Some(handle) = &self.sync_handle {
                let _ = handle.tx.send(SyncMsg::SyncNow);
            }
        } else {
            self.status_toast = Some("Keeping sheets on this device only".into());
        }
    }

    pub fn save_sync_subfolder(&mut self) {
        let name = sync::sanitize_subfolder(&self.sync_subfolder_edit.text);
        self.sync_config.subfolder = name.clone();
        self.sync_subfolder_edit = TextEdit::new(&name);
        self.sync_config.save();
        self.status_toast = Some(format!("Shared folder name set to \"{name}\""));
    }

    pub fn choose_sync_drive(&mut self, root: PathBuf) {
        self.popover = PopoverKind::None;
        let sub = self.sync_config.subfolder_name();
        if let Some(handle) = &self.sync_handle {
            let _ = handle.tx.send(SyncMsg::Choose(root, sub));
        } else if let Ok(target) = sync::settle_on(&root, &sub) {
            self.set_sync_folder(Some(target));
        }
    }

    pub fn choose_sync_folder_dialog(&mut self) {
        self.popover = PopoverKind::None;
        if let Some(picked) = sync::pick_folder_dialog() {
            self.choose_sync_drive(picked);
        }
    }

    pub fn sync_now(&mut self) {
        self.popover = PopoverKind::None;
        if let Some(handle) = &self.sync_handle {
            let _ = handle.tx.send(SyncMsg::SyncNow);
        }
    }

    pub fn open_sync_folder(&mut self) {
        self.popover = PopoverKind::None;
        if let Some(dir) = &self.sync_config.dir {
            sync::open_folder_in_shell(dir);
        }
    }

    pub fn poll_sync(&mut self) -> bool {
        let mut events = Vec::new();
        if let Some(handle) = &self.sync_handle {
            while let Ok(ev) = handle.rx.try_recv() {
                events.push(ev);
            }
        }
        if events.is_empty() {
            return false;
        }
        let mut changed = false;
        for ev in events {
            match ev {
                SyncEvent::Chosen(Ok(dir)) => {
                    self.set_sync_folder(Some(dir));
                    changed = true;
                }
                SyncEvent::Chosen(Err(msg)) => {
                    self.sync_trouble = Some(msg.clone());
                    self.status_toast = Some(msg);
                    changed = true;
                }
                SyncEvent::Work(work) => {
                    if self.sync_config.dir.as_ref() != Some(&work.dir) {
                        continue;
                    }
                    let mut applied_any = false;
                    let mut updated_synced = work.synced;
                    for ch in work.changes {
                        let cur_json = self
                            .workbook
                            .sheets
                            .iter()
                            .find(|s| s.id == ch.id)
                            .and_then(|s| serde_json::to_string_pretty(s).ok());
                        // Skip if local state moved on or user is actively editing this sheet
                        let busy = self.workbook.active_id == ch.id && self.editing_cell;
                        if cur_json != ch.had || (busy && matches!(ch.to, SyncTo::Remove)) {
                            continue;
                        }
                        match ch.to {
                            SyncTo::Take(mut sheet) => {
                                sheet.recalc();
                                let h = sync::hash_sheet(&sheet);
                                if let Some(slot) = self.workbook.sheets.iter_mut().find(|s| s.id == ch.id) {
                                    *slot = sheet;
                                } else {
                                    self.workbook.next_id = self.workbook.next_id.max(sheet.id + 1);
                                    self.workbook.sheets.insert(0, sheet);
                                }
                                updated_synced.insert(ch.id, h);
                                applied_any = true;
                            }
                            SyncTo::KeepBoth(mut remote) => {
                                if let Some(existing) = self.workbook.sheets.iter().find(|s| s.id == ch.id).cloned() {
                                    let copy_id = self.workbook.next_id;
                                    self.workbook.next_id += 1;
                                    let mut local_copy = existing;
                                    local_copy.id = copy_id;
                                    local_copy.title = sync::copy_title(&local_copy.title);
                                    local_copy.recalc();
                                    self.workbook.sheets.insert(0, local_copy);
                                }
                                remote.recalc();
                                let h = sync::hash_sheet(&remote);
                                if let Some(slot) = self.workbook.sheets.iter_mut().find(|s| s.id == ch.id) {
                                    *slot = remote;
                                } else {
                                    self.workbook.sheets.insert(0, remote);
                                }
                                updated_synced.insert(ch.id, h);
                                applied_any = true;
                            }
                            SyncTo::Remove => {
                                if self.workbook.sheets.len() > 1 {
                                    self.workbook.sheets.retain(|s| s.id != ch.id);
                                    if self.workbook.active_id == ch.id {
                                        self.workbook.active_id = self.workbook.sheets[0].id;
                                    }
                                    updated_synced.remove(&ch.id);
                                    applied_any = true;
                                }
                            }
                        }
                    }
                    self.sync_trouble = work.trouble;
                    self.sync_config.synced = updated_synced;
                    self.sync_config.save();
                    if applied_any {
                        self.sync_editors_from_active();
                        self.workbook.save_to_disk();
                        self.notify_sync_saved();
                    }
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.workbook.clone());
        if self.undo_stack.len() > 60 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.workbook.clone());
            self.workbook = prev;
            self.workbook.recalc_all();
            self.sync_editors_from_active();
            self.persist();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.workbook.clone());
            self.workbook = next;
            self.workbook.recalc_all();
            self.sync_editors_from_active();
            self.persist();
        }
    }

    pub fn sync_editors_from_active(&mut self) {
        let raw = self.workbook.active().get_raw(self.active).to_string();
        self.formula_edit = TextEdit::new(raw);
        let title = self.workbook.active().title.clone();
        self.title_edit = TextEdit::new(title);
        self.note_reload();
        self.deck_reload();
        self.cards_reload();
    }

    pub fn sync_title_to_model(&mut self) {
        self.note_commit();
        self.deck_commit();
        self.cards_commit();
        let t = self.title_edit.text.trim().to_string();
        if !t.is_empty() && t != self.workbook.active().title {
            self.workbook.active_mut().title = t;
            self.persist();
        }
    }

    pub fn commit_formula_edit(&mut self) {
        let mut new_raw = self.formula_edit.text.clone();
        // Auto-close any unmatched opening parentheses when committing a formula
        if new_raw.starts_with('=') {
            let mut depth = 0isize;
            let mut in_str = false;
            for ch in new_raw.chars() {
                if ch == '"' {
                    in_str = !in_str;
                } else if !in_str {
                    if ch == '(' {
                        depth += 1;
                    } else if ch == ')' && depth > 0 {
                        depth -= 1;
                    }
                }
            }
            for _ in 0..depth {
                new_raw.push(')');
            }
        }
        let old_raw = self.workbook.active().get_raw(self.active).to_string();
        if new_raw != old_raw {
            self.push_undo();
            self.workbook.active_mut().set_raw(self.active, new_raw);
            self.workbook.active_mut().time_label = "Just now".into();
            self.persist();
        }
        self.clear_formula_point();
        self.editing_cell = false;
    }

    pub fn cancel_formula_edit(&mut self) {
        let restore = if !self.formula_orig_raw.is_empty() || self.editing_cell {
            self.formula_orig_raw.clone()
        } else {
            self.workbook.active().get_raw(self.active).to_string()
        };
        self.formula_edit = TextEdit::new(restore);
        self.clear_formula_point();
        self.editing_cell = false;
    }

    pub fn clear_formula_point(&mut self) {
        self.formula_point_active = false;
        self.formula_point_origin = None;
        self.formula_point_end = None;
        self.formula_point_span = None;
    }

    /// Returns true if the current formula text ends right after an operator/delimiter
    /// where a cell reference can be inserted by arrowing or clicking.
    pub fn formula_ends_expecting_ref(&self) -> bool {
        if !self.editing_cell {
            return false;
        }
        let t = self.formula_edit.text.trim_end();
        if !t.starts_with('=') {
            return false;
        }
        matches!(
            t.chars().last(),
            Some('=' | '+' | '-' | '*' | '/' | '^' | '&' | '(' | ',' | ';' | '<' | '>' | ':')
        )
    }

    pub fn can_point_formula_ref(&self) -> bool {
        self.editing_cell
            && self.formula_edit.text.starts_with('=')
            && (self.formula_point_active || self.formula_ends_expecting_ref())
    }

    /// Moves or extends the formula point-mode reference with arrow keys.
    pub fn point_formula_step(&mut self, dcol: isize, drow: isize, extend: bool) {
        let sheet = self.workbook.active();
        let max_c = sheet.col_count.saturating_sub(1) as isize;
        let max_r = sheet.row_count.saturating_sub(1) as isize;

        let (origin, end, span_start) = if self.formula_point_active {
            let orig = self.formula_point_origin.unwrap_or(self.active);
            let cur_end = self.formula_point_end.unwrap_or(orig);
            let start = self.formula_point_span.map(|(a, _)| a).unwrap_or(self.formula_edit.text.len());
            if extend {
                let nc = (cur_end.col as isize + dcol).clamp(0, max_c) as usize;
                let nr = (cur_end.row as isize + drow).clamp(0, max_r) as usize;
                (orig, CellPos::new(nc, nr), start)
            } else {
                let nc = (orig.col as isize + dcol).clamp(0, max_c) as usize;
                let nr = (orig.row as isize + drow).clamp(0, max_r) as usize;
                let p = CellPos::new(nc, nr);
                (p, p, start)
            }
        } else {
            let nc = (self.active.col as isize + dcol).clamp(0, max_c) as usize;
            let nr = (self.active.row as isize + drow).clamp(0, max_r) as usize;
            let p = CellPos::new(nc, nr);
            (p, p, self.formula_edit.text.len())
        };

        self.apply_formula_point_ref(origin, end, span_start);
    }

    /// Clicks a cell on the grid while in formula point mode to insert/replace a ref token.
    pub fn point_formula_to_cell(&mut self, pos: CellPos, extend: bool) {
        let (origin, end, span_start) = if self.formula_point_active {
            let orig = self.formula_point_origin.unwrap_or(pos);
            let start = self.formula_point_span.map(|(a, _)| a).unwrap_or(self.formula_edit.text.len());
            if extend {
                (orig, pos, start)
            } else {
                (pos, pos, start)
            }
        } else {
            (pos, pos, self.formula_edit.text.len())
        };
        self.apply_formula_point_ref(origin, end, span_start);
    }

    fn apply_formula_point_ref(&mut self, origin: CellPos, end: CellPos, span_start: usize) {
        let ref_text = if origin == end {
            origin.a1()
        } else {
            let a = CellPos::new(origin.col.min(end.col), origin.row.min(end.row));
            let b = CellPos::new(origin.col.max(end.col), origin.row.max(end.row));
            format!("{}:{}", a.a1(), b.a1())
        };
        let prev_end = self
            .formula_point_span
            .filter(|_| self.formula_point_active)
            .map(|(_, e)| e)
            .unwrap_or(span_start)
            .min(self.formula_edit.text.len());
        let start = span_start.min(prev_end);
        let mut next = String::with_capacity(self.formula_edit.text.len() + ref_text.len());
        next.push_str(&self.formula_edit.text[..start]);
        next.push_str(&ref_text);
        next.push_str(&self.formula_edit.text[prev_end..]);
        let new_end = start + ref_text.len();

        self.formula_edit = TextEdit::new(next);
        self.formula_point_active = true;
        self.formula_point_origin = Some(origin);
        self.formula_point_end = Some(end);
        self.formula_point_span = Some((start, new_end));
    }

    pub fn select_cell(&mut self, pos: CellPos, extend_selection: bool) {
        // Clicking a cell while building a formula inserts/updates its cell reference!
        if self.can_point_formula_ref() && pos != self.active {
            self.point_formula_to_cell(pos, extend_selection);
            return;
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let sheet = self.workbook.active();
        let clamped = CellPos::new(
            pos.col.min(sheet.col_count.saturating_sub(1)),
            pos.row.min(sheet.row_count.saturating_sub(1)),
        );
        self.active = clamped;
        if !extend_selection {
            self.sel_end = clamped;
            self.hide_mini_toolbar = false;
        } else {
            self.hide_mini_toolbar = false;
        }
        let raw = self.workbook.active().get_raw(clamped).to_string();
        self.formula_edit = TextEdit::new(raw);
        self.popover = PopoverKind::None;
    }

    pub fn start_cell_edit(&mut self, pos: CellPos, tx: &mut Tx) {
        self.select_cell(pos, false);
        self.formula_orig_raw = self.workbook.active().get_raw(self.active).to_string();
        self.clear_formula_point();
        self.editing_cell = true;
        tx.focus("formula-input", false);
    }

    pub fn switch_sheet(&mut self, id: u64) {
        if self.editing_template_id.is_some() {
            self.finish_editing_template(false);
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.workbook.active_id = id;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.popover = PopoverKind::None;
        self.filter_menu_col = None;
        self.column_filters.clear();
        self.filter_text.clear();
        self.sort_state = None;
        self.sort_original_rows = None;
        self.group_by_col = None;
        self.group_by_col_2 = None;
        self.collapsed_groups.clear();
        self.row_page = 0;
        self.sync_editors_from_active();
    }

    pub fn new_sheet(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.push_undo();
        let n = self.workbook.sheets.len() + 1;
        self.workbook.add_sheet(format!("Untitled Sheet {n}"));
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_report_writer = false;
        self.show_print_preview = false;
        self.filter_menu_col = None;
        self.column_filters.clear();
        self.filter_text.clear();
        self.sort_state = None;
        self.sort_original_rows = None;
        self.group_by_col = None;
        self.group_by_col_2 = None;
        self.collapsed_groups.clear();
        self.row_page = 0;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn duplicate_active_sheet(&mut self) {
        self.push_undo();
        let mut copy = self.workbook.active().clone();
        let id = self.workbook.next_id;
        self.workbook.next_id += 1;
        copy.id = id;
        copy.title = format!("{} Copy", copy.title);
        copy.time_label = "Just now".into();
        self.workbook.sheets.insert(0, copy);
        self.workbook.active_id = id;
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn delete_active_sheet(&mut self) {
        if self.workbook.sheets.len() <= 1 {
            return;
        }
        self.push_undo();
        self.workbook.delete_active();
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn open_file_new_modal(&mut self, default_kind: NewItemKind, tx: &mut Tx) {
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_report_writer = false;
        self.show_print_preview = false;
        self.show_file_new_modal = true;
        self.file_new_kind = default_kind;
        self.file_new_name = TextEdit::new("");
        // Preselect the active folder when it's a regular (non-smart) folder.
        self.file_new_folder = self.workbook.active_folder.filter(|fid| {
            self.workbook.folders.iter().any(|f| f.id == *fid && !f.is_smart)
        });
        tx.focus("file-new-name-input", false);
    }

    pub fn close_file_new_modal(&mut self) {
        self.show_file_new_modal = false;
    }

    pub fn open_about_modal(&mut self) {
        self.popover = PopoverKind::None;
        self.show_about_modal = true;
    }

    pub fn close_about_modal(&mut self) {
        self.show_about_modal = false;
    }

    pub fn spell_check_active(&mut self) {
        self.note_commit();
        self.deck_commit();
        self.cards_commit();
        let sheet = self.workbook.active();
        let mut combined = String::new();
        combined.push_str(&sheet.title);
        combined.push(' ');
        if let Some(note) = &sheet.note {
            combined.push_str(&note.plain_text());
        } else if let Some(deck) = &sheet.deck {
            for sl in &deck.slides {
                combined.push_str(&sl.title);
                combined.push(' ');
                combined.push_str(&sl.body);
                combined.push(' ');
                combined.push_str(&sl.notes);
                combined.push(' ');
            }
        } else if let Some(cards) = &sheet.cards {
            for c in &cards.cards {
                combined.push_str(&c.front);
                combined.push(' ');
                combined.push_str(&c.back);
                combined.push(' ');
            }
        } else {
            for cell in sheet.cells.values() {
                if !cell.raw.starts_with('=') {
                    combined.push_str(&cell.raw);
                    combined.push(' ');
                }
            }
        }
        let checker = crate::spell::SpellChecker::new();
        let issues = checker.check_text(&combined);
        if issues.is_empty() {
            self.status_toast = Some("Spell check: no issues found".into());
        } else {
            let preview: Vec<String> = issues
                .iter()
                .take(5)
                .map(|i| {
                    if let Some(s) = i.suggestions.first() {
                        format!("{}→{s}", i.word)
                    } else {
                        i.word.clone()
                    }
                })
                .collect();
            self.status_toast = Some(format!(
                "Spell check ({} found): {}",
                issues.len(),
                preview.join(", ")
            ));
        }
    }

    pub fn backup_binder(&mut self) {
        self.note_commit();
        self.deck_commit();
        self.cards_commit();
        let Ok(json) = serde_json::to_string_pretty(&self.workbook) else {
            self.status_toast = Some("Could not serialize binder backup".into());
            return;
        };
        let default_name = "omabinder-backup.json";
        let Ok(Some(dir)) = crate::platform::pick_folder("Backup Omabinder Binder to folder") else {
            return;
        };
        let path = dir.join(default_name);
        match std::fs::write(&path, json) {
            Ok(()) => self.status_toast = Some(format!("Saved binder backup to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Backup failed: {e}")),
        }
    }

    pub fn restore_binder(&mut self) {
        let Ok(Some(path)) = crate::platform::pick_file("Restore Omabinder Binder", &[("Omabinder Backup", &["json"])]) else {
            return;
        };
        let Ok(data) = std::fs::read_to_string(&path) else {
            self.status_toast = Some("Could not read backup file".into());
            return;
        };
        match serde_json::from_str::<Workbook>(&data) {
            Ok(wb) if !wb.sheets.is_empty() => {
                self.push_undo();
                self.workbook = wb;
                self.sync_editors_from_active();
                self.note_reload();
                self.deck_reload();
                self.cards_reload();
                self.persist();
                self.status_toast = Some(format!("Restored {} items from backup", self.workbook.sheets.len()));
            }
            Ok(_) => self.status_toast = Some("Backup contains no items".into()),
            Err(e) => self.status_toast = Some(format!("Invalid backup file: {e}")),
        }
    }

    pub fn confirm_file_new(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let raw_name = self.file_new_name.text.trim().to_string();
        let kind = self.file_new_kind;
        let folder = self.file_new_folder;
        self.show_file_new_modal = false;
        self.popover = PopoverKind::None;
        self.show_backstage = false;
        self.show_report_writer = false;
        self.show_print_preview = false;
        self.workbook.active_folder = folder;

        match kind {
            NewItemKind::Sheet => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| !s.is_note() && !s.is_deck() && !s.is_cards() && !s.is_udm() && !s.is_kanban() && !s.is_calendar() && !s.is_canvas()).count() + 1;
                let title = if raw_name.is_empty() {
                    format!("Untitled Sheet {n}")
                } else {
                    raw_name
                };
                self.workbook.add_sheet(title);
                self.active = CellPos::new(0, 0);
                self.sel_end = self.active;
                self.filter_menu_col = None;
                self.column_filters.clear();
                self.filter_text.clear();
                self.sort_state = None;
                self.sort_original_rows = None;
                self.group_by_col = None;
                self.group_by_col_2 = None;
                self.collapsed_groups.clear();
                self.row_page = 0;
                self.sync_editors_from_active();
                self.persist();
            }
            NewItemKind::Kanban => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_kanban()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 {
                        "Untitled Kanban".to_string()
                    } else {
                        format!("Untitled Kanban {n}")
                    }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.kanban = Some(crate::kanban::KanbanBoard::new());
                    sheet.cells.clear();
                }
                self.active_tab_id = "home".into();
                self.sync_editors_from_active();
                self.persist();
            }
            NewItemKind::Calendar => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_calendar()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 { "Untitled Calendar".to_string() } else { format!("Untitled Calendar {n}") }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.calendar = Some(crate::calendar::CalendarDoc::new());
                    sheet.cells.clear();
                }
                self.active_tab_id = "home".into();
                self.sync_editors_from_active();
                self.persist();
            }
            NewItemKind::Canvas => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_canvas()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 { "Untitled Canvas".to_string() } else { format!("Untitled Canvas {n}") }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.canvas = Some(crate::canvas::CanvasBoard::new());
                    sheet.cells.clear();
                }
                self.active_tab_id = "home".into();
                self.sync_editors_from_active();
                self.persist();
            }
            NewItemKind::Note => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_note()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 {
                        "Untitled Note".to_string()
                    } else {
                        format!("Untitled Note {n}")
                    }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.note = Some(crate::note::Note::new());
                    sheet.cells.clear();
                }
                self.sync_editors_from_active();
                self.persist();
            }
            NewItemKind::Report => {
                self.new_report();
                if !raw_name.is_empty() {
                    if let Some(rep) = self.workbook.active_mut().reports.get_mut(self.active_report_idx) {
                        rep.title = raw_name;
                    }
                }
                self.persist();
            }
            NewItemKind::Deck => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_deck()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 {
                        "Untitled Presentation".to_string()
                    } else {
                        format!("Untitled Presentation {n}")
                    }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.deck = Some(crate::deck::SlideDeck::new());
                    sheet.cells.clear();
                }
                self.active_tab_id = "home".into();
                self.sync_editors_from_active();
                self.deck_reload();
                self.persist();
            }
            NewItemKind::Cards => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_cards()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 {
                        "Untitled Flash Cards".to_string()
                    } else {
                        format!("Untitled Flash Cards {n}")
                    }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.cards = Some(crate::cards::FlashCardDeck::new());
                    sheet.cells.clear();
                }
                self.active_tab_id = "home".into();
                self.sync_editors_from_active();
                self.cards_reload();
                self.persist();
            }
            NewItemKind::Udm => {
                self.push_undo();
                let n = self.workbook.sheets.iter().filter(|s| s.is_udm()).count() + 1;
                let title = if raw_name.is_empty() {
                    if n == 1 {
                        "Untitled UDM".to_string()
                    } else {
                        format!("Untitled UDM {n}")
                    }
                } else {
                    raw_name
                };
                let id = self.workbook.add_sheet(title);
                if let Some(sheet) = self.workbook.sheets.iter_mut().find(|s| s.id == id) {
                    sheet.udm = Some(crate::udm::UdmDiagram::sample());
                    sheet.cells.clear();
                }
                self.active_tab_id = "home".into();
                self.sync_editors_from_active();
                self.persist();
            }
        }
    }

    pub fn open_new_folder_modal(&mut self, tx: &mut Tx) {
        self.popover = PopoverKind::None;
        self.show_new_folder_modal = true;
        self.new_folder_name = TextEdit::new("New Folder");
        self.new_folder_smart = false;
        self.new_folder_filter = TextEdit::new("");
        tx.focus("new-folder-name-input", false);
    }

    pub fn close_new_folder_modal(&mut self) {
        self.show_new_folder_modal = false;
    }

    pub fn confirm_new_folder(&mut self) {
        let name = self.new_folder_name.text.trim().to_string();
        if name.is_empty() {
            return;
        }
        let filter = self.new_folder_filter.text.trim().to_string();
        self.push_undo();
        let fid = self.workbook.add_folder(name, self.new_folder_smart, filter);
        self.workbook.active_folder = Some(fid);
        self.show_new_folder_modal = false;
        self.show_backstage = false;
        self.show_report_writer = false;
        self.show_print_preview = false;
        self.persist();
    }

    pub fn select_folder(&mut self, folder_id: Option<u64>) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        self.workbook.active_folder = folder_id;
        self.popover = PopoverKind::None;
        // If active sheet isn't in the newly selected folder, switch to the first visible sheet
        let active_visible = self
            .workbook
            .sheets
            .iter()
            .find(|s| s.id == self.workbook.active_id)
            .map(|s| self.workbook.sheet_matches_folder(s, folder_id))
            .unwrap_or(false);
        if !active_visible {
            if let Some(first_id) = self
                .workbook
                .sheets
                .iter()
                .find(|s| self.workbook.sheet_matches_folder(s, folder_id))
                .map(|s| s.id)
            {
                self.workbook.active_id = first_id;
                self.active = CellPos::new(0, 0);
                self.sel_end = self.active;
                self.sync_editors_from_active();
            }
        }
        self.persist();
    }

    pub fn move_active_sheet_to_folder(&mut self, folder_id: Option<u64>) {
        self.push_undo();
        self.workbook.active_mut().folder_id = folder_id;
        self.popover = PopoverKind::None;
        self.persist();
    }

    pub fn delete_active_folder(&mut self) {
        if let Some(fid) = self.workbook.active_folder {
            self.push_undo();
            self.workbook.delete_folder(fid);
            self.popover = PopoverKind::None;
            self.persist();
        }
    }

    pub fn open_templates_modal(&mut self) {
        self.popover = PopoverKind::None;
        self.show_templates_modal = true;
    }

    pub fn close_templates_modal(&mut self) {
        self.show_templates_modal = false;
    }

    pub fn toggle_charts(&mut self) {
        self.show_charts = !self.show_charts;
    }

    pub fn add_chart_from_selection(&mut self) {
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active();
        let (label_col, value_col, start_row, end_row) = if a != b && b.col > a.col {
            (a.col, b.col, a.row, b.row)
        } else {
            // Smart default: find first column containing numbers
            let mut vcol = 1.min(sheet.col_count - 1);
            for c in 1..sheet.col_count.min(6) {
                let has_num = (1..sheet.row_count.min(12))
                    .any(|r| matches!(sheet.get_value(CellPos::new(c, r)), crate::formula::Value::Number(_)));
                if has_num {
                    vcol = c;
                    break;
                }
            }
            let mut er = 1usize;
            for r in 1..sheet.row_count.min(12) {
                let lbl = sheet.display_text(CellPos::new(0, r)).to_lowercase();
                if lbl == "total" || lbl.starts_with("total ") {
                    break;
                }
                if matches!(sheet.get_value(CellPos::new(vcol, r)), crate::formula::Value::Number(_)) {
                    er = r;
                }
            }
            (0, vcol, 1, er.max(1))
        };
        let col_title = sheet.display_text(CellPos::new(value_col, 0));
        let title = if col_title.is_empty() { "Chart".into() } else { col_title };
        self.push_undo();
        self.workbook.active_mut().charts.push(ChartSpec {
            title,
            kind: ChartKind::Bar,
            label_col,
            value_col,
            value_col_2: None,
            series_names: None,
            start_row,
            end_row,
            color: 0x2E7D4F,
        });
        self.show_charts = true;
        self.popover = PopoverKind::None;
        self.persist();
    }

    pub fn cycle_chart_kind(&mut self, idx: usize) {
        self.push_undo();
        if let Some(ch) = self.workbook.active_mut().charts.get_mut(idx) {
            ch.kind = ch.kind.next();
        }
        self.persist();
    }

    pub fn delete_chart(&mut self, idx: usize) {
        self.push_undo();
        let charts = &mut self.workbook.active_mut().charts;
        if idx < charts.len() {
            charts.remove(idx);
        }
        self.persist();
    }

    pub fn new_sheet_from_template(&mut self, tpl_id: u64) {
        if self.editing_template_id.is_some() {
            self.finish_editing_template(false);
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let Some(tpl) = self.workbook.templates.iter().find(|t| t.id == tpl_id).cloned() else {
            return;
        };
        self.push_undo();
        let id = self.workbook.next_id;
        self.workbook.next_id += 1;
        let mut sheet = tpl.sheet.clone();
        sheet.id = id;
        sheet.title = tpl.name.clone();
        sheet.time_label = "Just now".into();
        if let Some(fid) = self.workbook.active_folder {
            if self.workbook.folders.iter().any(|f| f.id == fid && !f.is_smart) {
                sheet.folder_id = Some(fid);
            }
        }
        sheet.recalc();
        self.workbook.sheets.insert(0, sheet);
        self.workbook.active_id = id;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.show_templates_modal = false;
        self.show_charts = !self.workbook.active().charts.is_empty();
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn edit_template(&mut self, tpl_id: u64) {
        if self.editing_template_id.is_some() {
            self.finish_editing_template(false);
        }
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let Some(tpl) = self.workbook.templates.iter().find(|t| t.id == tpl_id).cloned() else {
            return;
        };
        self.pre_edit_sheet_id = Some(self.workbook.active_id);
        let temp_id = 900_000 + tpl_id;
        let mut work = tpl.sheet.clone();
        work.id = temp_id;
        work.title = tpl.name.clone();
        work.recalc();
        self.workbook.sheets.retain(|s| s.id != temp_id);
        self.workbook.sheets.push(work);
        self.workbook.active_id = temp_id;
        self.editing_template_id = Some(tpl_id);
        self.editing_template_sheet_id = Some(temp_id);
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.show_templates_modal = false;
        self.show_charts = !self.workbook.active().charts.is_empty();
        self.popover = PopoverKind::None;
        self.sync_editors_from_active();
    }

    pub fn finish_editing_template(&mut self, show_toast: bool) {
        let Some(tpl_id) = self.editing_template_id.take() else { return };
        let temp_id = self.editing_template_sheet_id.take();
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let mut saved_name = String::new();
        if let Some(tid) = temp_id {
            if let Some(pos) = self.workbook.sheets.iter().position(|s| s.id == tid) {
                let mut edited = self.workbook.sheets.remove(pos);
                edited.recalc();
                saved_name = edited.title.clone();
                if let Some(tpl) = self.workbook.templates.iter_mut().find(|t| t.id == tpl_id) {
                    if !saved_name.trim().is_empty() {
                        tpl.name = saved_name.clone();
                    }
                    tpl.sheet = edited;
                }
            }
        }
        if let Some(prev_id) = self.pre_edit_sheet_id.take() {
            if self.workbook.sheets.iter().any(|s| s.id == prev_id) {
                self.workbook.active_id = prev_id;
            } else if let Some(first) = self.workbook.sheets.first() {
                self.workbook.active_id = first.id;
            }
        }
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        if show_toast && !saved_name.is_empty() {
            self.status_toast = Some(format!("Updated template \"{saved_name}\""));
        }
    }

    pub fn save_active_as_template(&mut self) {
        if self.editing_cell {
            self.commit_formula_edit();
        }
        self.sync_title_to_model();
        let mut sheet = self.workbook.active().clone();
        let id = self.workbook.next_template_id.max(1);
        self.workbook.next_template_id = id + 1;
        let name = sheet.title.clone();
        sheet.id = 10_000 + id;
        sheet.recalc();
        self.workbook.templates.push(CustomTemplate {
            id,
            name: name.clone(),
            category: "Custom".into(),
            description: "Saved from your sheet — edit anytime.".into(),
            badge_color: 0xDCECE0,
            sheet,
        });
        self.popover = PopoverKind::None;
        self.status_toast = Some(format!("Saved \"{name}\" as a template"));
        self.persist();
    }

    pub fn delete_template(&mut self, tpl_id: u64) {
        self.workbook.templates.retain(|t| t.id != tpl_id);
        self.persist();
    }

    pub fn restore_default_templates(&mut self) {
        self.workbook.restore_default_templates();
        self.persist();
    }

    pub fn toggle_popover(&mut self, kind: PopoverKind) {
        self.popover = if self.popover == kind {
            PopoverKind::None
        } else {
            kind
        };
    }

    pub fn selected_bounds(&self) -> (CellPos, CellPos) {
        (
            CellPos::new(self.active.col.min(self.sel_end.col), self.active.row.min(self.sel_end.row)),
            CellPos::new(self.active.col.max(self.sel_end.col), self.active.row.max(self.sel_end.row)),
        )
    }

    #[allow(dead_code)]
    pub fn for_each_selected_pos(&self, mut f: impl FnMut(CellPos)) {
        let (a, b) = self.selected_bounds();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                f(CellPos::new(c, r));
            }
        }
    }

    pub fn apply_style_change(&mut self, mut f: impl FnMut(&mut CellStyle)) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active_mut();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                sheet.update_style(CellPos::new(c, r), &mut f);
            }
        }
        self.workbook.active_mut().recalc();
        self.persist();
    }

    pub fn toggle_bold(&mut self) {
        let target = !self.workbook.active().get_style(self.active).bold;
        self.apply_style_change(|st| st.bold = target);
    }

    pub fn toggle_italic(&mut self) {
        let target = !self.workbook.active().get_style(self.active).italic;
        self.apply_style_change(|st| st.italic = target);
    }

    pub fn set_align(&mut self, align: HAlign) {
        self.apply_style_change(|st| st.align = align);
    }

    pub fn set_valign(&mut self, valign: VAlign) {
        self.apply_style_change(|st| st.valign = valign);
    }

    pub fn set_format(&mut self, fmt: NumberFormat) {
        self.apply_style_change(|st| st.format = fmt);
        self.popover = PopoverKind::None;
    }

    pub fn set_text_color(&mut self, color: Option<u32>) {
        self.apply_style_change(|st| st.text_color = color);
        self.popover = PopoverKind::None;
    }

    pub fn set_fill_color(&mut self, color: Option<u32>) {
        self.apply_style_change(|st| st.fill_color = color);
        self.popover = PopoverKind::None;
    }

    pub fn insert_function_snippet(&mut self, snippet: &str, tx: &mut Tx) {
        self.formula_orig_raw = self.workbook.active().get_raw(self.active).to_string();
        self.clear_formula_point();
        self.formula_edit = TextEdit::new(snippet);
        self.editing_cell = true;
        self.popover = PopoverKind::None;
        tx.focus("formula-input", false);
    }

    pub fn move_active(&mut self, dcol: isize, drow: isize, extend: bool) {
        let sheet = self.workbook.active();
        let nc = (self.active.col as isize + dcol)
            .clamp(0, sheet.col_count.saturating_sub(1) as isize) as usize;
        let nr = (self.active.row as isize + drow)
            .clamp(0, sheet.row_count.saturating_sub(1) as isize) as usize;
        self.select_cell(CellPos::new(nc, nr), extend);
    }

    pub fn clear_selected(&mut self) {
        self.push_undo();
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active_mut();
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                if let Some(cell) = sheet.cells.get_mut(&CellPos::new(c, r)) {
                    cell.raw.clear();
                }
            }
        }
        self.workbook.active_mut().recalc();
        self.sync_editors_from_active();
        self.persist();
    }

    pub fn copy_active(&mut self) {
        self.copy_active_with_headers(false);
    }

    pub fn copy_active_with_headers(&mut self, include_headers: bool) {
        let (a, b) = self.selected_bounds();
        let sheet = self.workbook.active();
        let raw = sheet.get_raw(self.active).to_string();
        let style = sheet.get_style(self.active);
        self.clipboard = Some((raw, style, self.active));
        let tsv = sheet.range_to_tsv(a, b, include_headers);
        let _ = write_os_clipboard(&tsv);
        let rows = b.row - a.row + 1;
        let cols = b.col - a.col + 1;
        if rows > 1 || cols > 1 || include_headers {
            self.status_toast = Some(if include_headers {
                format!("Copied {rows}×{cols} with headers")
            } else {
                format!("Copied {rows}×{cols} range")
            });
        }
    }

    pub fn paste_active(&mut self) {
        if let Some(os_text) = read_os_clipboard() {
            let trimmed = os_text.trim_end_matches(&['\r', '\n'][..]);
            if trimmed.contains('\t') || trimmed.contains('\n') {
                self.push_undo();
                let base_c = self.active.col;
                let base_r = self.active.row;
                let sheet = self.workbook.active_mut();
                for (dr, line) in trimmed.split('\n').enumerate() {
                    let r = base_r + dr;
                    if r >= sheet.row_count {
                        sheet.row_count = r + 10;
                    }
                    for (dc, cell_val) in line.trim_end_matches('\r').split('\t').enumerate() {
                        let c = base_c + dc;
                        if c >= sheet.col_count {
                            sheet.col_count = c + 4;
                            sheet.col_widths.resize(sheet.col_count, 118.0);
                        }
                        sheet.set_cell(c, r, cell_val.to_string(), sheet.get_style(CellPos::new(c, r)));
                    }
                }
                sheet.recalc();
                self.sync_editors_from_active();
                self.persist();
                return;
            }
        }
        let Some((raw, style, src)) = self.clipboard.clone() else { return };
        self.push_undo();
        let dc = self.active.col as isize - src.col as isize;
        let dr = self.active.row as isize - src.row as isize;
        let new_raw = if raw.starts_with('=') {
            shift_formula_refs(&raw, dc, dr)
        } else {
            raw
        };
        let sheet = self.workbook.active_mut();
        sheet.set_cell(self.active.col, self.active.row, new_raw, style);
        sheet.recalc();
        self.sync_editors_from_active();
        self.persist();
    }

    /// Portal Open dialog offering one file type (the portal always adds "All files").
    fn pick_file_dialog(title: &str, label: &str, exts: &[&str]) -> Option<PathBuf> {
        crate::platform::pick_file(title, &[(label, exts)]).ok().flatten()
    }

    fn insert_imported_sheets(&mut self, mut sheets: Vec<Sheet>, source_name: &str) {
        if sheets.is_empty() {
            self.status_toast = Some(format!("No sheets found in {source_name}"));
            return;
        }
        self.push_undo();
        let active_regular_folder = self.workbook.active_folder.filter(|fid| {
            self.workbook.folders.iter().any(|f| f.id == *fid && !f.is_smart)
        });
        let count = sheets.len();
        let first_id = sheets[0].id;
        for (i, mut sheet) in sheets.drain(..).enumerate() {
            sheet.folder_id = active_regular_folder;
            sheet.recalc();
            self.workbook.next_id = self.workbook.next_id.max(sheet.id + 1);
            self.workbook.sheets.insert(i, sheet);
        }
        self.workbook.active_id = first_id;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(if count == 1 {
            format!("Imported {source_name}")
        } else {
            format!("Imported {count} sheets from {source_name}")
        });
    }

    pub fn import_excel_dialog(&mut self) {
        self.popover = PopoverKind::None;
        let Some(path) = Self::pick_file_dialog(
            "Import Excel Workbook",
            "Spreadsheets",
            &["xlsx", "xls", "xlsm", "xlsb", "ods"],
        ) else {
            return;
        };
        self.import_excel_path(&path);
    }

    pub fn import_excel_path(&mut self, path: &std::path::Path) {
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "workbook.xlsx".into());
        match parse_excel_file(path, self.workbook.next_id) {
            Ok(sheets) => self.insert_imported_sheets(sheets, &file_name),
            Err(err) => self.status_toast = Some(err),
        }
    }

    pub fn import_numbers_dialog(&mut self) {
        self.popover = PopoverKind::None;
        let Some(path) = Self::pick_file_dialog(
            "Import Apple Numbers File",
            "Apple Numbers files",
            &["numbers"],
        ) else {
            return;
        };
        self.import_numbers_path(&path);
    }

    pub fn import_numbers_path(&mut self, path: &std::path::Path) {
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "document.numbers".into());
        match parse_numbers_file(path, self.workbook.next_id) {
            Ok(sheets) => self.insert_imported_sheets(sheets, &file_name),
            Err(err) => self.status_toast = Some(err),
        }
    }

    pub fn import_qfx_dialog(&mut self) {
        self.popover = PopoverKind::None;
        let Some(path) = Self::pick_file_dialog(
            "Import QFX / OFX Bank Statement",
            "QFX / OFX statements",
            &["qfx", "ofx"],
        ) else {
            return;
        };
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "statement.qfx".into());
        let Ok(content) = std::fs::read_to_string(&path) else {
            self.status_toast = Some(format!("Failed to read {file_name}"));
            return;
        };
        self.import_qfx_content(&content, &file_name);
    }

    pub fn import_qfx_content(&mut self, content: &str, source_name: &str) {
        let stmt = parse_qfx(content);
        if stmt.transactions.is_empty() {
            self.status_toast = Some(format!("No transactions found in {source_name}"));
            return;
        }
        self.push_undo();

        // Check if active sheet is already a Checkbook Register layout
        let is_register = self
            .workbook
            .active()
            .display_text(CellPos::new(7, 0))
            .eq_ignore_ascii_case("balance")
            && self
                .workbook
                .active()
                .display_text(CellPos::new(5, 0))
                .to_lowercase()
                .contains("payment");

        if !is_register {
            let id = self.workbook.next_id;
            self.workbook.next_id += 1;
            let mut reg = crate::samples::checkbook_register(id);
            reg.title = format!("Register — {}", source_name.trim_end_matches(".qfx").trim_end_matches(".ofx").trim_end_matches(".QFX").trim_end_matches(".OFX"));
            // Keep headers (row 0) and replace starter rows with clean opening balance row
            reg.cells.retain(|p, _| p.row == 0);
            reg.set_cell(0, 1, stmt.transactions[0].date.clone(), CellStyle::default());
            reg.set_cell(2, 1, "Opening Balance", CellStyle { bold: true, ..CellStyle::default() });
            reg.set_cell(3, 1, "Opening", CellStyle { align: HAlign::Center, fill_color: Some(0xF1F3F1), ..CellStyle::default() });
            reg.set_cell(4, 1, "Cleared", CellStyle { align: HAlign::Center, fill_color: Some(0xD9F0DC), ..CellStyle::default() });
            let opening = if let Some(ledger) = stmt.ledger_balance {
                let net: f64 = stmt.transactions.iter().map(|t| t.amount).sum();
                (ledger - net).max(0.0)
            } else {
                0.0
            };
            reg.set_cell(6, 1, format!("{opening:.2}"), CellStyle { align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() });
            reg.set_cell(7, 1, "=G2-F2", CellStyle { bold: true, align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() });
            if let Some(fid) = self.workbook.active_folder {
                if self.workbook.folders.iter().any(|f| f.id == fid && !f.is_smart) {
                    reg.folder_id = Some(fid);
                }
            }
            self.workbook.sheets.insert(0, reg);
            self.workbook.active_id = id;
        }

        let sheet = self.workbook.active_mut();
        // Collect existing (date, payee_lower, amount_cents) for duplicate skipping
        let mut seen = std::collections::HashSet::new();
        let mut last_row = 1usize;
        for r in 1..sheet.row_count {
            let date = sheet.display_text(CellPos::new(0, r));
            let payee = sheet.display_text(CellPos::new(2, r));
            if !date.is_empty() || !payee.is_empty() {
                last_row = r;
                let pay = sheet.get_value(CellPos::new(5, r)).to_number().unwrap_or(0.0);
                let dep = sheet.get_value(CellPos::new(6, r)).to_number().unwrap_or(0.0);
                let net_cents = ((dep - pay) * 100.0).round() as i64;
                seen.insert((date, payee.to_lowercase(), net_cents));
            }
        }

        let mut added = 0usize;
        let mut skipped = 0usize;
        let currency = CellStyle { align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() };
        let currency_b = CellStyle { bold: true, align: HAlign::Right, format: NumberFormat::Currency, ..CellStyle::default() };

        for txn in stmt.transactions {
            let cents = (txn.amount * 100.0).round() as i64;
            let key = (txn.date.clone(), txn.payee.to_lowercase(), cents);
            if seen.contains(&key) {
                skipped += 1;
                continue;
            }
            seen.insert(key);
            last_row += 1;
            if last_row >= sheet.row_count {
                sheet.row_count = last_row + 15;
            }
            let r = last_row;
            let rn = r + 1;
            let prev = r;
            let (cat, cat_fill) = guess_category(&txn.payee, txn.amount);

            sheet.set_cell(0, r, txn.date, CellStyle::default());
            if !txn.check_num.is_empty() {
                sheet.set_cell(1, r, txn.check_num, CellStyle { align: HAlign::Center, ..CellStyle::default() });
            }
            sheet.set_cell(2, r, txn.payee, CellStyle::default());
            sheet.set_cell(3, r, cat, CellStyle { align: HAlign::Center, fill_color: Some(cat_fill), text_color: Some(0x283029), ..CellStyle::default() });
            sheet.set_cell(4, r, "Cleared", CellStyle { align: HAlign::Center, fill_color: Some(0xD9F0DC), text_color: Some(0x283029), ..CellStyle::default() });
            if txn.amount < 0.0 {
                sheet.set_cell(5, r, format!("{:.2}", txn.amount.abs()), currency);
            } else if txn.amount > 0.0 {
                sheet.set_cell(6, r, format!("{:.2}", txn.amount), currency);
            }
            sheet.set_cell(7, r, format!("=H{prev}-F{rn}+G{rn}"), currency_b);
            added += 1;
        }

        // Update or add Running Balance chart
        if let Some(ch) = sheet.charts.iter_mut().find(|c| c.value_col == 7) {
            ch.end_row = last_row;
        } else {
            sheet.charts.push(ChartSpec {
                title: "Running Balance".into(),
                kind: ChartKind::Line,
                label_col: 0,
                value_col: 7,
                value_col_2: None,
                series_names: None,
                start_row: 1,
                end_row: last_row,
                color: 0x2E7D4F,
            });
        }

        sheet.recalc();
        self.show_charts = true;
        self.active = CellPos::new(0, 0);
        self.sel_end = self.active;
        self.sync_editors_from_active();
        self.persist();
        self.status_toast = Some(if skipped > 0 {
            format!("Imported {added} transactions from {source_name} (skipped {skipped} duplicates)")
        } else {
            format!("Imported {added} transactions from {source_name}")
        });
    }

    pub fn export_active_csv(&mut self) {
        let csv = self.workbook.active().to_csv();
        let safe_name: String = self
            .workbook
            .active()
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
            .collect();
        if let Some(dir) = downloads_dir() {
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join(format!("{safe_name}.csv"));
            match std::fs::write(&path, csv) {
                Ok(()) => {
                    self.status_toast = Some(format!("Saved CSV to Downloads/{safe_name}.csv"));
                }
                Err(e) => {
                    self.status_toast = Some(format!("Failed to save CSV: {e}"));
                }
            }
        }
        self.popover = PopoverKind::None;
    }

    pub fn formula_refs_for_active(&self) -> Vec<(CellPos, CellPos)> {
        if self.editing_cell && self.formula_edit.text.starts_with('=') {
            return extract_refs(&self.formula_edit.text);
        }
        Vec::new()
    }
}

/// The user's Downloads folder (XDG user-dirs aware).
fn downloads_dir() -> Option<PathBuf> {
    crate::platform::downloads_dir()
}

fn write_os_clipboard(text: &str) -> bool {
    crate::platform::clipboard_write(text)
}

fn read_os_clipboard() -> Option<String> {
    crate::platform::clipboard_read()
}

#[cfg(test)]
mod point_mode_tests {
    use super::*;

    #[test]
    fn interactive_point_mode_arrows_ranges_and_cancel() {
        let mut s = AppState::with_samples();
        s.switch_sheet(2);
        s.active = CellPos::new(2, 1); // C2
        s.sel_end = s.active;
        s.workbook.active_mut().set_raw(CellPos::new(0, 1), "10".into());
        s.workbook.active_mut().set_raw(CellPos::new(1, 1), "20".into());
        s.workbook.active_mut().set_raw(CellPos::new(1, 2), "30".into());

        // Start typing '='
        s.formula_orig_raw = "99".into();
        s.editing_cell = true;
        s.formula_edit = TextEdit::new("=");
        assert!(s.can_point_formula_ref());

        // Arrow Left -> B2, Arrow Left again -> A2
        s.point_formula_step(-1, 0, false);
        assert_eq!(s.formula_edit.text, "=B2");
        s.point_formula_step(-1, 0, false);
        assert_eq!(s.formula_edit.text, "=A2");

        // Operator '+' locks A2, next Arrow Left starts fresh from C2 -> B2
        s.clear_formula_point();
        s.formula_edit = TextEdit::new("=A2+");
        s.point_formula_step(-1, 0, false);
        assert_eq!(s.formula_edit.text, "=A2+B2");

        // Commit evaluates =A2+B2 => 30
        s.commit_formula_edit();
        assert_eq!(s.workbook.active().get_raw(CellPos::new(2, 1)), "=A2+B2");
        assert_eq!(s.workbook.active().get_value(CellPos::new(2, 1)).to_number().unwrap(), 30.0);

        // Function range building with Shift+Arrow + auto-close paren on commit
        s.active = CellPos::new(2, 3); // C4
        s.editing_cell = true;
        s.formula_edit = TextEdit::new("=SUM(");
        s.point_formula_step(-1, -1, false); // B3
        assert_eq!(s.formula_edit.text, "=SUM(B3");
        s.point_formula_step(0, -1, true); // B2:B3
        assert_eq!(s.formula_edit.text, "=SUM(B2:B3");
        s.commit_formula_edit();
        assert_eq!(s.workbook.active().get_raw(CellPos::new(2, 3)), "=SUM(B2:B3)");
        assert_eq!(s.workbook.active().get_value(CellPos::new(2, 3)).to_number().unwrap(), 50.0);

        // Escape restores original value
        s.active = CellPos::new(2, 1);
        s.formula_orig_raw = "=A2+B2".into();
        s.editing_cell = true;
        s.formula_edit = TextEdit::new("=BAD");
        s.cancel_formula_edit();
        assert!(!s.editing_cell);
        assert_eq!(s.formula_edit.text, "=A2+B2");
    }
}
