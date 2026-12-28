use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::formula::{CellPos, col_to_letters, format_plain_number};
use crate::model::{HAlign, NumberFormat, Sheet};
use crate::page_setup::{PageOrientation, PaperSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ReportTemplateKind {
    #[default]
    IncomeStatement,
    AccountStatement,
    PackingList,
    SalesDashboard,
    Blank,
}

#[allow(dead_code)]
impl ReportTemplateKind {
    pub const ALL: &'static [ReportTemplateKind] = &[
        ReportTemplateKind::IncomeStatement,
        ReportTemplateKind::AccountStatement,
        ReportTemplateKind::PackingList,
        ReportTemplateKind::SalesDashboard,
        ReportTemplateKind::Blank,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ReportTemplateKind::IncomeStatement => "Income Statement",
            ReportTemplateKind::AccountStatement => "Account Statement",
            ReportTemplateKind::PackingList => "Packing List",
            ReportTemplateKind::SalesDashboard => "Sales Dashboard",
            ReportTemplateKind::Blank => "Blank Banded",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            ReportTemplateKind::IncomeStatement => "Income",
            ReportTemplateKind::AccountStatement => "Statement",
            ReportTemplateKind::PackingList => "Packing",
            ReportTemplateKind::SalesDashboard => "Dashboard",
            ReportTemplateKind::Blank => "Blank",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BandKind {
    ReportHeader,
    PageHeader,
    GroupHeader,
    Detail,
    GroupFooter,
    ReportFooter,
    PageFooter,
}

impl BandKind {
    pub fn short_code(&self) -> &'static str {
        match self {
            BandKind::ReportHeader => "RH",
            BandKind::PageHeader => "PH",
            BandKind::GroupHeader => "GH1",
            BandKind::Detail => "D",
            BandKind::GroupFooter => "GF1",
            BandKind::ReportFooter => "RF",
            BandKind::PageFooter => "PF",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            BandKind::ReportHeader => "Report Header",
            BandKind::PageHeader => "Page Header",
            BandKind::GroupHeader => "Group Header #1",
            BandKind::Detail => "Details",
            BandKind::GroupFooter => "Group Footer #1",
            BandKind::ReportFooter => "Report Footer",
            BandKind::PageFooter => "Page Footer",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialFieldKind {
    PageNumber,
    PageNOfM,
    TotalPages,
    PrintDate,
    ReportTitle,
    RecordNumber,
    RecordCount,
    GroupName,
}

impl SpecialFieldKind {
    pub const ALL: &'static [SpecialFieldKind] = &[
        SpecialFieldKind::PageNOfM,
        SpecialFieldKind::PageNumber,
        SpecialFieldKind::TotalPages,
        SpecialFieldKind::PrintDate,
        SpecialFieldKind::ReportTitle,
        SpecialFieldKind::RecordNumber,
        SpecialFieldKind::RecordCount,
        SpecialFieldKind::GroupName,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SpecialFieldKind::PageNumber => "Page Number",
            SpecialFieldKind::PageNOfM => "Page N of M",
            SpecialFieldKind::TotalPages => "Total Page Count",
            SpecialFieldKind::PrintDate => "Print Date",
            SpecialFieldKind::ReportTitle => "Report Title",
            SpecialFieldKind::RecordNumber => "Record Number",
            SpecialFieldKind::RecordCount => "Record Count",
            SpecialFieldKind::GroupName => "Group Name",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportAgg {
    Sum,
    Avg,
    Count,
    Min,
    Max,
}

impl ReportAgg {
    pub fn label(&self) -> &'static str {
        match self {
            ReportAgg::Sum => "Sum",
            ReportAgg::Avg => "Avg",
            ReportAgg::Count => "Count",
            ReportAgg::Min => "Min",
            ReportAgg::Max => "Max",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportChartKind {
    Bar,
    HorizontalBar,
    Line,
    Pie,
}

impl ReportChartKind {
    pub fn label(&self) -> &'static str {
        match self {
            ReportChartKind::Bar => "Bar",
            ReportChartKind::HorizontalBar => "H-Bar",
            ReportChartKind::Line => "Line",
            ReportChartKind::Pie => "Pie",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ReportControlKind {
    Label { text: String },
    Field { col: usize },
    SpecialField(SpecialFieldKind),
    Formula { name: String, expr: String },
    RunningTotal { col: usize, agg: ReportAgg },
    SummaryBox { title: String, col: usize, agg: ReportAgg },
    Chart {
        title: String,
        kind: ReportChartKind,
        label_col: usize,
        value_col: usize,
    },
    Barcode {
        label: String,
        kind: crate::barcode::BarcodeKind,
        value: String,
    },
    CrossTab {
        title: String,
        row_col: usize,
        col_col: usize,
        value_col: usize,
        agg: ReportAgg,
    },
    Subreport {
        report_id: u64,
        title: String,
        link_parent_col: usize,
        link_child_col: usize,
    },
    NoteBox { title: String, body: String },
    AddressBlock { title: String, lines: Vec<String> },
    Rule,
}

impl ReportControlKind {
    pub fn short_label(&self) -> String {
        match self {
            ReportControlKind::Label { text } => {
                if text.len() > 20 {
                    format!("{}…", &text[..19])
                } else {
                    text.clone()
                }
            }
            ReportControlKind::Field { col } => format!("{{{}}}", col_to_letters(*col)),
            ReportControlKind::SpecialField(k) => k.label().to_string(),
            ReportControlKind::Formula { name, .. } => format!("fx {name}"),
            ReportControlKind::RunningTotal { col, agg } => {
                format!("RT {}({})", agg.label(), col_to_letters(*col))
            }
            ReportControlKind::SummaryBox { title, .. } => format!("KPI: {title}"),
            ReportControlKind::Chart { title, kind, .. } => format!("Chart({}): {title}", kind.label()),
            ReportControlKind::Barcode { label, kind, .. } => format!("{}({label})", kind.short_label()),
            ReportControlKind::CrossTab { title, .. } => format!("Cross-Tab: {title}"),
            ReportControlKind::Subreport { title, .. } => format!("Subreport: {title}"),
            ReportControlKind::NoteBox { title, .. } => format!("Note: {title}"),
            ReportControlKind::AddressBlock { title, .. } => title.clone(),
            ReportControlKind::Rule => "Horizontal Rule".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupSpec {
    pub col: usize,
    #[serde(default)]
    pub descending: bool,
    #[serde(default)]
    pub new_page_before: bool,
    #[serde(default)]
    pub keep_together: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RunningTotalReset {
    #[default]
    Never,
    OnGroup(usize),
    OnPage,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunningTotalDef {
    pub id: u64,
    pub name: String,
    pub col: usize,
    pub agg: ReportAgg,
    #[serde(default)]
    pub reset: RunningTotalReset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum JoinType {
    #[default]
    Inner,
    Left,
    Right,
    Full,
}

impl JoinType {
    pub fn sql_keyword(self) -> &'static str {
        match self {
            JoinType::Inner => "INNER JOIN",
            JoinType::Left => "LEFT JOIN",
            JoinType::Right => "RIGHT JOIN",
            JoinType::Full => "FULL OUTER JOIN",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportJoin {
    pub left_table: String,
    pub left_col: String,
    pub right_table: String,
    pub right_col: String,
    #[serde(default)]
    pub join_type: JoinType,
}

fn quote_sql_ident(ident: &str) -> String {
    let escaped = ident.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

impl ReportJoin {
    pub fn to_sql_clause(&self) -> String {
        format!(
            "{} {} ON {}.{} = {}.{}",
            self.join_type.sql_keyword(),
            quote_sql_ident(&self.right_table),
            quote_sql_ident(&self.left_table),
            quote_sql_ident(&self.left_col),
            quote_sql_ident(&self.right_table),
            quote_sql_ident(&self.right_col)
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportControl {
    pub id: u64,
    pub kind: ReportControlKind,
    #[serde(default)]
    pub w_pct: f32,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub w: f32,
    #[serde(default)]
    pub h: f32,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default = "default_font_sz")]
    pub font_size: f32,
    #[serde(default)]
    pub align: HAlign,
    #[serde(default)]
    pub color: Option<u32>,
    #[serde(default)]
    pub bg: Option<u32>,
    #[serde(default)]
    pub suppress_if: String,
    #[serde(default)]
    pub color_if_positive: Option<u32>,
    #[serde(default)]
    pub color_if_negative: Option<u32>,
}

fn default_font_sz() -> f32 {
    10.5
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportBand {
    pub id: u64,
    pub kind: BandKind,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub bg: Option<u32>,
    #[serde(default)]
    pub keep_together: bool,
    #[serde(default)]
    pub new_page_before: bool,
    #[serde(default)]
    pub new_page_after: bool,
    #[serde(default)]
    pub suppress_blank: bool,
    #[serde(default = "default_true")]
    pub can_grow: bool,
    #[serde(default)]
    pub suppress_formula: String,
    #[serde(default)]
    pub controls: Vec<ReportControl>,
}

impl ReportBand {
    pub fn simple(id: u64, kind: BandKind, visible: bool, bg: Option<u32>, controls: Vec<ReportControl>) -> Self {
        Self {
            id,
            kind,
            visible,
            bg,
            keep_together: false,
            new_page_before: false,
            new_page_after: false,
            suppress_blank: false,
            can_grow: true,
            suppress_formula: String::new(),
            controls,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportParameter {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub col: Option<usize>,
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportDef {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub template: ReportTemplateKind,
    #[serde(default)]
    pub group_by_col: Option<usize>,
    /// Multi-level nested grouping (Crystal Reports GH1/GH2/…).
    #[serde(default)]
    pub groups: Vec<GroupSpec>,
    /// Stateful running totals (reset on group, page, or never).
    #[serde(default)]
    pub running_totals: Vec<RunningTotalDef>,
    /// Multi-table SQL join definitions (auto-suggestable from UDM diagrams).
    #[serde(default)]
    pub joins: Vec<ReportJoin>,
    #[serde(default)]
    pub snap_to_grid: bool,
    #[serde(default = "default_grid_size")]
    pub grid_size: f32,
    #[serde(default)]
    pub sort_col: Option<usize>,
    #[serde(default = "default_true")]
    pub sort_asc: bool,
    #[serde(default = "default_true")]
    pub show_group_totals: bool,
    #[serde(default = "default_true")]
    pub repeat_page_header: bool,
    #[serde(default = "default_accent")]
    pub accent_color: u32,
    #[serde(default)]
    pub paper: PaperSize,
    #[serde(default)]
    pub orientation: PageOrientation,
    #[serde(default)]
    pub parameters: Vec<ReportParameter>,
    #[serde(default)]
    pub bands: Vec<ReportBand>,
    #[serde(default)]
    pub imported_from: Option<String>,
}

fn default_accent() -> u32 {
    0x236B42
}

fn default_grid_size() -> f32 {
    8.0
}

#[derive(Clone, Debug)]
pub struct ReportGroupBookmark {
    pub label: String,
    pub row_count: usize,
    pub page_idx: usize,
    pub subtotal: Option<f64>,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub enum RenderedLine {
    GroupHeader { label: String, count: usize },
    Detail { row_idx: usize, record_num: usize, running_val: Option<f64> },
    GroupFooter { label: String, count: usize, agg_values: Vec<(usize, String)> },
}

#[derive(Clone, Debug)]
pub struct RenderedPage {
    pub page_num: usize,
    pub show_report_header: bool,
    pub show_report_footer: bool,
    pub lines: Vec<RenderedLine>,
}

#[derive(Clone, Debug)]
pub struct RenderedReport {
    pub pages: Vec<RenderedPage>,
    pub group_bookmarks: Vec<ReportGroupBookmark>,
    pub filtered_rows: Vec<usize>,
    pub col_grand_totals: HashMap<usize, String>,
    pub print_date: String,
}

pub fn pick_label_and_value_cols(sheet: &Sheet) -> (usize, Vec<usize>) {
    let last = sheet.last_data_row();
    let mut text_col = 0usize;
    let mut found_text = false;
    let mut num_cols = Vec::new();
    for c in 0..sheet.col_count {
        if !sheet.col_has_any_data(c) {
            continue;
        }
        let mut nums = 0usize;
        let mut texts = 0usize;
        for r in 1..=last {
            let pos = CellPos::new(c, r);
            if sheet.get_value(pos).to_number().is_ok() {
                nums += 1;
            } else if !sheet.display_text(pos).trim().is_empty() {
                texts += 1;
            }
        }
        if !found_text && texts > 0 {
            text_col = c;
            found_text = true;
        }
        if nums > 0 {
            num_cols.push(c);
        }
    }
    if num_cols.is_empty() && sheet.col_count > 1 {
        num_cols.push(1);
    }
    (text_col, num_cols)
}

pub fn create_report_from_template(
    id: u64,
    template: ReportTemplateKind,
    sheet: &Sheet,
) -> ReportDef {
    let (label_col, num_cols) = pick_label_and_value_cols(sheet);
    let primary_val = num_cols.first().copied().unwrap_or(0);
    let secondary_val = num_cols.get(1).copied().unwrap_or(primary_val);
    let active_cols: Vec<usize> = (0..sheet.col_count)
        .filter(|&c| sheet.col_has_any_data(c))
        .take(6)
        .collect();
    let cols = if active_cols.is_empty() {
        vec![0, 1, 2]
    } else {
        active_cols
    };
    let col_w = (100.0 / cols.len().max(1) as f32).clamp(12.0, 50.0);

    let mut next_cid = 1u64;
    let mut mk = |kind: ReportControlKind, w_pct: f32, bold: bool, font_size: f32, align: HAlign, color: Option<u32>, bg: Option<u32>| {
        let cid = next_cid;
        next_cid += 1;
        ReportControl {
            id: cid,
            kind,
            w_pct,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 22.0,
            bold,
            italic: false,
            font_size,
            align,
            color,
            bg,
            suppress_if: String::new(),
            color_if_positive: None,
            color_if_negative: None,
        }
    };

    let (title, subtitle, accent, orient, group_by, rh_controls, rf_controls) = match template {
        ReportTemplateKind::IncomeStatement => {
            let group_candidate = if cols.len() >= 4 { Some(cols[0]) } else { None };
            (
                format!("{} — Income Statement", sheet.title),
                "Consolidated Financial Summary · Multi-level Groups & Subtotals".to_string(),
                0x236B42,
                PageOrientation::Portrait,
                group_candidate,
                vec![
                    mk(ReportControlKind::SummaryBox { title: "Primary Total".into(), col: primary_val, agg: ReportAgg::Sum }, 33.0, true, 12.0, HAlign::Left, Some(0x236B42), Some(0xEDF4EE)),
                    mk(ReportControlKind::SummaryBox { title: "Average".into(), col: primary_val, agg: ReportAgg::Avg }, 33.0, true, 12.0, HAlign::Left, Some(0x1F2320), Some(0xF5F6F4)),
                    mk(ReportControlKind::SummaryBox { title: "Records".into(), col: label_col, agg: ReportAgg::Count }, 34.0, true, 12.0, HAlign::Left, Some(0x1F2320), Some(0xF5F6F4)),
                    mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None),
                ],
                vec![
                    mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None),
                    mk(ReportControlKind::SummaryBox { title: "Grand Total".into(), col: primary_val, agg: ReportAgg::Sum }, 50.0, true, 11.5, HAlign::Right, Some(0x236B42), Some(0xEDF4EE)),
                    mk(ReportControlKind::SummaryBox { title: "Comparison Total".into(), col: secondary_val, agg: ReportAgg::Sum }, 50.0, true, 11.5, HAlign::Right, Some(0x1F2320), Some(0xF5F6F4)),
                ],
            )
        }
        ReportTemplateKind::AccountStatement => (
            format!("{} — Account Statement", sheet.title),
            "Snapshot Summary · Trend Visuals · Holdings & Activity Detail".to_string(),
            0x2557A7,
            PageOrientation::Portrait,
            None,
            vec![
                mk(ReportControlKind::SummaryBox { title: "Total Value".into(), col: primary_val, agg: ReportAgg::Sum }, 50.0, true, 12.0, HAlign::Left, Some(0x2557A7), Some(0xEBF1FA)),
                mk(
                    ReportControlKind::NoteBox {
                        title: "ACCOUNT NOTES".into(),
                        body: "Values reflect live spreadsheet calculations. Review detail rows below and adjust parameters to slice by category or period.".into(),
                    },
                    50.0,
                    false,
                    9.5,
                    HAlign::Left,
                    Some(0x1F2320),
                    Some(0xF5F7FB),
                ),
                mk(
                    ReportControlKind::Chart {
                        title: "Period Performance".into(),
                        kind: ReportChartKind::Line,
                        label_col,
                        value_col: primary_val,
                    },
                    50.0,
                    false,
                    10.0,
                    HAlign::Left,
                    Some(0x2557A7),
                    None,
                ),
                mk(
                    ReportControlKind::Chart {
                        title: "Breakdown".into(),
                        kind: ReportChartKind::Pie,
                        label_col,
                        value_col: secondary_val,
                    },
                    50.0,
                    false,
                    10.0,
                    HAlign::Left,
                    Some(0x2557A7),
                    None,
                ),
            ],
            vec![
                mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None),
                mk(ReportControlKind::Label { text: "End of Statement".into() }, 50.0, true, 10.5, HAlign::Left, Some(0x6B726D), None),
                mk(ReportControlKind::SummaryBox { title: "Closing Total".into(), col: primary_val, agg: ReportAgg::Sum }, 50.0, true, 11.0, HAlign::Right, Some(0x2557A7), Some(0xEBF1FA)),
            ],
        ),
        ReportTemplateKind::PackingList => (
            format!("Order Packing List — {}", sheet.title),
            "Inspect contents immediately upon arrival · Live Sheet Line Items".to_string(),
            0xB45309,
            PageOrientation::Portrait,
            None,
            vec![
                mk(
                    ReportControlKind::AddressBlock {
                        title: "SHIP FROM".into(),
                        lines: vec!["Omabinder Warehouse".into(), "2001 Meridian Way".into(), "Portland, OR 97204".into()],
                    },
                    50.0,
                    false,
                    9.5,
                    HAlign::Left,
                    Some(0x1F2320),
                    Some(0xFEF7EC),
                ),
                mk(
                    ReportControlKind::AddressBlock {
                        title: "SHIP TO".into(),
                        lines: vec!["Recipient / Department".into(), "140 Market Street".into(), "San Francisco, CA 94105".into()],
                    },
                    50.0,
                    false,
                    9.5,
                    HAlign::Left,
                    Some(0x1F2320),
                    Some(0xFEF7EC),
                ),
                mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None),
            ],
            vec![
                mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None),
                mk(ReportControlKind::Label { text: "Received By: ______________________    Date: ____________".into() }, 70.0, false, 9.5, HAlign::Left, Some(0x4E5550), None),
                mk(ReportControlKind::SummaryBox { title: "Line Count".into(), col: label_col, agg: ReportAgg::Count }, 30.0, true, 10.5, HAlign::Right, Some(0xB45309), Some(0xFEF7EC)),
            ],
        ),
        ReportTemplateKind::SalesDashboard => (
            format!("{} — Executive Dashboard", sheet.title),
            "Quarter-to-Date Visual Review & Paginated Detail".to_string(),
            0x0F4C81,
            PageOrientation::Landscape,
            None,
            vec![
                mk(
                    ReportControlKind::Chart {
                        title: "Top Items Comparison".into(),
                        kind: ReportChartKind::HorizontalBar,
                        label_col,
                        value_col: primary_val,
                    },
                    50.0,
                    false,
                    10.0,
                    HAlign::Left,
                    Some(0x0F4C81),
                    None,
                ),
                mk(
                    ReportControlKind::Chart {
                        title: "Performance Trend".into(),
                        kind: ReportChartKind::Bar,
                        label_col,
                        value_col: secondary_val,
                    },
                    50.0,
                    false,
                    10.0,
                    HAlign::Left,
                    Some(0x0F4C81),
                    None,
                ),
                mk(ReportControlKind::SummaryBox { title: "Total".into(), col: primary_val, agg: ReportAgg::Sum }, 33.0, true, 11.5, HAlign::Left, Some(0x0F4C81), Some(0xEAF2FA)),
                mk(ReportControlKind::SummaryBox { title: "High".into(), col: primary_val, agg: ReportAgg::Max }, 33.0, true, 11.5, HAlign::Left, Some(0x16A34A), Some(0xECFDF3)),
                mk(ReportControlKind::SummaryBox { title: "Low".into(), col: primary_val, agg: ReportAgg::Min }, 34.0, true, 11.5, HAlign::Left, Some(0xD97706), Some(0xFFFBEB)),
            ],
            vec![
                mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None),
                mk(ReportControlKind::SummaryBox { title: "Dashboard Grand Total".into(), col: primary_val, agg: ReportAgg::Sum }, 100.0, true, 11.5, HAlign::Right, Some(0x0F4C81), Some(0xEAF2FA)),
            ],
        ),
        ReportTemplateKind::Blank => (
            format!("{} Report", sheet.title),
            "Custom Banded Report".to_string(),
            0x236B42,
            PageOrientation::Portrait,
            None,
            vec![mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None)],
            vec![mk(ReportControlKind::Rule, 100.0, false, 10.0, HAlign::Left, None, None)],
        ),
    };

    let mut ph_controls = Vec::new();
    let mut detail_controls = Vec::new();
    let mut gf_controls = Vec::new();
    for &c in &cols {
        let h_raw = sheet.display_text(CellPos::new(c, 0));
        let h_lbl = if h_raw.trim().is_empty() {
            col_to_letters(c)
        } else {
            h_raw.trim().to_string()
        };
        let is_num = num_cols.contains(&c);
        let al = if is_num { HAlign::Right } else { HAlign::Left };
        ph_controls.push(mk(ReportControlKind::Label { text: h_lbl }, col_w, true, 10.0, al, Some(0xFFFFFF), Some(accent)));
        detail_controls.push(mk(ReportControlKind::Field { col: c }, col_w, false, 10.0, al, None, None));
        if is_num {
            gf_controls.push(mk(ReportControlKind::RunningTotal { col: c, agg: ReportAgg::Sum }, col_w, true, 9.8, HAlign::Right, Some(accent), None));
        }
    }

    let pf_controls = vec![
        mk(ReportControlKind::SpecialField(SpecialFieldKind::PrintDate), 34.0, false, 8.8, HAlign::Left, Some(0x6B726D), None),
        mk(ReportControlKind::SpecialField(SpecialFieldKind::RecordCount), 32.0, false, 8.8, HAlign::Center, Some(0x6B726D), None),
        mk(ReportControlKind::SpecialField(SpecialFieldKind::PageNOfM), 34.0, true, 8.8, HAlign::Right, Some(0x6B726D), None),
    ];

    let param_label = {
        let h = sheet.display_text(CellPos::new(label_col, 0));
        if h.trim().is_empty() {
            format!("Filter {}", col_to_letters(label_col))
        } else {
            format!("Filter {}", h.trim())
        }
    };

    ReportDef {
        id,
        title,
        subtitle,
        template,
        group_by_col: group_by,
        groups: group_by
            .map(|col| vec![GroupSpec { col, descending: false, new_page_before: false, keep_together: true }])
            .unwrap_or_default(),
        running_totals: Vec::new(),
        joins: Vec::new(),
        snap_to_grid: true,
        grid_size: 8.0,
        sort_col: None,
        sort_asc: true,
        show_group_totals: true,
        repeat_page_header: true,
        accent_color: accent,
        paper: PaperSize::Letter,
        orientation: orient,
        parameters: vec![ReportParameter {
            name: "FilterText".into(),
            label: param_label,
            col: None,
            value: String::new(),
        }],
        bands: vec![
            ReportBand::simple(1, BandKind::ReportHeader, true, None, rh_controls),
            ReportBand::simple(2, BandKind::PageHeader, true, Some(accent), ph_controls),
            ReportBand::simple(3, BandKind::GroupHeader, group_by.is_some(), Some(0xEDF4EE), Vec::new()),
            ReportBand::simple(4, BandKind::Detail, true, None, detail_controls),
            ReportBand::simple(5, BandKind::GroupFooter, group_by.is_some(), Some(0xF5F6F4), gf_controls),
            ReportBand::simple(6, BandKind::ReportFooter, true, None, rf_controls),
            ReportBand::simple(7, BandKind::PageFooter, true, None, pf_controls),
        ],
        imported_from: None,
    }
}

pub fn eval_report_agg(sheet: &Sheet, col: usize, rows: &[usize], agg: ReportAgg) -> Option<f64> {
    if rows.is_empty() {
        return None;
    }
    if agg == ReportAgg::Count {
        let cnt = rows
            .iter()
            .filter(|&&r| !sheet.display_text(CellPos::new(col, r)).trim().is_empty())
            .count();
        return Some(cnt as f64);
    }
    let vals: Vec<f64> = rows
        .iter()
        .filter_map(|&r| {
            sheet
                .get_value(CellPos::new(col, r))
                .to_number()
                .ok()
                .filter(|v| v.is_finite())
        })
        .collect();
    if vals.is_empty() {
        return None;
    }
    match agg {
        ReportAgg::Sum => Some(vals.iter().sum()),
        ReportAgg::Avg => Some(vals.iter().sum::<f64>() / vals.len() as f64),
        ReportAgg::Min => vals.iter().copied().reduce(f64::min),
        ReportAgg::Max => vals.iter().copied().reduce(f64::max),
        ReportAgg::Count => Some(vals.len() as f64),
    }
}

pub fn format_report_num(sheet: &Sheet, col: usize, val: f64, agg: ReportAgg) -> String {
    if agg == ReportAgg::Count {
        return format!("{val:.0}");
    }
    let fmt = sheet.get_style(CellPos::new(col, 1)).format;
    match fmt {
        NumberFormat::Currency | NumberFormat::Accounting => format!("${val:.2}"),
        NumberFormat::Percent => format!("{:.1}%", val * 100.0),
        NumberFormat::Integer => format!("{val:.0}"),
        _ => format_plain_number(val),
    }
}

pub fn build_report_pages(
    report: &ReportDef,
    sheet: &Sheet,
    search_query: &str,
    rows_per_page: usize,
) -> RenderedReport {
    let last = sheet.last_data_row();
    let vis_cols = sheet.visible_cols();
    let q = search_query.trim().to_ascii_lowercase();
    let mut rows: Vec<usize> = (1..=last)
        .filter(|&r| {
            let has_any = vis_cols
                .iter()
                .any(|&c| !sheet.display_text(CellPos::new(c, r)).trim().is_empty());
            if !has_any {
                return false;
            }
            // Skip explicit summary/total rows so report KPIs and grand totals don't double-count
            if let Some(&first_c) = vis_cols.first() {
                let first_lbl = sheet.display_text(CellPos::new(first_c, r)).trim().to_ascii_lowercase();
                if matches!(first_lbl.as_str(), "total" | "grand total" | "subtotal") {
                    return false;
                }
            }
            for param in &report.parameters {
                let pv = param.value.trim().to_ascii_lowercase();
                if pv.is_empty() {
                    continue;
                }
                let matched = match param.col {
                    Some(c) => sheet.display_text(CellPos::new(c, r)).to_ascii_lowercase().contains(&pv),
                    None => vis_cols
                        .iter()
                        .any(|&c| sheet.display_text(CellPos::new(c, r)).to_ascii_lowercase().contains(&pv)),
                };
                if !matched {
                    return false;
                }
            }
            if !q.is_empty() {
                let hit = vis_cols
                    .iter()
                    .any(|&c| sheet.display_text(CellPos::new(c, r)).to_ascii_lowercase().contains(&q));
                if !hit {
                    return false;
                }
            }
            true
        })
        .collect();

    // Sort by explicit sort_col or group_by_col
    if let Some(sc) = report.sort_col.or(report.group_by_col) {
        let asc = report.sort_asc;
        rows.sort_by(|&a, &b| {
            let va = sheet.get_value(CellPos::new(sc, a)).to_number().ok();
            let vb = sheet.get_value(CellPos::new(sc, b)).to_number().ok();
            let ord = match (va, vb) {
                (Some(na), Some(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                _ => sheet
                    .display_text(CellPos::new(sc, a))
                    .to_ascii_lowercase()
                    .cmp(&sheet.display_text(CellPos::new(sc, b)).to_ascii_lowercase()),
            };
            if asc { ord } else { ord.reverse() }
        });
    }

    let (_, num_cols) = pick_label_and_value_cols(sheet);
    let primary_num_col = num_cols.first().copied();

    // Build flat rendered lines (with Group Headers & Footers when grouped)
    let mut lines: Vec<RenderedLine> = Vec::new();
    let mut group_meta: Vec<(String, usize, usize, Option<f64>)> = Vec::new(); // (lbl, count, line_idx, subtotal)

    if let Some(gcol) = report.group_by_col {
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        let mut idx_map: HashMap<String, usize> = HashMap::new();
        for &r in &rows {
            let raw = sheet.display_text(CellPos::new(gcol, r)).trim().to_string();
            let key = if raw.is_empty() { "(Blank)".into() } else { raw };
            if let Some(&gi) = idx_map.get(&key) {
                groups[gi].1.push(r);
            } else {
                idx_map.insert(key.clone(), groups.len());
                groups.push((key, vec![r]));
            }
        }
        let mut rec_num = 1usize;
        for (glbl, g_rows) in groups {
            let line_idx = lines.len();
            lines.push(RenderedLine::GroupHeader {
                label: glbl.clone(),
                count: g_rows.len(),
            });
            let mut running = 0.0_f64;
            for &r in &g_rows {
                let rv = primary_num_col.and_then(|c| {
                    sheet.get_value(CellPos::new(c, r)).to_number().ok().map(|n| {
                        running += n;
                        running
                    })
                });
                lines.push(RenderedLine::Detail {
                    row_idx: r,
                    record_num: rec_num,
                    running_val: rv,
                });
                rec_num += 1;
            }
            let subtotal = primary_num_col.and_then(|c| eval_report_agg(sheet, c, &g_rows, ReportAgg::Sum));
            if report.show_group_totals {
                let aggs: Vec<(usize, String)> = num_cols
                    .iter()
                    .take(4)
                    .filter_map(|&c| {
                        eval_report_agg(sheet, c, &g_rows, ReportAgg::Sum)
                            .map(|v| (c, format_report_num(sheet, c, v, ReportAgg::Sum)))
                    })
                    .collect();
                lines.push(RenderedLine::GroupFooter {
                    label: glbl.clone(),
                    count: g_rows.len(),
                    agg_values: aggs,
                });
            }
            group_meta.push((glbl, g_rows.len(), line_idx, subtotal));
        }
    } else {
        let mut running = 0.0_f64;
        for (i, &r) in rows.iter().enumerate() {
            let rv = primary_num_col.and_then(|c| {
                sheet.get_value(CellPos::new(c, r)).to_number().ok().map(|n| {
                    running += n;
                    running
                })
            });
            lines.push(RenderedLine::Detail {
                row_idx: r,
                record_num: i + 1,
                running_val: rv,
            });
        }
    }

    // Paginate lines (page 1 reserves room for Report Header charts/KPIs)
    let rpp = rows_per_page.max(4);
    let has_charts = report
        .bands
        .iter()
        .any(|b| b.kind == BandKind::ReportHeader && b.visible && b.controls.iter().any(|c| matches!(c.kind, ReportControlKind::Chart { .. })));
    let p1_cap = if has_charts { (rpp / 2).max(4) } else { rpp };

    let mut pages: Vec<RenderedPage> = Vec::new();
    let mut line_to_page: Vec<usize> = vec![0; lines.len()];
    let mut cursor = 0usize;
    let mut p_num = 1usize;

    if lines.is_empty() {
        pages.push(RenderedPage {
            page_num: 1,
            show_report_header: true,
            show_report_footer: true,
            lines: Vec::new(),
        });
    } else {
        while cursor < lines.len() {
            let cap = if p_num == 1 { p1_cap } else { rpp };
            let end = (cursor + cap).min(lines.len());
            for i in cursor..end {
                line_to_page[i] = p_num - 1;
            }
            pages.push(RenderedPage {
                page_num: p_num,
                show_report_header: p_num == 1,
                show_report_footer: end >= lines.len(),
                lines: lines[cursor..end].to_vec(),
            });
            cursor = end;
            p_num += 1;
        }
    }

    let group_bookmarks = group_meta
        .into_iter()
        .map(|(label, row_count, lidx, subtotal)| ReportGroupBookmark {
            label,
            row_count,
            page_idx: line_to_page.get(lidx).copied().unwrap_or(0),
            subtotal,
        })
        .collect();

    let mut col_grand_totals = HashMap::new();
    for &c in &num_cols {
        if let Some(v) = eval_report_agg(sheet, c, &rows, ReportAgg::Sum) {
            col_grand_totals.insert(c, format_report_num(sheet, c, v, ReportAgg::Sum));
        }
    }

    let serial = crate::formula::now_serial();
    let print_date = crate::formula::format_date_pattern(serial, "mmm d, yyyy")
        .unwrap_or_else(|| "Today".into());

    RenderedReport {
        pages,
        group_bookmarks,
        filtered_rows: rows,
        col_grand_totals,
        print_date,
    }
}

#[allow(dead_code)]
/// Evaluates lightweight report formulas like `=SUM(B2:B8)` or `{Budget} - {Actual}` on a row.
pub fn eval_report_formula_label(expr: &str, sheet: &Sheet, row: Option<usize>) -> String {
    let translated = translate_crystal_formula(expr);
    if let Some(r) = row {
        let mut out = translated.clone();
        for c in 0..sheet.col_count {
            let hdr = sheet.display_text(CellPos::new(c, 0)).trim().to_string();
            let val = sheet.display_text(CellPos::new(c, r));
            if !hdr.is_empty() {
                out = out.replace(&format!("{{{hdr}}}"), &val);
            }
            out = out.replace(&format!("{{{}}}", col_to_letters(c)), &val);
        }
        out
    } else {
        translated
    }
}

/// Translates common SAP Crystal Reports formula idioms into Omabinder syntax.
pub fn translate_crystal_formula(crystal: &str) -> String {
    let mut s = crystal.trim().to_string();
    if s.is_empty() {
        return s;
    }
    // Strip leading // comment lines
    s = s
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join(" ");
    let lower = s.to_ascii_lowercase();
    // Convert `if <cond> then <a> else <b>` -> `=IF(<cond>, <a>, <b>)`
    if let Some(if_pos) = lower.find("if ") {
        if let Some(then_rel) = lower[if_pos + 3..].find(" then ") {
            let then_pos = if_pos + 3 + then_rel;
            if let Some(else_rel) = lower[then_pos + 6..].find(" else ") {
                let else_pos = then_pos + 6 + else_rel;
                let cond = s[if_pos + 3..then_pos].trim();
                let a = s[then_pos + 6..else_pos].trim();
                let b = s[else_pos + 6..].trim().trim_end_matches(';');
                return format!("=IF({cond}, {a}, {b})");
            }
        }
    }
    // Common Crystal function renames
    for (from, to) in [
        ("ToText(", "TEXT("),
        ("IsNull(", "ISBLANK("),
        ("UpperCase(", "UPPER("),
        ("LowerCase(", "LOWER("),
        ("Length(", "LEN("),
        ("CurrentDate", "TODAY()"),
        ("Sum (", "SUM("),
        ("Average (", "AVERAGE("),
    ] {
        s = s.replace(from, to);
    }
    s.trim_end_matches(';').trim().to_string()
}

/// Pure-Rust best-effort inspector for proprietary SAP Crystal Reports `.rpt` files (OLE2/CFB).
/// Note: `.rpt` internal streams are closed/undocumented by SAP; this recovers signature status,
/// printable ASCII/UTF-16 label & formula hints, and generates a starter `ReportDef`.
pub fn import_crystal_rpt_best_effort(bytes: &[u8], filename: &str, sheet: &Sheet, id: u64) -> (ReportDef, String) {
    const OLE2_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    let is_ole2 = bytes.len() >= 8 && bytes[..8] == OLE2_MAGIC;

    // Extract readable candidate strings (UTF-16LE and ASCII runs)
    let mut snippets: Vec<String> = Vec::new();
    let mut cur = String::new();
    for &b in bytes.iter().take(256 * 1024) {
        if (0x20..=0x7E).contains(&b) {
            cur.push(b as char);
        } else {
            if cur.len() >= 6 && cur.len() <= 80 && is_interesting_snippet(&cur) {
                if !snippets.contains(&cur) {
                    snippets.push(cur.clone());
                }
            }
            cur.clear();
        }
        if snippets.len() >= 24 {
            break;
        }
    }

    let mut report = create_report_from_template(id, ReportTemplateKind::IncomeStatement, sheet);
    let clean_name = filename
        .trim_end_matches(".rpt")
        .trim_end_matches(".RPT")
        .to_string();
    report.title = if clean_name.is_empty() {
        "Imported Crystal Report".into()
    } else {
        clean_name
    };
    report.imported_from = Some(filename.to_string());
    report.subtitle = if is_ole2 {
        format!("Best-effort import from OLE2 .rpt ({} KB, {} hints found)", bytes.len() / 1024, snippets.len())
    } else {
        format!("Non-OLE2 file ({} bytes) — created starter layout", bytes.len())
    };

    if !snippets.is_empty() {
        if let Some(rh) = report.bands.iter_mut().find(|b| b.kind == BandKind::ReportHeader) {
            let preview = snippets.iter().take(8).cloned().collect::<Vec<_>>().join(" · ");
            rh.controls.push(ReportControl {
                id: 900,
                kind: ReportControlKind::NoteBox {
                    title: "IMPORTED .RPT HINTS (BEST-EFFORT)".into(),
                    body: preview,
                },
                w_pct: 100.0,
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 36.0,
                bold: false,
                italic: false,
                font_size: 8.8,
                align: HAlign::Left,
                color: Some(0x4E5550),
                bg: Some(0xF5F6F4),
                suppress_if: String::new(),
                color_if_positive: None,
                color_if_negative: None,
            });
        }
    }

    let msg = if is_ole2 {
        format!("Imported OLE2 .rpt starter layout ({} readable hints recovered; SAP binary streams are proprietary)", snippets.len())
    } else {
        "File is not a standard OLE2 Crystal .rpt container; created starter banded layout".into()
    };
    (report, msg)
}

fn is_interesting_snippet(s: &str) -> bool {
    let t = s.trim();
    if t.len() < 6 {
        return false;
    }
    let alpha = t.chars().filter(|c| c.is_ascii_alphabetic()).count();
    alpha * 2 >= t.len() && !t.contains("Root Entry") && !t.contains("SummaryInformation")
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn export_report_html(report: &ReportDef, sheet: &Sheet, rendered: &RenderedReport) -> String {
    let orient = match report.orientation {
        PageOrientation::Portrait => "portrait",
        PageOrientation::Landscape => "landscape",
    };
    let accent = format!("#{:06x}", report.accent_color);
    let total_pages = rendered.pages.len().max(1);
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

    let mut html = format!(
        r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>{title}</title>
<style>
@page {{ size: {paper} {orient}; margin: 0.55in; }}
* {{ box-sizing: border-box; }}
body {{ margin: 0; font-family: system-ui, sans-serif; color: #1f2320; background: #eef1ef; }}
.bar {{ padding: 10px 16px; background: {accent}; color: #fff; display: flex; justify-content: space-between; align-items: center; }}
.bar button {{ background: #fff; color: {accent}; border: none; border-radius: 5px; padding: 6px 12px; font-weight: 600; cursor: pointer; }}
.page {{ width: 8.5in; min-height: 10in; margin: 18px auto; padding: 0.5in; background: #fff; box-shadow: 0 3px 14px rgba(0,0,0,0.12); display: flex; flex-direction: column; gap: 10px; page-break-after: always; break-after: page; }}
.page.land {{ width: 11in; min-height: 7.5in; }}
.page:last-child {{ page-break-after: auto; break-after: auto; }}
.hdr {{ border-bottom: 2.5px solid {accent}; padding-bottom: 8px; display: flex; justify-content: space-between; align-items: flex-end; }}
.hdr h1 {{ margin: 0; font-size: 20px; color: {accent}; }}
.hdr .sub {{ margin: 2px 0 0; font-size: 11px; color: #6b726d; }}
.grid-row {{ display: flex; gap: 10px; flex-wrap: wrap; }}
.kpi {{ flex: 1; min-width: 140px; padding: 10px 12px; border-radius: 6px; border-left: 3px solid {accent}; background: #f4f7f5; }}
.kpi .lbl {{ font-size: 10px; color: #6b726d; text-transform: uppercase; letter-spacing: 0.04em; }}
.kpi .val {{ font-size: 18px; font-weight: 700; color: {accent}; margin-top: 2px; }}
.note {{ flex: 1; min-width: 180px; padding: 8px 10px; border: 1px solid #dfe4e0; border-radius: 6px; font-size: 10.5px; color: #4e5550; background: #f9faf9; }}
.note strong {{ display: block; font-size: 9.5px; color: #1f2320; margin-bottom: 3px; }}
table {{ width: 100%; border-collapse: collapse; font-size: 11px; }}
th {{ background: {accent}; color: #fff; text-align: left; padding: 6px 8px; font-weight: 600; }}
td {{ padding: 5px 8px; border-bottom: 1px solid #e7ebe8; }}
tr.zebra td {{ background: #f8faf8; }}
tr.gh td {{ background: #edf4ee; color: {accent}; font-weight: 700; padding: 6px 8px; border-top: 1.5px solid {accent}; }}
tr.gf td {{ background: #f5f6f4; font-weight: 700; border-top: 1px solid #cfd6d1; }}
.num {{ text-align: right; font-variant-numeric: tabular-nums; }}
.chart-box {{ flex: 1; min-width: 240px; border: 1px solid #dfe4e0; border-radius: 6px; padding: 8px 10px; }}
.chart-box h4 {{ margin: 0 0 6px; font-size: 11px; color: {accent}; }}
.ftr {{ margin-top: auto; border-top: 1px solid #dfe4e0; padding-top: 6px; font-size: 9.5px; color: #6b726d; display: flex; justify-content: space-between; }}
@media print {{ body {{ background: #fff; }} .bar {{ display: none; }} .page {{ margin: 0; box-shadow: none; width: auto; min-height: auto; padding: 0; }} }}
</style></head><body>
<div class="bar"><span><strong>{title}</strong> &middot; {total_pages} page(s)</span><button onclick="window.print()">Print / Save PDF</button></div>
"#,
        title = html_esc(&report.title),
        paper = report.paper.css_size(),
        orient = orient,
        accent = accent,
    );

    let land_cls = if report.orientation == PageOrientation::Landscape { " land" } else { "" };
    for page in &rendered.pages {
        html.push_str(&format!(r#"<section class="page{land_cls}">"#));
        if page.show_report_header {
            html.push_str(&format!(
                r#"<div class="hdr"><div><h1>{}</h1><div class="sub">{}</div></div><div class="sub">{}</div></div>"#,
                html_esc(&report.title),
                html_esc(&report.subtitle),
                html_esc(&rendered.print_date),
            ));
            if let Some(rh) = report.bands.iter().find(|b| b.kind == BandKind::ReportHeader && b.visible) {
                html.push_str(r#"<div class="grid-row">"#);
                for ctrl in &rh.controls {
                    match &ctrl.kind {
                        ReportControlKind::SummaryBox { title, col, agg } => {
                            let val = eval_report_agg(sheet, *col, &rendered.filtered_rows, *agg)
                                .map(|v| format_report_num(sheet, *col, v, *agg))
                                .unwrap_or_else(|| "—".into());
                            html.push_str(&format!(
                                r#"<div class="kpi"><div class="lbl">{}</div><div class="val">{}</div></div>"#,
                                html_esc(title),
                                html_esc(&val)
                            ));
                        }
                        ReportControlKind::NoteBox { title, body } => {
                            html.push_str(&format!(
                                r#"<div class="note"><strong>{}</strong>{}</div>"#,
                                html_esc(title),
                                html_esc(body)
                            ));
                        }
                        ReportControlKind::AddressBlock { title, lines } => {
                            html.push_str(&format!(
                                r#"<div class="note"><strong>{}</strong>{}</div>"#,
                                html_esc(title),
                                lines.iter().map(|l| html_esc(l)).collect::<Vec<_>>().join("<br>")
                            ));
                        }
                        ReportControlKind::Chart { title, label_col, value_col, .. } => {
                            let pts: Vec<(String, f64)> = rendered
                                .filtered_rows
                                .iter()
                                .take(8)
                                .filter_map(|&r| {
                                    let v = sheet.get_value(CellPos::new(*value_col, r)).to_number().ok()?;
                                    let l = sheet.display_text(CellPos::new(*label_col, r));
                                    Some((l, v.max(0.0)))
                                })
                                .collect();
                            let max_v = pts.iter().map(|(_, v)| *v).fold(0.0_f64, f64::max).max(1.0);
                            let mut bars = String::new();
                            for (lbl, v) in pts {
                                let w = (v / max_v * 100.0).clamp(2.0, 100.0);
                                bars.push_str(&format!(
                                    r#"<div style="display:flex;align-items:center;gap:6px;margin:3px 0;font-size:10px"><span style="width:76px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">{}</span><div style="flex:1;background:#edf1ee;height:10px;border-radius:3px"><div style="width:{w:.1}%;height:100%;background:{accent};border-radius:3px"></div></div><span class="num" style="width:52px">{:.0}</span></div>"#,
                                    html_esc(&lbl),
                                    v
                                ));
                            }
                            html.push_str(&format!(r#"<div class="chart-box"><h4>{}</h4>{bars}</div>"#, html_esc(title)));
                        }
                        ReportControlKind::Barcode { label, kind, value } => {
                            let size = if *kind == crate::barcode::BarcodeKind::QrCode { 112 } else { 44 };
                            let svg = crate::barcode::barcode_svg(*kind, value, size)
                                .unwrap_or_else(|e| format!(r#"<span style="color:#b00">{}</span>"#, html_esc(&e)));
                            html.push_str(&format!(
                                r#"<div class="chart-box" style="display:inline-block;text-align:center"><h4>{} ({})</h4>{svg}</div>"#,
                                html_esc(label),
                                html_esc(kind.label())
                            ));
                        }
                        ReportControlKind::CrossTab { title, row_col, col_col, value_col, agg } => {
                            let ct = crate::report_engine::compute_crosstab(sheet, &rendered.filtered_rows, *row_col, *col_col, *value_col, *agg);
                            let mut tbl = String::from("<table><thead><tr><th></th>");
                            for cl in &ct.col_labels {
                                tbl.push_str(&format!("<th>{}</th>", html_esc(cl)));
                            }
                            tbl.push_str("<th>Total</th></tr></thead><tbody>");
                            for (ri, rl) in ct.row_labels.iter().enumerate() {
                                tbl.push_str(&format!("<tr><td><strong>{}</strong></td>", html_esc(rl)));
                                for ci in 0..ct.col_labels.len() {
                                    tbl.push_str(&format!(r#"<td class="num">{:.2}</td>"#, ct.matrix[ri][ci]));
                                }
                                tbl.push_str(&format!(r#"<td class="num"><strong>{:.2}</strong></td></tr>"#, ct.row_totals[ri]));
                            }
                            tbl.push_str(r#"<tr class="gf"><td>Total</td>"#);
                            for t in &ct.col_totals {
                                tbl.push_str(&format!(r#"<td class="num">{t:.2}</td>"#));
                            }
                            tbl.push_str(&format!(r#"<td class="num">{:.2}</td></tr></tbody></table>"#, ct.grand_total));
                            html.push_str(&format!(r#"<div class="chart-box" style="flex-basis:100%"><h4>{}</h4>{tbl}</div>"#, html_esc(title)));
                        }
                        ReportControlKind::Subreport { title, link_child_col, .. } => {
                            let key = rendered
                                .filtered_rows
                                .first()
                                .map(|&r| sheet.display_text(CellPos::new(*link_child_col, r)))
                                .unwrap_or_default();
                            let matched = crate::report_engine::filter_subreport_rows(sheet, *link_child_col, &key);
                            html.push_str(&format!(
                                r#"<div class="note"><strong>Subreport: {}</strong>Key: <code>{}</code> &middot; {} matching row(s)</div>"#,
                                html_esc(title),
                                html_esc(&key),
                                matched.len()
                            ));
                        }
                        _ => {}
                    }
                }
                html.push_str("</div>");
            }
            if !report.running_totals.is_empty() {
                html.push_str(r#"<div class="grid-row">"#);
                for rt in &report.running_totals {
                    let vals = crate::report_engine::eval_running_totals(sheet, &rendered.filtered_rows, rt);
                    let last = vals.last().copied().unwrap_or(0.0);
                    html.push_str(&format!(
                        r#"<div class="kpi"><div class="lbl">RT {} ({})</div><div class="val">{last:.2}</div></div>"#,
                        html_esc(&rt.name),
                        html_esc(rt.agg.label())
                    ));
                }
                html.push_str("</div>");
            }
            if report.groups.len() > 1 {
                let tree = crate::report_engine::build_nested_groups(sheet, &rendered.filtered_rows, &report.groups);
                html.push_str(&format!(
                    r#"<div class="note"><strong>Nested Groups ({} levels)</strong>{} top-level group(s)</div>"#,
                    report.groups.len(),
                    tree.len()
                ));
            }
            if !report.joins.is_empty() {
                let sql = crate::report_engine::build_joined_sql(&report.joins[0].left_table, &report.joins);
                html.push_str(&format!(
                    r#"<div class="note"><strong>SQL Joins</strong><code>{}</code></div>"#,
                    html_esc(&sql)
                ));
            }
        }

        html.push_str("<table><thead><tr>");
        for &c in &detail_cols {
            let h = sheet.display_text(CellPos::new(c, 0));
            let lbl = if h.trim().is_empty() { col_to_letters(c) } else { h };
            html.push_str(&format!("<th>{}</th>", html_esc(&lbl)));
        }
        html.push_str("</tr></thead><tbody>");

        let mut zidx = 0usize;
        for line in &page.lines {
            match line {
                RenderedLine::GroupHeader { label, count } => {
                    html.push_str(&format!(
                        r#"<tr class="gh"><td colspan="{}">{} ({count} rows)</td></tr>"#,
                        detail_cols.len().max(1),
                        html_esc(label)
                    ));
                    zidx = 0;
                }
                RenderedLine::Detail { row_idx, .. } => {
                    let cls = if zidx % 2 == 1 { r#" class="zebra""# } else { "" };
                    html.push_str(&format!("<tr{cls}>"));
                    for &c in &detail_cols {
                        let pos = CellPos::new(c, *row_idx);
                        let txt = html_esc(&sheet.display_text(pos));
                        let ncls = if sheet.get_value(pos).to_number().is_ok() { r#" class="num""# } else { "" };
                        html.push_str(&format!("<td{ncls}>{txt}</td>"));
                    }
                    html.push_str("</tr>");
                    zidx += 1;
                }
                RenderedLine::GroupFooter { label, count, agg_values } => {
                    let first = agg_values
                        .first()
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    html.push_str(&format!(
                        r#"<tr class="gf"><td colspan="{}">Subtotal: {} ({count}) — {}</td></tr>"#,
                        detail_cols.len().max(1),
                        html_esc(label),
                        html_esc(&first)
                    ));
                }
            }
        }
        html.push_str("</tbody></table>");

        if page.show_report_footer && !rendered.col_grand_totals.is_empty() {
            let summary = rendered
                .col_grand_totals
                .iter()
                .map(|(c, v)| {
                    let h = sheet.display_text(CellPos::new(*c, 0));
                    let lbl = if h.trim().is_empty() { col_to_letters(*c) } else { h };
                    format!("{lbl}: <strong>{}</strong>", html_esc(v))
                })
                .collect::<Vec<_>>()
                .join(" &middot; ");
            html.push_str(&format!(r#"<div class="note"><strong>Grand Totals</strong>{summary}</div>"#));
        }

        html.push_str(&format!(
            r#"<div class="ftr"><span>{}</span><span>Records: {}</span><span>Page {} of {total_pages}</span></div></section>"#,
            html_esc(&rendered.print_date),
            rendered.filtered_rows.len(),
            page.page_num
        ));
    }

    html.push_str("</body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CellStyle;

    #[test]
    fn report_templates_group_paginate_and_export_html() {
        let mut s = Sheet::new(1, "Q4 Sales", "Now");
        s.set_cell(0, 0, "Region", CellStyle::default());
        s.set_cell(1, 0, "Rep", CellStyle::default());
        s.set_cell(2, 0, "Revenue", CellStyle::default());
        for i in 1..=10 {
            let region = if i <= 5 { "North" } else { "South" };
            s.set_cell(0, i, region, CellStyle::default());
            s.set_cell(1, i, format!("Rep {i}"), CellStyle::default());
            s.set_cell(2, i, format!("{}", i * 100), CellStyle::default());
        }
        s.recalc();

        let mut rep = create_report_from_template(1, ReportTemplateKind::IncomeStatement, &s);
        rep.group_by_col = Some(0);
        let rendered = build_report_pages(&rep, &s, "", 6);
        assert_eq!(rendered.filtered_rows.len(), 10);
        assert_eq!(rendered.group_bookmarks.len(), 2);
        assert!(rendered.pages.len() >= 2);
        assert_eq!(rendered.col_grand_totals.get(&2).map(String::as_str), Some("5500"));

        let html = export_report_html(&rep, &s, &rendered);
        assert!(html.contains("Q4 Sales"));
        assert!(html.contains("Page 1 of"));
        assert!(html.contains("North"));

        // JSON round-trip (.nsreport.json)
        let json = serde_json::to_string(&rep).unwrap();
        let back: ReportDef = serde_json::from_str(&json).unwrap();
        assert_eq!(back.title, rep.title);
    }

    #[test]
    fn crystal_formula_translator_and_rpt_inspector() {
        let tr = translate_crystal_formula(r#"// demo
if {Revenue} > 500 then "High" else "Low";"#);
        assert_eq!(tr, r#"=IF({Revenue} > 500, "High", "Low")"#);
        assert_eq!(translate_crystal_formula("ToText({Amount})"), "TEXT({Amount})");

        let s = Sheet::new(1, "Demo", "Now");
        let mut fake_rpt = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        fake_rpt.extend_from_slice(b"\0\0Quarterly Revenue Report\0\0");
        let (rep, msg) = import_crystal_rpt_best_effort(&fake_rpt, "Q4.rpt", &s, 9);
        assert_eq!(rep.imported_from.as_deref(), Some("Q4.rpt"));
        assert!(msg.contains("OLE2"));
    }
}
