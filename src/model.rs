use crate::formula::{
    CalcError, CellPos, CellResolver, Value, eval_formula, format_plain_number, parse_numeric_text,
    shift_formula_refs,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NumberFormat {
    #[default]
    Automatic,
    Number,
    Currency,
    Percent,
    Integer,
    PlainText,
}

impl NumberFormat {
    pub fn label(&self) -> &'static str {
        match self {
            NumberFormat::Automatic => "Automatic",
            NumberFormat::Number => "Number",
            NumberFormat::Currency => "Currency",
            NumberFormat::Percent => "Percent",
            NumberFormat::Integer => "Integer",
            NumberFormat::PlainText => "Plain text",
        }
    }

    pub const ALL: &'static [NumberFormat] = &[
        NumberFormat::Automatic,
        NumberFormat::Number,
        NumberFormat::Currency,
        NumberFormat::Percent,
        NumberFormat::Integer,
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
pub struct CellStyle {
    pub bold: bool,
    pub italic: bool,
    pub align: HAlign,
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

/// Curated palette matching the Apple Notes + sage-green aesthetic.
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
    #[serde(skip)]
    pub values: HashMap<CellPos, Value>,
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
        if matches!(style.format, NumberFormat::PlainText) {
            return self.get_raw(pos).to_string();
        }
        match val {
            Value::Empty => String::new(),
            Value::Error(e) => e.as_str().into(),
            Value::Bool(b) => if b { "TRUE".into() } else { "FALSE".into() },
            Value::Text(s) => s,
            Value::Number(n) => format_number_with_style(n, style.format, self.get_raw(pos)),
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

    pub fn preview_text(&self) -> String {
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
        self.recalc();
    }

    #[allow(dead_code)]
    pub fn clear_cell(&mut self, pos: CellPos) {
        if let Some(c) = self.cells.get_mut(&pos) {
            c.raw.clear();
        }
        self.recalc();
    }

    pub fn clear_formatting(&mut self, pos: CellPos) {
        if let Some(c) = self.cells.get_mut(&pos) {
            c.style = CellStyle::default();
        }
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
        #[cfg(target_os = "windows")]
        {
            let base = std::env::var_os("APPDATA")
                .or_else(|| std::env::var_os("LOCALAPPDATA"))
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("USERPROFILE")
                        .map(|h| PathBuf::from(h).join("AppData").join("Roaming"))
                })?;
            return Some(base.join("NotesSheets").join("workbook.json"));
        }
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var_os("HOME")?;
            return Some(
                PathBuf::from(home)
                    .join("Library/Application Support/NotesSheets/workbook.json"),
            );
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            let base = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
            Some(base.join("NotesSheets").join("workbook.json"))
        }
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
