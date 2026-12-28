use crate::formula::{
    CalcError, CellPos, CellResolver, Value, col_to_letters, eval_formula, format_plain_number,
    parse_numeric_text, remap_formula_columns, shift_formula_refs,
};
use crate::page_setup::{PageLayoutResult, PageSetup, compute_page_layout};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NumberFormat {
    #[default]
    Automatic,
    Number,
    Currency,
    Accounting,
    Percent,
    Integer,
    Date,
    Time,
    Scientific,
    Checkbox,
    PlainText,
}

impl NumberFormat {
    pub fn label(&self) -> &'static str {
        match self {
            NumberFormat::Automatic => "Automatic",
            NumberFormat::Number => "Number",
            NumberFormat::Currency => "Currency",
            NumberFormat::Accounting => "Accounting",
            NumberFormat::Percent => "Percent",
            NumberFormat::Integer => "Integer",
            NumberFormat::Date => "Date",
            NumberFormat::Time => "Time",
            NumberFormat::Scientific => "Scientific",
            NumberFormat::Checkbox => "Checkbox",
            NumberFormat::PlainText => "Plain text",
        }
    }

    pub fn sample(&self) -> &'static str {
        match self {
            NumberFormat::Automatic => "Auto",
            NumberFormat::Number => "1,234.56",
            NumberFormat::Currency => "$1,234.56",
            NumberFormat::Accounting => "$ 1,234.56",
            NumberFormat::Percent => "12.3%",
            NumberFormat::Integer => "1,235",
            NumberFormat::Date => "Dec 24, 2026",
            NumberFormat::Time => "2:30 PM",
            NumberFormat::Scientific => "1.23E+03",
            NumberFormat::Checkbox => "☑",
            NumberFormat::PlainText => "abc",
        }
    }

    pub const ALL: &'static [NumberFormat] = &[
        NumberFormat::Automatic,
        NumberFormat::Number,
        NumberFormat::Currency,
        NumberFormat::Accounting,
        NumberFormat::Percent,
        NumberFormat::Integer,
        NumberFormat::Date,
        NumberFormat::Time,
        NumberFormat::Scientific,
        NumberFormat::Checkbox,
        NumberFormat::PlainText,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HAlign {
    #[default]
    Auto,
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CellStyle {
    pub bold: bool,
    pub italic: bool,
    pub align: HAlign,
    #[serde(default)]
    pub valign: VAlign,
    pub format: NumberFormat,
    /// sRGB hex 0xRRGGBB
    pub text_color: Option<u32>,
    /// sRGB hex 0xRRGGBB
    pub fill_color: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cell {
    pub raw: String,
    pub style: CellStyle,
}

#[allow(dead_code)]
impl Cell {
    pub fn with_raw(raw: impl Into<String>) -> Self {
        Self { raw: raw.into(), style: CellStyle::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}

/// Curated palette matching the sage-green notes aesthetic.
pub const TEXT_COLORS: &[(&str, Option<u32>)] = &[
    ("Default", None),
    ("Charcoal", Some(0x1F2320)),
    ("Muted", Some(0x6B726D)),
    ("Green", Some(0x236B42)),
    ("Blue", Some(0x2557A7)),
    ("Amber", Some(0x9A6700)),
    ("Red", Some(0xB42318)),
    ("Purple", Some(0x6941C6)),
];

pub const FILL_COLORS: &[(&str, Option<u32>)] = &[
    ("None", None),
    ("Header Gray", Some(0xF1F3F1)),
    ("Sage Green", Some(0xD9F0DC)),
    ("Soft Yellow", Some(0xFDF1C2)),
    ("Sky Blue", Some(0xDCE7FA)),
    ("Blush Red", Some(0xFBE4E4)),
    ("Lavender", Some(0xECE7FB)),
    ("Sand", Some(0xF4EEE1)),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChartKind {
    #[default]
    Bar,
    HorizontalBar,
    Line,
    Breakdown,
    Donut,
    GroupedBar,
}

impl ChartKind {
    pub fn label(&self) -> &'static str {
        match self {
            ChartKind::Bar => "Bar",
            ChartKind::HorizontalBar => "H-Bar",
            ChartKind::Line => "Line",
            ChartKind::Breakdown => "Share",
            ChartKind::Donut => "Donut",
            ChartKind::GroupedBar => "Grouped",
        }
    }

    pub fn next(&self) -> ChartKind {
        match self {
            ChartKind::Bar => ChartKind::HorizontalBar,
            ChartKind::HorizontalBar => ChartKind::Line,
            ChartKind::Line => ChartKind::Breakdown,
            ChartKind::Breakdown => ChartKind::Donut,
            ChartKind::Donut => ChartKind::GroupedBar,
            ChartKind::GroupedBar => ChartKind::Bar,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChartSpec {
    pub title: String,
    #[serde(default)]
    pub kind: ChartKind,
    pub label_col: usize,
    pub value_col: usize,
    #[serde(default)]
    pub value_col_2: Option<usize>,
    #[serde(default)]
    pub series_names: Option<(String, String)>,
    pub start_row: usize,
    pub end_row: usize,
    #[serde(default = "default_chart_color")]
    pub color: u32,
}

fn default_chart_color() -> u32 { 0x2E7D4F }
fn default_tpl_badge() -> u32 { 0xDCECE0 }
fn default_next_template_id() -> u64 { 1 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomTemplate {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub description: String,
    #[serde(default = "default_tpl_badge")]
    pub badge_color: u32,
    pub sheet: Sheet,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Folder {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub is_smart: bool,
    #[serde(default)]
    pub filter_query: String,
}

mod cells_serde {
    use super::Cell;
    use crate::formula::CellPos;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S>(map: &BTreeMap<CellPos, Cell>, ser: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let out: BTreeMap<String, &Cell> = map.iter().map(|(p, c)| (p.a1(), c)).collect();
        out.serialize(ser)
    }

    pub fn deserialize<'de, D>(de: D) -> Result<BTreeMap<CellPos, Cell>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw: BTreeMap<String, Cell> = BTreeMap::deserialize(de)?;
        let mut out = BTreeMap::new();
        for (k, v) in raw {
            let pos = CellPos::parse_a1(&k)
                .ok_or_else(|| serde::de::Error::custom(format!("invalid cell key: {k}")))?;
            out.insert(pos, v);
        }
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CondFormatKind {
    GreaterThan(f64),
    LessThan(f64),
    Between(f64, f64),
    Contains(String),
    Duplicates,
    TopN(usize),
    DataBar { color: u32 },
    ColorScale { min_color: u32, mid_color: u32, max_color: u32 },
    IconSet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CondFormatRule {
    pub id: u64,
    pub col: usize,
    pub kind: CondFormatKind,
    #[serde(default)]
    pub bg_color: Option<u32>,
    #[serde(default)]
    pub text_color: Option<u32>,
}

/// Computed per-cell conditional formatting visual overrides.
#[derive(Clone, Copy, Debug, Default)]
pub struct CondStyle {
    pub bg_color: Option<u32>,
    pub text_color: Option<u32>,
    /// (fraction 0..=1, sRGB hex)
    pub data_bar: Option<(f32, u32)>,
    /// sRGB hex dot for icon sets
    pub icon_color: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SummaryKind {
    #[default]
    None,
    Sum,
    Avg,
    Count,
    Min,
    Max,
    Distinct,
}

impl SummaryKind {
    pub const ALL: &'static [SummaryKind] = &[
        SummaryKind::None,
        SummaryKind::Sum,
        SummaryKind::Avg,
        SummaryKind::Count,
        SummaryKind::Min,
        SummaryKind::Max,
        SummaryKind::Distinct,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SummaryKind::None => "None",
            SummaryKind::Sum => "Sum",
            SummaryKind::Avg => "Average",
            SummaryKind::Count => "Count",
            SummaryKind::Min => "Min",
            SummaryKind::Max => "Max",
            SummaryKind::Distinct => "Distinct",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sheet {
    pub id: u64,
    pub title: String,
    pub time_label: String,
    pub pinned: bool,
    #[serde(default)]
    pub folder_id: Option<u64>,
    pub col_count: usize,
    pub row_count: usize,
    pub col_widths: Vec<f32>,
    #[serde(with = "cells_serde")]
    pub cells: BTreeMap<CellPos, Cell>,
    #[serde(default)]
    pub charts: Vec<ChartSpec>,
    #[serde(default)]
    pub cond_formats: Vec<CondFormatRule>,
    #[serde(default)]
    pub col_summaries: BTreeMap<usize, SummaryKind>,
    #[serde(default)]
    pub hidden_cols: BTreeSet<usize>,
    #[serde(default)]
    pub page_setup: PageSetup,
    #[serde(default)]
    pub reports: Vec<crate::report::ReportDef>,
    /// `Some` when this item is a note (a Markdown document) instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<crate::note::Note>,
    /// `Some` when this item is a slide deck presentation instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<crate::deck::SlideDeck>,
    /// `Some` when this item is a flash card deck instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cards: Option<crate::cards::FlashCardDeck>,
    /// `Some` when this item is a UDM / ER diagram instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub udm: Option<crate::udm::UdmDiagram>,
    /// `Some` when this item is a Kanban / task board instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kanban: Option<crate::kanban::KanbanBoard>,
    /// `Some` when this item is a Calendar / planner instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<crate::calendar::CalendarDoc>,
    /// `Some` when this item is a Freeform Canvas / whiteboard instead of a spreadsheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canvas: Option<crate::canvas::CanvasBoard>,
    /// Additional spreadsheet tabs stored inside the same binder item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subsheets: Vec<SubSheet>,
    /// Active sub-sheet tab index (`0` = primary sheet).
    #[serde(default)]
    pub active_subsheet: usize,
    #[serde(skip)]
    pub values: HashMap<CellPos, Value>,
}

/// An extra spreadsheet tab kept inside a single binder item.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubSheet {
    pub name: String,
    pub cells: BTreeMap<CellPos, Cell>,
    pub row_count: usize,
    pub col_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GridLinesMode {
    #[default]
    Both,
    Horizontal,
    Vertical,
    None,
}

impl GridLinesMode {
    pub fn label(&self) -> &'static str {
        match self {
            GridLinesMode::Both => "Both",
            GridLinesMode::Horizontal => "Horizontal",
            GridLinesMode::Vertical => "Vertical",
            GridLinesMode::None => "None",
        }
    }

    pub fn next(&self) -> GridLinesMode {
        match self {
            GridLinesMode::Both => GridLinesMode::Horizontal,
            GridLinesMode::Horizontal => GridLinesMode::Vertical,
            GridLinesMode::Vertical => GridLinesMode::None,
            GridLinesMode::None => GridLinesMode::Both,
        }
    }

    pub fn show_h(&self) -> bool {
        matches!(self, GridLinesMode::Both | GridLinesMode::Horizontal)
    }

    pub fn show_v(&self) -> bool {
        matches!(self, GridLinesMode::Both | GridLinesMode::Vertical)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ValidationRule {
    #[default]
    None,
    NumberOnly,
    PositiveNumber,
    Percent0to100,
    NonEmpty,
}

impl ValidationRule {
    pub const ALL: &'static [ValidationRule] = &[
        ValidationRule::None,
        ValidationRule::NumberOnly,
        ValidationRule::PositiveNumber,
        ValidationRule::Percent0to100,
        ValidationRule::NonEmpty,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ValidationRule::None => "No Validation",
            ValidationRule::NumberOnly => "Numbers Only",
            ValidationRule::PositiveNumber => "Positive (> 0)",
            ValidationRule::Percent0to100 => "Range (0 to 100)",
            ValidationRule::NonEmpty => "Required (Non-Empty)",
        }
    }
}

impl Sheet {
    pub fn new(id: u64, title: impl Into<String>, time_label: impl Into<String>) -> Self {
        let col_count = 12;
        let row_count = 35;
        let mut sheet = Self {
            id,
            title: title.into(),
            time_label: time_label.into(),
            pinned: false,
            folder_id: None,
            col_count,
            row_count,
            col_widths: vec![118.0; col_count],
            cells: BTreeMap::new(),
            charts: Vec::new(),
            cond_formats: Vec::new(),
            col_summaries: BTreeMap::new(),
            hidden_cols: BTreeSet::new(),
            page_setup: PageSetup::default(),
            reports: Vec::new(),
            note: None,
            deck: None,
            cards: None,
            udm: None,
            kanban: None,
            calendar: None,
            canvas: None,
            subsheets: Vec::new(),
            active_subsheet: 0,
            values: HashMap::new(),
        };
        sheet.recalc();
        sheet
    }

    pub fn col_width(&self, col: usize) -> f32 {
        self.col_widths.get(col).copied().unwrap_or(112.0)
    }

    pub fn get_raw(&self, pos: CellPos) -> &str {
        self.cells.get(&pos).map(|c| c.raw.as_str()).unwrap_or("")
    }

    pub fn get_style(&self, pos: CellPos) -> CellStyle {
        self.cells.get(&pos).map(|c| c.style).unwrap_or_default()
    }

    pub fn get_value(&self, pos: CellPos) -> Value {
        self.values.get(&pos).cloned().unwrap_or(Value::Empty)
    }

    pub fn set_raw(&mut self, pos: CellPos, raw: String) {
        let entry = self.cells.entry(pos).or_default();
        entry.raw = raw;
        self.recalc();
    }

    #[allow(dead_code)]
    pub fn set_style(&mut self, pos: CellPos, style: CellStyle) {
        let entry = self.cells.entry(pos).or_default();
        entry.style = style;
    }

    pub fn update_style(&mut self, pos: CellPos, f: impl FnOnce(&mut CellStyle)) {
        let entry = self.cells.entry(pos).or_default();
        f(&mut entry.style);
    }

    pub fn set_cell(&mut self, col: usize, row: usize, raw: impl Into<String>, style: CellStyle) {
        self.cells.insert(CellPos::new(col, row), Cell { raw: raw.into(), style });
    }

    pub fn recalc(&mut self) {
        let mut cache: HashMap<CellPos, Value> = HashMap::new();
        let mut visiting: HashSet<CellPos> = HashSet::new();
        let keys: Vec<CellPos> = self.cells.keys().copied().collect();
        for pos in keys {
            if !cache.contains_key(&pos) {
                let v = eval_cell_recursive(pos, &self.cells, &mut cache, &mut visiting);
                cache.insert(pos, v);
            }
        }
        self.values = cache;
    }

    pub fn display_text(&self, pos: CellPos) -> String {
        let val = self.get_value(pos);
        let style = self.get_style(pos);
        let raw = self.get_raw(pos);
        match style.format {
            NumberFormat::PlainText => return raw.to_string(),
            NumberFormat::Date => {
                if let Value::Number(n) = val {
                    if let Some(s) = crate::formula::format_date_pattern(n, "mmm d, yyyy") {
                        return s;
                    }
                }
                if let Some(serial) = crate::formula::parse_date_text(raw) {
                    if let Some(s) = crate::formula::format_date_pattern(serial, "mmm d, yyyy") {
                        return s;
                    }
                }
                return match val {
                    Value::Empty => String::new(),
                    Value::Text(s) => s,
                    Value::Error(e) => e.as_str().into(),
                    _ => raw.to_string(),
                };
            }
            NumberFormat::Time => {
                let frac = match val {
                    Value::Number(n) => Some(n.rem_euclid(1.0)),
                    _ => crate::formula::parse_time_fraction(raw),
                };
                if let Some(f) = frac {
                    let total_mins = (f * 1440.0).round() as i64 % 1440;
                    let h24 = total_mins / 60;
                    let mins = total_mins % 60;
                    let (h12, ampm) = match h24 {
                        0 => (12, "AM"),
                        1..=11 => (h24, "AM"),
                        12 => (12, "PM"),
                        _ => (h24 - 12, "PM"),
                    };
                    return format!("{h12}:{mins:02} {ampm}");
                }
                return match val {
                    Value::Empty => String::new(),
                    Value::Text(s) => s,
                    _ => raw.to_string(),
                };
            }
            NumberFormat::Checkbox => {
                return match val {
                    Value::Bool(b) => if b { "TRUE".into() } else { "FALSE".into() },
                    _ => {
                        let up = raw.trim().to_ascii_uppercase();
                        if up == "TRUE" { "TRUE".into() } else { "FALSE".into() }
                    }
                };
            }
            _ => {}
        }
        match val {
            Value::Empty => String::new(),
            Value::Error(e) => e.as_str().into(),
            Value::Bool(b) => if b { "TRUE".into() } else { "FALSE".into() },
            Value::Text(s) => s,
            Value::Number(n) => format_number_with_style(n, style.format, raw),
        }
    }

    pub fn effective_align(&self, pos: CellPos) -> HAlign {
        let style = self.get_style(pos);
        if style.align != HAlign::Auto {
            return style.align;
        }
        match self.get_value(pos) {
            Value::Number(_) => HAlign::Right,
            Value::Bool(_) | Value::Error(_) => HAlign::Center,
            _ => HAlign::Left,
        }
    }

    pub fn is_note(&self) -> bool {
        self.note.is_some()
    }

    pub fn is_deck(&self) -> bool {
        self.deck.is_some()
    }

    pub fn is_cards(&self) -> bool {
        self.cards.is_some()
    }

    pub fn is_udm(&self) -> bool {
        self.udm.is_some()
    }

    pub fn is_kanban(&self) -> bool {
        self.kanban.is_some()
    }

    pub fn is_calendar(&self) -> bool {
        self.calendar.is_some()
    }

    pub fn is_canvas(&self) -> bool {
        self.canvas.is_some()
    }

    /// Returns the display names of all spreadsheet tabs inside this item (including the primary tab).
    pub fn subsheet_names(&self) -> Vec<String> {
        let mut names = vec!["Sheet 1".to_string()];
        for s in &self.subsheets {
            names.push(s.name.clone());
        }
        names
    }

    /// Adds a new empty spreadsheet tab inside this item and switches to it.
    pub fn add_subsheet(&mut self, name: impl Into<String>) -> usize {
        self.subsheets.push(SubSheet {
            name: name.into(),
            cells: BTreeMap::new(),
            row_count: self.row_count.max(40),
            col_count: self.col_count.max(12),
        });
        let target = self.subsheets.len();
        self.switch_subsheet(target);
        target
    }

    /// Swaps the active cell grid with the requested sub-sheet tab index (`0` = primary).
    pub fn switch_subsheet(&mut self, target: usize) {
        if target == self.active_subsheet || target > self.subsheets.len() {
            return;
        }
        // Swap current back into its slot if currently on a sub-sheet.
        if self.active_subsheet > 0 {
            let slot = &mut self.subsheets[self.active_subsheet - 1];
            std::mem::swap(&mut self.cells, &mut slot.cells);
            std::mem::swap(&mut self.row_count, &mut slot.row_count);
            std::mem::swap(&mut self.col_count, &mut slot.col_count);
        }
        self.active_subsheet = target;
        if target > 0 {
            let slot = &mut self.subsheets[target - 1];
            std::mem::swap(&mut self.cells, &mut slot.cells);
            std::mem::swap(&mut self.row_count, &mut slot.row_count);
            std::mem::swap(&mut self.col_count, &mut slot.col_count);
        }
        self.recalc();
    }

    pub fn preview_text(&self) -> String {
        if let Some(note) = &self.note {
            return note.preview();
        }
        if let Some(deck) = &self.deck {
            return deck.preview_text();
        }
        if let Some(cards) = &self.cards {
            return cards.preview_text();
        }
        if let Some(udm) = &self.udm {
            return udm.preview_text();
        }
        if let Some(kb) = &self.kanban {
            return kb.preview_text();
        }
        if let Some(cal) = &self.calendar {
            return cal.preview_text();
        }
        if let Some(cv) = &self.canvas {
            return cv.preview_text();
        }
        let mut parts = Vec::new();
        for r in 1..self.row_count.min(6) {
            for c in 0..self.col_count.min(3) {
                let t = self.display_text(CellPos::new(c, r));
                if !t.is_empty() {
                    parts.push(t);
                    break;
                }
            }
            if parts.len() >= 3 {
                break;
            }
        }
        if parts.is_empty() {
            "Empty sheet".into()
        } else {
            parts.join(", ")
        }
    }

    pub fn matches_search(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        if self.title.to_lowercase().contains(&q) {
            return true;
        }
        if let Some(note) = &self.note {
            return note.plain_text().to_lowercase().contains(&q);
        }
        if let Some(deck) = &self.deck {
            return deck.slides.iter().any(|sl| {
                sl.title.to_lowercase().contains(&q)
                    || sl.body.to_lowercase().contains(&q)
                    || sl.notes.to_lowercase().contains(&q)
            });
        }
        if let Some(cards) = &self.cards {
            return cards.cards.iter().any(|c| {
                c.front.to_lowercase().contains(&q) || c.back.to_lowercase().contains(&q)
            });
        }
        if let Some(udm) = &self.udm {
            return udm.matches_search(&q);
        }
        if let Some(kb) = &self.kanban {
            return kb.matches_search(&q);
        }
        if let Some(cal) = &self.calendar {
            return cal.matches_search(&q);
        }
        if let Some(cv) = &self.canvas {
            return cv.matches_search(&q);
        }
        for (pos, cell) in &self.cells {
            if cell.raw.to_lowercase().contains(&q) {
                return true;
            }
            if self.display_text(*pos).to_lowercase().contains(&q) {
                return true;
            }
        }
        false
    }

    pub fn insert_row(&mut self, at: usize) {
        self.row_count += 1;
        let mut next = BTreeMap::new();
        for (pos, mut cell) in std::mem::take(&mut self.cells) {
            let new_row = if pos.row >= at { pos.row + 1 } else { pos.row };
            if cell.raw.starts_with('=') {
                cell.raw = shift_formula_refs(&cell.raw, 0, if pos.row >= at { 1 } else { 0 });
            }
            next.insert(CellPos::new(pos.col, new_row), cell);
        }
        self.cells = next;
        self.recalc();
    }

    pub fn delete_row(&mut self, at: usize) {
        if self.row_count <= 1 {
            return;
        }
        self.row_count -= 1;
        let mut next = BTreeMap::new();
        for (pos, mut cell) in std::mem::take(&mut self.cells) {
            if pos.row == at {
                continue;
            }
            let new_row = if pos.row > at { pos.row - 1 } else { pos.row };
            if cell.raw.starts_with('=') && pos.row > at {
                cell.raw = shift_formula_refs(&cell.raw, 0, -1);
            }
            next.insert(CellPos::new(pos.col, new_row), cell);
        }
        self.cells = next;
        self.recalc();
    }

    pub fn insert_col(&mut self, at: usize) {
        self.col_count += 1;
        let w = self.col_width(at);
        if at <= self.col_widths.len() {
            self.col_widths.insert(at, w);
        } else {
            self.col_widths.push(112.0);
        }
        let mut next = BTreeMap::new();
        for (pos, mut cell) in std::mem::take(&mut self.cells) {
            let new_col = if pos.col >= at { pos.col + 1 } else { pos.col };
            if cell.raw.starts_with('=') && pos.col >= at {
                cell.raw = shift_formula_refs(&cell.raw, 1, 0);
            }
            next.insert(CellPos::new(new_col, pos.row), cell);
        }
        self.cells = next;
        for r in &mut self.cond_formats {
            if r.col >= at {
                r.col += 1;
            }
        }
        self.col_summaries = std::mem::take(&mut self.col_summaries)
            .into_iter()
            .map(|(c, k)| (if c >= at { c + 1 } else { c }, k))
            .collect();
        self.hidden_cols = std::mem::take(&mut self.hidden_cols)
            .into_iter()
            .map(|c| if c >= at { c + 1 } else { c })
            .collect();
        self.recalc();
    }

    pub fn delete_col(&mut self, at: usize) {
        if self.col_count <= 1 {
            return;
        }
        self.col_count -= 1;
        if at < self.col_widths.len() {
            self.col_widths.remove(at);
        }
        let mut next = BTreeMap::new();
        for (pos, mut cell) in std::mem::take(&mut self.cells) {
            if pos.col == at {
                continue;
            }
            let new_col = if pos.col > at { pos.col - 1 } else { pos.col };
            if cell.raw.starts_with('=') && pos.col > at {
                cell.raw = shift_formula_refs(&cell.raw, -1, 0);
            }
            next.insert(CellPos::new(new_col, pos.row), cell);
        }
        self.cells = next;
        self.cond_formats.retain_mut(|r| {
            if r.col == at {
                false
            } else {
                if r.col > at {
                    r.col -= 1;
                }
                true
            }
        });
        self.col_summaries = std::mem::take(&mut self.col_summaries)
            .into_iter()
            .filter_map(|(c, k)| {
                if c == at {
                    None
                } else {
                    Some((if c > at { c - 1 } else { c }, k))
                }
            })
            .collect();
        self.hidden_cols = std::mem::take(&mut self.hidden_cols)
            .into_iter()
            .filter_map(|c| {
                if c == at {
                    None
                } else {
                    Some(if c > at { c - 1 } else { c })
                }
            })
            .collect();
        self.recalc();
    }

    #[allow(dead_code)]
    pub fn clear_cell(&mut self, pos: CellPos) {
        if let Some(c) = self.cells.get_mut(&pos) {
            c.raw.clear();
        }
        self.recalc();
    }

    /// Computes a clean auto-fit width for `col` based on header + displayed cell lengths.
    pub fn auto_fit_column(&mut self, col: usize, extra_pad: f32) -> f32 {
        let mut max_chars = crate::formula::col_to_letters(col).len().max(3);
        for (&pos, _) in &self.cells {
            if pos.col == col {
                let len = self.display_text(pos).chars().count();
                if len > max_chars {
                    max_chars = len;
                }
            }
        }
        let width = (max_chars as f32 * 7.4 + 26.0 + extra_pad).clamp(64.0, 320.0);
        if col >= self.col_widths.len() {
            self.col_widths.resize(col + 1, 118.0);
        }
        self.col_widths[col] = width;
        width
    }

    pub fn auto_fit_all_columns(&mut self, extra_pad: f32) {
        let cols = self.col_count;
        for c in 0..cols {
            self.auto_fit_column(c, extra_pad);
        }
    }

    pub fn set_col_width(&mut self, col: usize, width: f32) {
        let clamped = width.clamp(52.0, 420.0);
        if col >= self.col_widths.len() {
            self.col_widths.resize(col + 1, 118.0);
        }
        self.col_widths[col] = clamped;
    }

    /// Reorders column `from` to index `to`, remapping column widths and formula refs.
    pub fn move_column(&mut self, from: usize, to: usize) {
        if from == to || from >= self.col_count || to >= self.col_count {
            return;
        }
        if self.col_widths.len() < self.col_count {
            self.col_widths.resize(self.col_count, 118.0);
        }
        let moved_w = self.col_widths.remove(from);
        self.col_widths.insert(to, moved_w);

        let remap_col = |c: usize| -> usize {
            if c == from {
                to
            } else if from < to && c > from && c <= to {
                c - 1
            } else if to < from && c >= to && c < from {
                c + 1
            } else {
                c
            }
        };

        let mut next = BTreeMap::new();
        for (pos, mut cell) in std::mem::take(&mut self.cells) {
            let nc = remap_col(pos.col);
            if cell.raw.starts_with('=') {
                cell.raw = remap_formula_columns(&cell.raw, &remap_col);
            }
            next.insert(CellPos::new(nc, pos.row), cell);
        }
        self.cells = next;
        for r in &mut self.cond_formats {
            r.col = remap_col(r.col);
        }
        self.col_summaries = std::mem::take(&mut self.col_summaries)
            .into_iter()
            .map(|(c, k)| (remap_col(c), k))
            .collect();
        self.hidden_cols = std::mem::take(&mut self.hidden_cols)
            .into_iter()
            .map(&remap_col)
            .collect();
        self.recalc();
    }

    pub fn visible_cols(&self) -> Vec<usize> {
        let mut cols: Vec<usize> = (0..self.col_count)
            .filter(|c| !self.hidden_cols.contains(c))
            .collect();
        if cols.is_empty() && self.col_count > 0 {
            cols.push(0);
        }
        cols
    }

    pub fn col_has_any_data(&self, col: usize) -> bool {
        self.cells
            .iter()
            .any(|(pos, cell)| pos.col == col && !cell.raw.trim().is_empty())
    }

    /// Computes (sum, avg, count, min, max, distinct) over `rows` for `col`.
    pub fn col_stats_for_rows(&self, col: usize, rows: &[usize]) -> (f64, f64, usize, f64, f64, usize) {
        let mut sum = 0.0_f64;
        let mut count_num = 0usize;
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        let mut distinct: HashSet<String> = HashSet::new();
        for &r in rows {
            let pos = CellPos::new(col, r);
            let disp = self.display_text(pos).trim().to_string();
            if !disp.is_empty() {
                distinct.insert(disp.to_ascii_lowercase());
            }
            if let Ok(n) = self.get_value(pos).to_number() {
                if n.is_finite() {
                    sum += n;
                    count_num += 1;
                    min_v = min_v.min(n);
                    max_v = max_v.max(n);
                }
            }
        }
        let avg = if count_num > 0 { sum / count_num as f64 } else { 0.0 };
        if count_num == 0 {
            min_v = 0.0;
            max_v = 0.0;
        }
        (sum, avg, count_num, min_v, max_v, distinct.len())
    }

    pub fn default_summary_for_col(&self, col: usize, rows: &[usize]) -> SummaryKind {
        let (_sum, _avg, count_num, _min, _max, distinct) = self.col_stats_for_rows(col, rows);
        if count_num > 0 {
            SummaryKind::Sum
        } else if distinct > 0 {
            SummaryKind::Count
        } else {
            SummaryKind::None
        }
    }

    pub fn format_summary_cell(&self, col: usize, kind: SummaryKind, rows: &[usize]) -> String {
        if kind == SummaryKind::None {
            return String::new();
        }
        let (sum, avg, count_num, min_v, max_v, distinct) = self.col_stats_for_rows(col, rows);
        let fmt = self.get_style(CellPos::new(col, 1)).format;
        let fmt_num = |n: f64| match fmt {
            NumberFormat::Currency => format!("${n:.2}"),
            NumberFormat::Percent => format!("{:.1}%", n * 100.0),
            NumberFormat::Integer => format!("{n:.0}"),
            _ => format_plain_number(n),
        };
        match kind {
            SummaryKind::None => String::new(),
            SummaryKind::Sum => if count_num > 0 { format!("Σ {}", fmt_num(sum)) } else { "—".into() },
            SummaryKind::Avg => if count_num > 0 { format!("x̄ {}", fmt_num(avg)) } else { "—".into() },
            SummaryKind::Count => {
                let non_empty = rows
                    .iter()
                    .filter(|&&r| !self.display_text(CellPos::new(col, r)).trim().is_empty())
                    .count();
                format!("# {non_empty}")
            }
            SummaryKind::Min => if count_num > 0 { format!("↓ {}", fmt_num(min_v)) } else { "—".into() },
            SummaryKind::Max => if count_num > 0 { format!("↑ {}", fmt_num(max_v)) } else { "—".into() },
            SummaryKind::Distinct => format!("◈ {distinct}"),
        }
    }

    /// Evaluates all conditional formatting rules over `data_rows` once per frame.
    pub fn eval_cond_formats(&self, data_rows: &[usize]) -> HashMap<CellPos, CondStyle> {
        let mut out: HashMap<CellPos, CondStyle> = HashMap::new();
        if self.cond_formats.is_empty() || data_rows.is_empty() {
            return out;
        }
        for rule in &self.cond_formats {
            let col = rule.col;
            if col >= self.col_count {
                continue;
            }
            match &rule.kind {
                CondFormatKind::DataBar { color } => {
                    let nums: Vec<(usize, f64)> = data_rows
                        .iter()
                        .filter_map(|&r| {
                            self.get_value(CellPos::new(col, r))
                                .to_number()
                                .ok()
                                .filter(|n| n.is_finite())
                                .map(|n| (r, n))
                        })
                        .collect();
                    let max_abs = nums
                        .iter()
                        .map(|(_, n)| n.abs())
                        .fold(0.0_f64, f64::max);
                    if max_abs > 0.0 {
                        for (r, n) in nums {
                            let frac = (n.abs() / max_abs).clamp(0.02, 1.0) as f32;
                            out.entry(CellPos::new(col, r)).or_default().data_bar = Some((frac, *color));
                        }
                    }
                }
                CondFormatKind::ColorScale { min_color, mid_color, max_color } => {
                    let nums: Vec<(usize, f64)> = data_rows
                        .iter()
                        .filter_map(|&r| {
                            self.get_value(CellPos::new(col, r))
                                .to_number()
                                .ok()
                                .filter(|n| n.is_finite())
                                .map(|n| (r, n))
                        })
                        .collect();
                    if let (Some(&(_, _)), true) = (nums.first(), nums.len() >= 1) {
                        let min_v = nums.iter().map(|(_, n)| *n).fold(f64::INFINITY, f64::min);
                        let max_v = nums.iter().map(|(_, n)| *n).fold(f64::NEG_INFINITY, f64::max);
                        let span = (max_v - min_v).max(1e-9);
                        for (r, n) in nums {
                            let t = ((n - min_v) / span).clamp(0.0, 1.0) as f32;
                            let rgb = if t < 0.5 {
                                lerp_rgb(*min_color, *mid_color, t * 2.0)
                            } else {
                                lerp_rgb(*mid_color, *max_color, (t - 0.5) * 2.0)
                            };
                            let entry = out.entry(CellPos::new(col, r)).or_default();
                            entry.bg_color = Some(rgb);
                            entry.text_color = Some(0x1F2320);
                        }
                    }
                }
                CondFormatKind::IconSet => {
                    let nums: Vec<(usize, f64)> = data_rows
                        .iter()
                        .filter_map(|&r| {
                            self.get_value(CellPos::new(col, r))
                                .to_number()
                                .ok()
                                .filter(|n| n.is_finite())
                                .map(|n| (r, n))
                        })
                        .collect();
                    if !nums.is_empty() {
                        let min_v = nums.iter().map(|(_, n)| *n).fold(f64::INFINITY, f64::min);
                        let max_v = nums.iter().map(|(_, n)| *n).fold(f64::NEG_INFINITY, f64::max);
                        let span = (max_v - min_v).max(1e-9);
                        for (r, n) in nums {
                            let t = (n - min_v) / span;
                            let icon_rgb = if t >= 0.66 {
                                0x16A34A // green
                            } else if t >= 0.33 {
                                0xD97706 // amber
                            } else {
                                0xDC2626 // red
                            };
                            out.entry(CellPos::new(col, r)).or_default().icon_color = Some(icon_rgb);
                        }
                    }
                }
                CondFormatKind::Duplicates => {
                    let mut counts: HashMap<String, usize> = HashMap::new();
                    for &r in data_rows {
                        let k = self.display_text(CellPos::new(col, r)).trim().to_ascii_lowercase();
                        if !k.is_empty() {
                            *counts.entry(k).or_default() += 1;
                        }
                    }
                    for &r in data_rows {
                        let pos = CellPos::new(col, r);
                        let k = self.display_text(pos).trim().to_ascii_lowercase();
                        if !k.is_empty() && counts.get(&k).copied().unwrap_or(0) > 1 {
                            let e = out.entry(pos).or_default();
                            if rule.bg_color.is_some() { e.bg_color = rule.bg_color; }
                            if rule.text_color.is_some() { e.text_color = rule.text_color; }
                        }
                    }
                }
                CondFormatKind::TopN(n) => {
                    let mut nums: Vec<(usize, f64)> = data_rows
                        .iter()
                        .filter_map(|&r| {
                            self.get_value(CellPos::new(col, r))
                                .to_number()
                                .ok()
                                .filter(|v| v.is_finite())
                                .map(|v| (r, v))
                        })
                        .collect();
                    nums.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                    for (r, _) in nums.into_iter().take(*n) {
                        let e = out.entry(CellPos::new(col, r)).or_default();
                        if rule.bg_color.is_some() { e.bg_color = rule.bg_color; }
                        if rule.text_color.is_some() { e.text_color = rule.text_color; }
                    }
                }
                CondFormatKind::GreaterThan(thr) => {
                    for &r in data_rows {
                        let pos = CellPos::new(col, r);
                        if self.get_value(pos).to_number().is_ok_and(|v| v > *thr) {
                            let e = out.entry(pos).or_default();
                            if rule.bg_color.is_some() { e.bg_color = rule.bg_color; }
                            if rule.text_color.is_some() { e.text_color = rule.text_color; }
                        }
                    }
                }
                CondFormatKind::LessThan(thr) => {
                    for &r in data_rows {
                        let pos = CellPos::new(col, r);
                        if self.get_value(pos).to_number().is_ok_and(|v| v < *thr) {
                            let e = out.entry(pos).or_default();
                            if rule.bg_color.is_some() { e.bg_color = rule.bg_color; }
                            if rule.text_color.is_some() { e.text_color = rule.text_color; }
                        }
                    }
                }
                CondFormatKind::Between(lo, hi) => {
                    let (a, b) = if lo <= hi { (*lo, *hi) } else { (*hi, *lo) };
                    for &r in data_rows {
                        let pos = CellPos::new(col, r);
                        if self.get_value(pos).to_number().is_ok_and(|v| v >= a && v <= b) {
                            let e = out.entry(pos).or_default();
                            if rule.bg_color.is_some() { e.bg_color = rule.bg_color; }
                            if rule.text_color.is_some() { e.text_color = rule.text_color; }
                        }
                    }
                }
                CondFormatKind::Contains(needle) => {
                    let q = needle.trim().to_ascii_lowercase();
                    if !q.is_empty() {
                        for &r in data_rows {
                            let pos = CellPos::new(col, r);
                            if self.display_text(pos).to_ascii_lowercase().contains(&q) {
                                let e = out.entry(pos).or_default();
                                if rule.bg_color.is_some() { e.bg_color = rule.bg_color; }
                                if rule.text_color.is_some() { e.text_color = rule.text_color; }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Parses DevExpress-style Find Panel query supporting `"quoted phrases"`, `AND`/`OR`,
    /// and `col:value` (header name or column letters).
    pub fn find_matches(&self, query: &str, rows: &[usize], visible_cols: &[usize]) -> Vec<CellPos> {
        let q = query.trim();
        if q.is_empty() {
            return Vec::new();
        }
        let or_groups = parse_find_query(q);
        let mut hits = Vec::new();
        for &r in rows {
            for &c in visible_cols {
                let pos = CellPos::new(c, r);
                let disp = self.display_text(pos).to_ascii_lowercase();
                if disp.is_empty() {
                    continue;
                }
                let hdr = self.display_text(CellPos::new(c, 0)).to_ascii_lowercase();
                let letter = col_to_letters(c).to_ascii_lowercase();
                let cell_hit = or_groups.iter().any(|terms| {
                    terms.iter().all(|(col_opt, needle)| {
                        if let Some(cf) = col_opt {
                            (hdr.contains(cf) || letter == *cf) && disp.contains(needle)
                        } else {
                            disp.contains(needle)
                        }
                    })
                });
                if cell_hit {
                    hits.push(pos);
                }
            }
        }
        hits
    }

    pub fn row_matches_find(&self, r: usize, query: &str, visible_cols: &[usize]) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return true;
        }
        let or_groups = parse_find_query(q);
        or_groups.iter().any(|terms| {
            terms.iter().all(|(col_opt, needle)| {
                visible_cols.iter().any(|&c| {
                    let hdr = self.display_text(CellPos::new(c, 0)).to_ascii_lowercase();
                    let letter = col_to_letters(c).to_ascii_lowercase();
                    if let Some(cf) = col_opt {
                        if !hdr.contains(cf) && letter != *cf {
                            return false;
                        }
                    }
                    self.display_text(CellPos::new(c, r))
                        .to_ascii_lowercase()
                        .contains(needle)
                })
            })
        })
    }

    pub fn page_layout(&self, visible_cols: &[usize], visible_rows_count: usize) -> PageLayoutResult {
        let widths: Vec<f32> = visible_cols.iter().map(|&c| self.col_width(c)).collect();
        compute_page_layout(&widths, visible_rows_count, 27.0, &self.page_setup)
    }
    pub fn snapshot_data_rows(&self) -> Vec<Vec<(usize, Cell)>> {
        let last = self.last_data_row();
        let mut out = Vec::with_capacity(last);
        for r in 1..=last {
            let row_cells: Vec<(usize, Cell)> = self
                .cells
                .iter()
                .filter(|(p, _)| p.row == r)
                .map(|(p, c)| (p.col, c.clone()))
                .collect();
            out.push(row_cells);
        }
        out
    }

    /// Restores data rows from a previous `snapshot_data_rows()` capture (row 0 untouched).
    pub fn restore_data_rows(&mut self, rows: &[Vec<(usize, Cell)>]) {
        let last = self.last_data_row().max(rows.len());
        self.cells.retain(|p, _| p.row == 0 || p.row > last);
        for (i, row_cells) in rows.iter().enumerate() {
            let r = i + 1;
            for (c, cell) in row_cells {
                self.cells.insert(CellPos::new(*c, r), cell.clone());
            }
        }
        self.recalc();
    }

    /// Exports a rectangular range as TSV (optionally prepending header row 0).
    pub fn range_to_tsv(&self, a: CellPos, b: CellPos, include_headers: bool) -> String {
        let c0 = a.col.min(b.col);
        let c1 = a.col.max(b.col);
        let r0 = a.row.min(b.row);
        let r1 = a.row.max(b.row);
        let mut lines = Vec::new();
        if include_headers && r0 > 0 {
            let hdr: Vec<String> = (c0..=c1)
                .map(|c| self.display_text(CellPos::new(c, 0)))
                .collect();
            lines.push(hdr.join("\t"));
        }
        for r in r0..=r1 {
            let cols: Vec<String> = (c0..=c1)
                .map(|c| self.display_text(CellPos::new(c, r)))
                .collect();
            lines.push(cols.join("\t"));
        }
        lines.join("\n")
    }

    /// Returns true if a column looks categorical (2..=12 unique non-empty values across >= 3 data rows).
    pub fn is_categorical_col(&self, col: usize) -> bool {
        let last = self.last_data_row();
        if last < 3 {
            return false;
        }
        let uniq: Vec<String> = self
            .unique_values_in_col(col)
            .into_iter()
            .filter(|v| v != "(Blanks)")
            .collect();
        if uniq.len() < 2 || uniq.len() > 12 {
            return false;
        }
        let text_count = uniq.iter().filter(|v| parse_numeric_text(v).is_none()).count();
        text_count * 2 >= uniq.len()
    }

    /// Computes numeric sum across the given row indices for the first numeric column != `group_col`.
    pub fn sum_for_rows(&self, rows: &[usize], group_col: usize) -> Option<(usize, f64)> {
        let val_col = (0..self.col_count.min(8)).find(|&c| {
            c != group_col
                && rows
                    .iter()
                    .any(|&r| self.get_value(CellPos::new(c, r)).to_number().is_ok())
        })?;
        let sum: f64 = rows
            .iter()
            .filter_map(|&r| self.get_value(CellPos::new(val_col, r)).to_number().ok())
            .sum();
        Some((val_col, sum))
    }

    pub fn clear_formatting(&mut self, pos: CellPos) {
        if let Some(c) = self.cells.get_mut(&pos) {
            c.style = CellStyle::default();
        }
    }

    /// Returns the last row index (>= 1) containing any non-empty cell.
    pub fn last_data_row(&self) -> usize {
        self.cells
            .iter()
            .filter(|(p, c)| p.row >= 1 && !c.raw.trim().is_empty())
            .map(|(p, _)| p.row)
            .max()
            .unwrap_or(0)
    }

    /// Sorts data rows (1..=last_data_row) by `col`, keeping header row 0 pinned.
    pub fn sort_by_column(&mut self, col: usize, ascending: bool) {
        let last = self.last_data_row();
        if last <= 1 {
            return;
        }
        // Snapshot rows 1..=last along with their sort keys (numeric if possible, else case-insensitive text)
        let mut rows: Vec<(Option<f64>, String, Vec<(usize, Cell)>)> = Vec::with_capacity(last);
        for r in 1..=last {
            let pos = CellPos::new(col, r);
            let val = self.get_value(pos);
            let num = val.to_number().ok();
            let txt = self.display_text(pos).to_lowercase();
            let row_cells: Vec<(usize, Cell)> = self
                .cells
                .iter()
                .filter(|(p, _)| p.row == r)
                .map(|(p, c)| (p.col, c.clone()))
                .collect();
            rows.push((num, txt, row_cells));
        }

        // Partition empty rows to always stay at the bottom
        rows.sort_by(|a, b| {
            let a_empty = a.0.is_none() && a.1.trim().is_empty();
            let b_empty = b.0.is_none() && b.1.trim().is_empty();
            if a_empty != b_empty {
                return a_empty.cmp(&b_empty);
            }
            let ord = match (a.0, b.0) {
                (Some(na), Some(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                _ => a.1.cmp(&b.1),
            };
            if ascending { ord } else { ord.reverse() }
        });

        self.cells.retain(|p, _| p.row == 0 || p.row > last);
        for (i, (_, _, row_cells)) in rows.into_iter().enumerate() {
            let target_row = i + 1;
            for (c, cell) in row_cells {
                self.cells.insert(CellPos::new(c, target_row), cell);
            }
        }
        self.recalc();
    }

    /// Removes duplicate data rows (keeping header row 0 and first occurrence), returning count removed.
    pub fn remove_duplicate_rows(&mut self, key_cols: &[usize]) -> usize {
        let last = self.last_data_row();
        if last <= 1 {
            return 0;
        }
        let mut seen: HashSet<Vec<String>> = HashSet::new();
        let mut kept: Vec<Vec<(usize, Cell)>> = Vec::new();
        let mut removed = 0usize;
        for r in 1..=last {
            let row_cells: Vec<(usize, Cell)> = self
                .cells
                .iter()
                .filter(|(p, _)| p.row == r && !p.row.eq(&0))
                .map(|(p, c)| (p.col, c.clone()))
                .collect();
            if row_cells.iter().all(|(_, c)| c.raw.trim().is_empty()) {
                continue;
            }
            let key: Vec<String> = key_cols
                .iter()
                .map(|&c| self.display_text(CellPos::new(c, r)).trim().to_lowercase())
                .collect();
            if seen.insert(key) {
                kept.push(row_cells);
            } else {
                removed += 1;
            }
        }
        self.cells.retain(|p, _| p.row == 0 || p.row > last);
        for (i, row_cells) in kept.into_iter().enumerate() {
            let target_row = i + 1;
            for (c, cell) in row_cells {
                self.cells.insert(CellPos::new(c, target_row), cell);
            }
        }
        self.recalc();
        removed
    }

    /// Splits text values in `col` across adjacent columns using the detected delimiter (`,`, `;`, `\t`, `|`).
    /// Returns the number of rows split.
    pub fn text_to_columns(&mut self, col: usize) -> usize {
        let last = self.last_data_row();
        if last == 0 {
            return 0;
        }
        let candidates = ['\t', ';', '|', ','];
        let mut delim = None;
        for d in candidates {
            if (1..=last).any(|r| {
                let raw = self.get_raw(CellPos::new(col, r));
                !raw.starts_with('=') && raw.contains(d)
            }) {
                delim = Some(d);
                break;
            }
        }
        let Some(d) = delim else { return 0 };
        let mut splits: Vec<(usize, Vec<String>)> = Vec::new();
        let mut max_extra = 0usize;
        for r in 1..=last {
            let raw = self.get_raw(CellPos::new(col, r)).to_string();
            if raw.starts_with('=') || !raw.contains(d) {
                continue;
            }
            let parts: Vec<String> = raw.split(d).map(|s| s.trim().to_string()).collect();
            if parts.len() > 1 {
                max_extra = max_extra.max(parts.len() - 1);
                splits.push((r, parts));
            }
        }
        if splits.is_empty() {
            return 0;
        }
        // Make room by inserting `max_extra` columns right after `col`
        for _ in 0..max_extra {
            self.insert_col(col + 1);
        }
        let count = splits.len();
        for (r, parts) in splits {
            let base_style = self.get_style(CellPos::new(col, r));
            for (i, part) in parts.into_iter().enumerate() {
                self.set_cell(col + i, r, part, if i == 0 { base_style } else { CellStyle::default() });
            }
        }
        self.recalc();
        count
    }

    /// Trims leading/trailing whitespace and collapses internal runs of spaces in `[a, b]`.
    pub fn trim_range(&mut self, a: CellPos, b: CellPos) -> usize {
        let mut changed = 0usize;
        for r in a.row..=b.row {
            for c in a.col..=b.col {
                let pos = CellPos::new(c, r);
                if let Some(cell) = self.cells.get_mut(&pos) {
                    if !cell.raw.starts_with('=') && !cell.raw.is_empty() {
                        let cleaned = cell.raw.split_whitespace().collect::<Vec<_>>().join(" ");
                        if cleaned != cell.raw {
                            cell.raw = cleaned;
                            changed += 1;
                        }
                    }
                }
            }
        }
        if changed > 0 {
            self.recalc();
        }
        changed
    }

    /// Appends a live `=SUM(...)` subtotal row below the active data block for `col`.
    pub fn add_subtotal_row(&mut self, col: usize) -> Option<usize> {
        let last = self.last_data_row();
        if last == 0 {
            return None;
        }
        let target_row = last + 1;
        if target_row >= self.row_count {
            self.row_count = target_row + 10;
        }
        let col_letter = crate::formula::col_to_letters(col);
        let fmt = self.get_style(CellPos::new(col, last)).format;
        let label_col = if col > 0 { col - 1 } else { 0 };
        if label_col != col && self.get_raw(CellPos::new(label_col, target_row)).is_empty() {
            self.set_cell(
                label_col,
                target_row,
                "Total",
                CellStyle {
                    bold: true,
                    fill_color: Some(0xF1F3F1),
                    text_color: Some(0x236B42),
                    ..CellStyle::default()
                },
            );
        }
        self.set_cell(
            col,
            target_row,
            format!("=SUM({col_letter}2:{col_letter}{})", last + 1),
            CellStyle {
                bold: true,
                align: HAlign::Right,
                format: if fmt == NumberFormat::Automatic { NumberFormat::Number } else { fmt },
                fill_color: Some(0xF1F3F1),
                text_color: Some(0x236B42),
                ..CellStyle::default()
            },
        );
        self.recalc();
        Some(target_row)
    }

    /// Returns distinct values in `col` across rows `1..=last_data_row()`, sorted naturally.
    /// Empty cells within the data range are represented as `"(Blanks)"`.
    pub fn unique_values_in_col(&self, col: usize) -> Vec<String> {
        let last = self.last_data_row();
        if last == 0 {
            return Vec::new();
        }
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        for r in 1..=last {
            let txt = self.display_text(CellPos::new(col, r)).trim().to_string();
            let display = if txt.is_empty() { "(Blanks)".to_string() } else { txt };
            let key = display.to_lowercase();
            seen.entry(key).or_insert(display);
        }
        let mut vals: Vec<String> = seen.into_values().collect();
        vals.sort_by(|a, b| {
            if a == "(Blanks)" {
                return std::cmp::Ordering::Greater;
            }
            if b == "(Blanks)" {
                return std::cmp::Ordering::Less;
            }
            let na = parse_numeric_text(a);
            let nb = parse_numeric_text(b);
            match (na, nb) {
                (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                _ => a.to_lowercase().cmp(&b.to_lowercase()),
            }
        });
        vals
    }

    /// Normalized filter key for a cell value in `col` at `row`.
    pub fn filter_value_key(&self, row: usize, col: usize) -> String {
        let txt = self.display_text(CellPos::new(col, row)).trim().to_string();
        if txt.is_empty() {
            "(blanks)".to_string()
        } else {
            txt.to_lowercase()
        }
    }

    /// Returns whether `col` looks like a populated table header column in row 0.
    pub fn is_header_col(&self, col: usize) -> bool {
        !self.get_raw(CellPos::new(col, 0)).trim().is_empty()
    }

    /// Checks whether `row` satisfies all active per-column value and text filters.
    pub fn row_passes_filters(
        &self,
        row: usize,
        excluded_by_col: &BTreeMap<usize, HashSet<String>>,
        text_by_col: &BTreeMap<usize, String>,
    ) -> bool {
        if row == 0 {
            return true;
        }
        for (&col, excluded) in excluded_by_col {
            if excluded.is_empty() {
                continue;
            }
            let key = self.filter_value_key(row, col);
            if excluded.contains(&key) {
                return false;
            }
        }
        for (&col, query) in text_by_col {
            let q = query.trim().to_lowercase();
            if q.is_empty() {
                continue;
            }
            let txt = self.display_text(CellPos::new(col, row)).to_lowercase();
            if !txt.contains(&q) {
                return false;
            }
        }
        true
    }

    pub fn invalid_cells_for_rule(&self, col: usize, rule: ValidationRule) -> HashSet<CellPos> {
        let mut bad = HashSet::new();
        if rule == ValidationRule::None {
            return bad;
        }
        let last = self.last_data_row();
        for r in 1..=last {
            let pos = CellPos::new(col, r);
            let raw = self.get_raw(pos).trim();
            let val = self.get_value(pos);
            let ok = match rule {
                ValidationRule::None => true,
                ValidationRule::NonEmpty => !raw.is_empty(),
                ValidationRule::NumberOnly => raw.is_empty() || val.to_number().is_ok(),
                ValidationRule::PositiveNumber => raw.is_empty() || val.to_number().is_ok_and(|n| n > 0.0),
                ValidationRule::Percent0to100 => raw.is_empty() || val.to_number().is_ok_and(|n| (0.0..=100.0).contains(&n)),
            };
            if !ok {
                bad.insert(pos);
            }
        }
        bad
    }

    pub fn selection_stats(&self, anchor: CellPos, end: CellPos) -> SelectionStats {
        let c0 = anchor.col.min(end.col);
        let c1 = anchor.col.max(end.col);
        let r0 = anchor.row.min(end.row);
        let r1 = anchor.row.max(end.row);
        let mut count = 0usize;
        let mut num_count = 0usize;
        let mut sum = 0.0;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for r in r0..=r1 {
            for c in c0..=c1 {
                let pos = CellPos::new(c, r);
                let v = self.get_value(pos);
                if !v.is_empty() {
                    count += 1;
                }
                if let Value::Number(n) = v {
                    num_count += 1;
                    sum += n;
                    min = min.min(n);
                    max = max.max(n);
                }
            }
        }
        SelectionStats {
            count,
            num_count,
            sum,
            avg: if num_count > 0 { Some(sum / num_count as f64) } else { None },
            min: if num_count > 0 { Some(min) } else { None },
            max: if num_count > 0 { Some(max) } else { None },
        }
    }

    pub fn chart_series(&self, spec: &ChartSpec) -> Vec<(String, f64)> {
        let mut out = Vec::new();
        let end = spec.end_row.min(self.row_count.saturating_sub(1));
        for r in spec.start_row..=end {
            let label = self.display_text(CellPos::new(spec.label_col, r));
            let val = match self.get_value(CellPos::new(spec.value_col, r)) {
                Value::Number(n) if n.is_finite() => n,
                _ => continue,
            };
            let lbl = if label.is_empty() { format!("Row {}", r + 1) } else { label };
            out.push((lbl, val));
        }
        out
    }

    pub fn chart_grouped_series(&self, spec: &ChartSpec) -> Vec<(String, f64, f64)> {
        let c2 = spec.value_col_2.unwrap_or(spec.value_col + 1);
        let mut out = Vec::new();
        let end = spec.end_row.min(self.row_count.saturating_sub(1));
        for r in spec.start_row..=end {
            let label = self.display_text(CellPos::new(spec.label_col, r));
            if label.is_empty() {
                continue;
            }
            let v1 = match self.get_value(CellPos::new(spec.value_col, r)) {
                Value::Number(n) if n.is_finite() => n,
                _ => 0.0,
            };
            let v2 = match self.get_value(CellPos::new(c2, r)) {
                Value::Number(n) if n.is_finite() => n,
                _ => 0.0,
            };
            out.push((label, v1, v2));
        }
        out
    }

    pub fn to_csv(&self) -> String {
        let mut max_r = 0;
        let mut max_c = 0;
        for (p, c) in &self.cells {
            if !c.raw.is_empty() {
                max_r = max_r.max(p.row);
                max_c = max_c.max(p.col);
            }
        }
        let mut out = String::new();
        for r in 0..=max_r {
            let mut row = Vec::new();
            for c in 0..=max_c {
                let t = self.display_text(CellPos::new(c, r));
                if t.contains(',') || t.contains('"') || t.contains('\n') {
                    row.push(format!("\"{}\"", t.replace('"', "\"\"")));
                } else {
                    row.push(t);
                }
            }
            out.push_str(&row.join(","));
            out.push('\n');
        }
        out
    }
}

/// Pure-Rust RFC-4180 CSV parser (handles quoted fields, escaped quotes, CRLF/LF).
pub fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' => in_quotes = true,
                ',' => {
                    row.push(field.trim().to_string());
                    field.clear();
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(field.trim().to_string());
                    field.clear();
                    if row.iter().any(|s| !s.is_empty()) {
                        rows.push(row);
                    }
                    row = Vec::new();
                }
                '\n' => {
                    row.push(field.trim().to_string());
                    field.clear();
                    if row.iter().any(|s| !s.is_empty()) {
                        rows.push(row);
                    }
                    row = Vec::new();
                }
                _ => field.push(ch),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field.trim().to_string());
        if row.iter().any(|s| !s.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct SelectionStats {
    pub count: usize,
    pub num_count: usize,
    pub sum: f64,
    pub avg: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

struct SheetResolver<'a> {
    current: CellPos,
    cells: &'a BTreeMap<CellPos, Cell>,
    cache: &'a mut HashMap<CellPos, Value>,
    visiting: &'a mut HashSet<CellPos>,
}

impl CellResolver for SheetResolver<'_> {
    fn get_cell(&mut self, pos: CellPos) -> Value {
        eval_cell_recursive(pos, self.cells, self.cache, self.visiting)
    }

    fn current_cell(&self) -> CellPos {
        self.current
    }
}

fn eval_cell_recursive(
    pos: CellPos,
    cells: &BTreeMap<CellPos, Cell>,
    cache: &mut HashMap<CellPos, Value>,
    visiting: &mut HashSet<CellPos>,
) -> Value {
    if let Some(v) = cache.get(&pos) {
        return v.clone();
    }
    let Some(cell) = cells.get(&pos) else {
        return Value::Empty;
    };
    let raw = cell.raw.trim();
    if raw.is_empty() {
        return Value::Empty;
    }
    if matches!(cell.style.format, NumberFormat::PlainText) {
        let v = Value::Text(cell.raw.clone());
        cache.insert(pos, v.clone());
        return v;
    }
    if raw.starts_with('=') {
        if !visiting.insert(pos) {
            return Value::Error(CalcError::Cycle);
        }
        let mut resolver = SheetResolver { current: pos, cells, cache, visiting };
        let val = eval_formula(raw, &mut resolver);
        visiting.remove(&pos);
        cache.insert(pos, val.clone());
        return val;
    }
    let val = if let Some(err) = CalcError::from_literal(raw) {
        Value::Error(err)
    } else if raw.eq_ignore_ascii_case("true") {
        Value::Bool(true)
    } else if raw.eq_ignore_ascii_case("false") {
        Value::Bool(false)
    } else if let Some(n) = parse_numeric_text(raw) {
        Value::Number(n)
    } else {
        Value::Text(cell.raw.clone())
    };
    cache.insert(pos, val.clone());
    val
}

pub fn format_with_commas(s: &str) -> String {
    let (neg, rest) = if let Some(r) = s.strip_prefix('-') { (true, r) } else { (false, s) };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };
    let bytes = int_part.as_bytes();
    let mut out = String::new();
    for (idx, b) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(*b as char);
    }
    if let Some(f) = frac_part {
        out.push('.');
        out.push_str(f);
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

pub fn format_number_with_style(n: f64, fmt: NumberFormat, raw: &str) -> String {
    match fmt {
        NumberFormat::Currency => {
            if n < -0.004 {
                format!("(${})", format_with_commas(&format!("{:.2}", n.abs())))
            } else {
                format!("${}", format_with_commas(&format!("{:.2}", n.abs())))
            }
        }
        NumberFormat::Accounting => {
            if n < -0.004 {
                format!("$ ({})", format_with_commas(&format!("{:.2}", n.abs())))
            } else if n.abs() <= 0.004 {
                "$ -".into()
            } else {
                format!("$ {}", format_with_commas(&format!("{:.2}", n.abs())))
            }
        }
        NumberFormat::Scientific => format!("{n:.2E}"),
        NumberFormat::Date => crate::formula::format_date_pattern(n, "mmm d, yyyy").unwrap_or_else(|| format_plain_number(n)),
        NumberFormat::Time => {
            let total_mins = (n.rem_euclid(1.0) * 1440.0).round() as i64 % 1440;
            let h24 = total_mins / 60;
            let mins = total_mins % 60;
            let (h12, ampm) = match h24 {
                0 => (12, "AM"),
                1..=11 => (h24, "AM"),
                12 => (12, "PM"),
                _ => (h24 - 12, "PM"),
            };
            format!("{h12}:{mins:02} {ampm}")
        }
        NumberFormat::Checkbox => if n != 0.0 { "TRUE".into() } else { "FALSE".into() },
        NumberFormat::Percent => format!("{:.1}%", n * 100.0),
        NumberFormat::Number => format_with_commas(&format!("{:.2}", n)),
        NumberFormat::Integer => format_with_commas(&format!("{}", n.round() as i64)),
        NumberFormat::PlainText => format_plain_number(n),
        NumberFormat::Automatic => {
            if raw.trim().starts_with('$') {
                format!("${}", format_with_commas(&format!("{:.2}", n)))
            } else if raw.trim().ends_with('%') {
                format!("{:.1}%", n * 100.0)
            } else {
                format_plain_number(n)
            }
        }
    }
}

fn default_next_folder_id() -> u64 { 1 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub active_id: u64,
    pub next_id: u64,
    #[serde(default)]
    pub folders: Vec<Folder>,
    #[serde(default)]
    pub active_folder: Option<u64>,
    #[serde(default = "default_next_folder_id")]
    pub next_folder_id: u64,
    #[serde(default)]
    pub templates: Vec<CustomTemplate>,
    #[serde(default = "default_next_template_id")]
    pub next_template_id: u64,
}

impl Workbook {
    pub fn active(&self) -> &Sheet {
        self.sheets
            .iter()
            .find(|s| s.id == self.active_id)
            .unwrap_or(&self.sheets[0])
    }

    pub fn active_mut(&mut self) -> &mut Sheet {
        let id = self.active_id;
        if let Some(idx) = self.sheets.iter().position(|s| s.id == id) {
            &mut self.sheets[idx]
        } else {
            &mut self.sheets[0]
        }
    }

    pub fn add_sheet(&mut self, title: impl Into<String>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut s = Sheet::new(id, title, "Just now");
        // If viewing a regular folder, place the new sheet in that folder
        if let Some(fid) = self.active_folder {
            if self.folders.iter().any(|f| f.id == fid && !f.is_smart) {
                s.folder_id = Some(fid);
            }
        }
        s.col_widths = vec![120.0; s.col_count];
        self.sheets.insert(0, s);
        self.active_id = id;
        id
    }

    pub fn add_folder(&mut self, name: impl Into<String>, is_smart: bool, filter_query: String) -> u64 {
        let id = self.next_folder_id.max(1);
        self.next_folder_id = id + 1;
        self.folders.push(Folder {
            id,
            name: name.into(),
            is_smart,
            filter_query,
        });
        id
    }

    pub fn delete_folder(&mut self, folder_id: u64) {
        self.folders.retain(|f| f.id != folder_id);
        for s in &mut self.sheets {
            if s.folder_id == Some(folder_id) {
                s.folder_id = None;
            }
        }
        if self.active_folder == Some(folder_id) {
            self.active_folder = None;
        }
    }

    pub fn sheet_matches_folder(&self, sheet: &Sheet, folder_id: Option<u64>) -> bool {
        let Some(fid) = folder_id else { return true };
        let Some(folder) = self.folders.iter().find(|f| f.id == fid) else {
            return true;
        };
        if folder.is_smart {
            let q = folder.filter_query.trim();
            if q.is_empty() {
                true
            } else {
                sheet.matches_search(q)
            }
        } else {
            sheet.folder_id == Some(fid)
        }
    }

    #[allow(dead_code)]
    pub fn sheet_count_for_folder(&self, folder_id: Option<u64>) -> usize {
        self.sheets
            .iter()
            .filter(|s| self.sheet_matches_folder(s, folder_id))
            .count()
    }

    pub fn delete_active(&mut self) {
        if self.sheets.len() <= 1 {
            return;
        }
        let id = self.active_id;
        self.sheets.retain(|s| s.id != id);
        self.active_id = self.sheets[0].id;
    }

    pub fn recalc_all(&mut self) {
        for s in &mut self.sheets {
            s.recalc();
        }
        for t in &mut self.templates {
            t.sheet.recalc();
        }
    }

    pub fn ensure_default_templates(&mut self) {
        if self.templates.is_empty() {
            self.templates = crate::samples::default_templates();
            self.next_template_id = self.templates.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        } else {
            if !self.templates.iter().any(|t| t.name == "Checkbook Register") {
                let id = self.next_template_id.max(self.templates.iter().map(|t| t.id).max().unwrap_or(0) + 1);
                self.next_template_id = id + 1;
                self.templates.push(CustomTemplate {
                    id,
                    name: "Checkbook Register".into(),
                    category: "Finance".into(),
                    description: "Running balance ledger with QFX / OFX bank import.".into(),
                    badge_color: 0xD9F0DC,
                    sheet: crate::samples::checkbook_register(10_000 + id),
                });
            }
            if !self.templates.iter().any(|t| t.name == "Biweekly Budget") {
                let id = self.next_template_id.max(self.templates.iter().map(|t| t.id).max().unwrap_or(0) + 1);
                self.next_template_id = id + 1;
                self.templates.push(CustomTemplate {
                    id,
                    name: "Biweekly Budget".into(),
                    category: "Finance".into(),
                    description: "2-paycheck summary with Donut & Budget vs. Actual charts.".into(),
                    badge_color: 0xDCE7FA,
                    sheet: crate::samples::biweekly_budget(10_000 + id),
                });
            }
        }
    }

    pub fn restore_default_templates(&mut self) {
        self.templates = crate::samples::default_templates();
        self.next_template_id = self.templates.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    }

    pub fn storage_path() -> Option<PathBuf> {
        Some(crate::platform::app_data_dir()?.join("workbook.json"))
    }

    pub fn save_to_disk(&self) {
        let Some(path) = Self::storage_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn load_from_disk() -> Option<Self> {
        let path = Self::storage_path()?;
        let data = std::fs::read_to_string(path).ok()?;
        let mut wb: Workbook = serde_json::from_str(&data).ok()?;
        if wb.sheets.is_empty() {
            return None;
        }
        wb.ensure_default_templates();
        wb.recalc_all();
        Some(wb)
    }
}

#[cfg(test)]
mod data_tests {
    use super::*;

    #[test]
    fn sort_and_dedupe_preserve_header() {
        let mut s = Sheet::new(1, "Expenses", "Now");
        s.set_cell(0, 0, "Item", CellStyle::default());
        s.set_cell(1, 0, "Cost", CellStyle::default());
        s.set_cell(0, 1, "Coffee", CellStyle::default());
        s.set_cell(1, 1, "5", CellStyle::default());
        s.set_cell(0, 2, "Rent", CellStyle::default());
        s.set_cell(1, 2, "1200", CellStyle::default());
        s.set_cell(0, 3, "Coffee", CellStyle::default());
        s.set_cell(1, 3, "5", CellStyle::default());
        s.set_cell(0, 4, "Bagel", CellStyle::default());
        s.set_cell(1, 4, "4", CellStyle::default());
        s.recalc();

        let removed = s.remove_duplicate_rows(&[0]);
        assert_eq!(removed, 1);
        assert_eq!(s.last_data_row(), 3);

        s.sort_by_column(1, true);
        assert_eq!(s.display_text(CellPos::new(0, 0)), "Item");
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Bagel");
        assert_eq!(s.display_text(CellPos::new(0, 3)), "Rent");

        s.sort_by_column(1, false);
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Rent");
    }

    #[test]
    fn csv_and_text_to_columns() {
        let rows = parse_csv("Name,Note\r\n\"Ada, L.\",\"Says \"\"Hi\"\"\"\nBob,42");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1], vec!["Ada, L.", "Says \"Hi\""]);

        let mut s = Sheet::new(1, "Split", "Now");
        s.set_cell(0, 0, "Full", CellStyle::default());
        s.set_cell(0, 1, "Jane, Doe", CellStyle::default());
        s.set_cell(0, 2, "John, Smith", CellStyle::default());
        let split = s.text_to_columns(0);
        assert_eq!(split, 2);
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Jane");
        assert_eq!(s.display_text(CellPos::new(1, 1)), "Doe");
    }

    #[test]
    fn trim_and_validation_and_subtotal() {
        let mut s = Sheet::new(1, "Clean", "Now");
        s.set_cell(0, 0, "Val", CellStyle::default());
        s.set_cell(0, 1, "  hello   world  ", CellStyle::default());
        s.set_cell(0, 2, "42", CellStyle::default());
        s.set_cell(0, 3, "-5", CellStyle::default());
        s.recalc();

        let trimmed = s.trim_range(CellPos::new(0, 1), CellPos::new(0, 1));
        assert_eq!(trimmed, 1);
        assert_eq!(s.get_raw(CellPos::new(0, 1)), "hello world");

        let bad = s.invalid_cells_for_rule(0, ValidationRule::PositiveNumber);
        assert!(bad.contains(&CellPos::new(0, 1)));
        assert!(bad.contains(&CellPos::new(0, 3)));
        assert!(!bad.contains(&CellPos::new(0, 2)));

        let sub_row = s.add_subtotal_row(0).unwrap();
        assert_eq!(sub_row, 4);
        assert!(s.get_raw(CellPos::new(0, 4)).starts_with("=SUM("));
    }

    #[test]
    fn autofilter_unique_values_and_multi_column_filter() {
        let mut s = Sheet::new(1, "Budget", "Now");
        s.set_cell(0, 0, "Category", CellStyle::default());
        s.set_cell(1, 0, "Status", CellStyle::default());
        s.set_cell(0, 1, "Rent", CellStyle::default());
        s.set_cell(1, 1, "Paid", CellStyle::default());
        s.set_cell(0, 2, "Groceries", CellStyle::default());
        s.set_cell(1, 2, "Pending", CellStyle::default());
        s.set_cell(0, 3, "Transit", CellStyle::default());
        s.set_cell(1, 3, "Paid", CellStyle::default());
        s.recalc();

        assert!(s.is_header_col(0));
        assert!(s.is_header_col(1));
        assert!(!s.is_header_col(2));
        assert_eq!(s.unique_values_in_col(1), vec!["Paid", "Pending"]);

        let mut excl = BTreeMap::new();
        let mut hide = HashSet::new();
        hide.insert("pending".to_string());
        excl.insert(1, hide);
        let text_f = BTreeMap::new();
        assert!(s.row_passes_filters(0, &excl, &text_f));
        assert!(s.row_passes_filters(1, &excl, &text_f));
        assert!(!s.row_passes_filters(2, &excl, &text_f));
        assert!(s.row_passes_filters(3, &excl, &text_f));

        let mut text_f2 = BTreeMap::new();
        text_f2.insert(0, "tran".to_string());
        assert!(!s.row_passes_filters(1, &excl, &text_f2));
        assert!(s.row_passes_filters(3, &excl, &text_f2));
    }

    #[test]
    fn move_column_and_autofit_and_tsv_and_snapshot() {
        let mut s = Sheet::new(1, "Reorder", "Now");
        s.set_cell(0, 0, "Name", CellStyle::default());
        s.set_cell(1, 0, "Price", CellStyle::default());
        s.set_cell(2, 0, "Double", CellStyle::default());
        s.set_cell(0, 1, "Coffee", CellStyle::default());
        s.set_cell(1, 1, "4.50", CellStyle::default());
        s.set_cell(2, 1, "=B2*2", CellStyle::default());
        s.set_cell(0, 2, "Tea", CellStyle::default());
        s.set_cell(1, 2, "3.00", CellStyle::default());
        s.set_cell(2, 2, "=B3*2", CellStyle::default());
        s.recalc();

        let orig = s.snapshot_data_rows();
        s.sort_by_column(1, true);
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Tea");
        s.restore_data_rows(&orig);
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Coffee");

        let tsv = s.range_to_tsv(CellPos::new(0, 1), CellPos::new(1, 2), true);
        assert_eq!(tsv, "Name\tPrice\nCoffee\t4.5\nTea\t3");

        let w = s.auto_fit_column(0, 0.0);
        assert!(w >= 64.0 && w <= 320.0);

        s.move_column(1, 0);
        assert_eq!(s.display_text(CellPos::new(0, 0)), "Price");
        assert_eq!(s.display_text(CellPos::new(1, 0)), "Name");
        assert_eq!(s.get_raw(CellPos::new(2, 1)), "=A2*2");
        assert_eq!(s.get_value(CellPos::new(2, 1)).to_number().unwrap(), 9.0);
    }

    #[test]
    fn excel_data_types_format_cleanly() {
        let mut s = Sheet::new(1, "Types", "Now");
        s.set_cell(0, 1, "2026-12-24", CellStyle { format: NumberFormat::Date, ..Default::default() });
        s.set_cell(1, 1, "14:30", CellStyle { format: NumberFormat::Time, ..Default::default() });
        s.set_cell(2, 1, "1234.5", CellStyle { format: NumberFormat::Accounting, ..Default::default() });
        s.set_cell(3, 1, "-50", CellStyle { format: NumberFormat::Accounting, ..Default::default() });
        s.set_cell(4, 1, "12345", CellStyle { format: NumberFormat::Scientific, ..Default::default() });
        s.set_cell(5, 1, "", CellStyle { format: NumberFormat::Checkbox, ..Default::default() });
        s.recalc();

        assert_eq!(s.display_text(CellPos::new(0, 1)), "Dec 24, 2026");
        assert_eq!(s.display_text(CellPos::new(1, 1)), "2:30 PM");
        assert_eq!(s.display_text(CellPos::new(2, 1)), "$ 1,234.50");
        assert_eq!(s.display_text(CellPos::new(3, 1)), "$ (50.00)");
        assert_eq!(s.display_text(CellPos::new(4, 1)), "1.23E4");
        assert_eq!(s.display_text(CellPos::new(5, 1)), "FALSE");
    }

    #[test]
    fn cond_formats_find_query_and_summaries_work() {
        let mut s = Sheet::new(1, "Sales", "Now");
        s.set_cell(0, 0, "City", CellStyle::default());
        s.set_cell(1, 0, "Amount", CellStyle::default());
        s.set_cell(0, 1, "Lisbon", CellStyle::default());
        s.set_cell(1, 1, "100", CellStyle::default());
        s.set_cell(0, 2, "Porto", CellStyle::default());
        s.set_cell(1, 2, "300", CellStyle::default());
        s.set_cell(0, 3, "Lisbon", CellStyle::default());
        s.set_cell(1, 3, "500", CellStyle::default());
        s.recalc();

        let rows = vec![1, 2, 3];
        let cols = vec![0, 1];
        assert!(s.row_matches_find(3, "city:lisbon AND 500", &cols));
        assert!(!s.row_matches_find(1, "city:lisbon AND 500", &cols));
        assert!(s.row_matches_find(2, "porto OR 500", &cols));
        assert_eq!(s.find_matches("lisbon", &rows, &cols).len(), 2);

        s.cond_formats.push(CondFormatRule {
            id: 1, col: 1, kind: CondFormatKind::DataBar { color: 0x236B42 }, bg_color: None, text_color: None,
        });
        s.cond_formats.push(CondFormatRule {
            id: 2, col: 0, kind: CondFormatKind::Duplicates, bg_color: Some(0xFDF1C2), text_color: None,
        });
        s.cond_formats.push(CondFormatRule {
            id: 3, col: 1, kind: CondFormatKind::IconSet, bg_color: None, text_color: None,
        });
        let cmap = s.eval_cond_formats(&rows);
        assert!(cmap[&CellPos::new(1, 3)].data_bar.unwrap().0 > 0.99);
        assert_eq!(cmap[&CellPos::new(1, 3)].icon_color, Some(0x16A34A));
        assert_eq!(cmap[&CellPos::new(0, 1)].bg_color, Some(0xFDF1C2));
        assert!(!cmap.get(&CellPos::new(0, 2)).and_then(|c| c.bg_color).is_some());

        let (sum, avg, cnt, min_v, max_v, dist) = s.col_stats_for_rows(1, &rows);
        assert_eq!((sum, avg, cnt, min_v, max_v, dist), (900.0, 300.0, 3, 100.0, 500.0, 3));
        assert_eq!(s.format_summary_cell(1, SummaryKind::Sum, &rows), "Σ 900");

        s.hidden_cols.insert(0);
        assert!(!s.visible_cols().contains(&0));
        s.hidden_cols.clear();
        s.move_column(1, 0);
        assert_eq!(s.cond_formats[0].col, 0);
    }
}

fn lerp_rgb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |shift: u32| -> u32 {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        (ca + (cb - ca) * t).round().clamp(0.0, 255.0) as u32
    };
    (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

fn parse_find_query(query: &str) -> Vec<Vec<(Option<String>, String)>> {
    // Tokenize honoring "quoted phrases"
    let mut tokens = Vec::new();
    let mut chars = query.chars().peekable();
    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }
        if ch == '"' {
            chars.next();
            let mut s = String::new();
            while let Some(c) = chars.next() {
                if c == '"' { break; }
                s.push(c);
            }
            if !s.is_empty() { tokens.push(s); }
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() { break; }
                s.push(c);
                chars.next();
            }
            tokens.push(s);
        }
    }
    let mut groups: Vec<Vec<(Option<String>, String)>> = vec![Vec::new()];
    for tok in tokens {
        if tok.eq_ignore_ascii_case("OR") {
            if !groups.last().is_some_and(|g| g.is_empty()) {
                groups.push(Vec::new());
            }
            continue;
        }
        if tok.eq_ignore_ascii_case("AND") {
            continue;
        }
        let lower = tok.to_ascii_lowercase();
        if let Some((col_part, val_part)) = lower.split_once(':') {
            if !col_part.is_empty() && !val_part.is_empty() {
                groups.last_mut().unwrap().push((Some(col_part.to_string()), val_part.to_string()));
                continue;
            }
        }
        groups.last_mut().unwrap().push((None, lower));
    }
    groups.retain(|g| !g.is_empty());
    groups
}
