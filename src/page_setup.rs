use serde::{Deserialize, Serialize};

use crate::formula::{CellPos, col_to_letters};
use crate::model::{CondFormatKind, HAlign, Sheet, SummaryKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PageOrientation {
    #[default]
    Portrait,
    Landscape,
}

#[allow(dead_code)]
impl PageOrientation {
    pub fn label(&self) -> &'static str {
        match self {
            PageOrientation::Portrait => "Portrait",
            PageOrientation::Landscape => "Landscape",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PaperSize {
    #[default]
    Letter,
    Legal,
    A4,
    Tabloid,
}

#[allow(dead_code)]
impl PaperSize {
    pub const ALL: &'static [PaperSize] = &[
        PaperSize::Letter,
        PaperSize::Legal,
        PaperSize::A4,
        PaperSize::Tabloid,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            PaperSize::Letter => "Letter",
            PaperSize::Legal => "Legal",
            PaperSize::A4 => "A4",
            PaperSize::Tabloid => "Tabloid",
        }
    }

    pub fn css_size(&self) -> &'static str {
        match self {
            PaperSize::Letter => "letter",
            PaperSize::Legal => "legal",
            PaperSize::A4 => "A4",
            PaperSize::Tabloid => "11in 17in",
        }
    }

    /// Physical (width_pt, height_pt) in Portrait orientation (72 pt = 1 in).
    pub fn portrait_pt(&self) -> (f32, f32) {
        match self {
            PaperSize::Letter => (612.0, 792.0),   // 8.5 × 11 in
            PaperSize::Legal => (612.0, 1008.0),   // 8.5 × 14 in
            PaperSize::A4 => (595.3, 841.9),       // 210 × 297 mm
            PaperSize::Tabloid => (792.0, 1224.0), // 11 × 17 in
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PageMargins {
    Narrow,
    #[default]
    Normal,
    Wide,
}

#[allow(dead_code)]
impl PageMargins {
    pub const ALL: &'static [PageMargins] = &[
        PageMargins::Narrow,
        PageMargins::Normal,
        PageMargins::Wide,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            PageMargins::Narrow => "Narrow",
            PageMargins::Normal => "Normal",
            PageMargins::Wide => "Wide",
        }
    }

    /// (horizontal_pt, vertical_pt) margin on each side.
    pub fn side_pt(&self) -> (f32, f32) {
        match self {
            PageMargins::Narrow => (18.0, 27.0), // 0.25" / 0.375"
            PageMargins::Normal => (46.8, 54.0), // 0.65" / 0.75"
            PageMargins::Wide => (72.0, 72.0),   // 1.0" / 1.0"
        }
    }

    pub fn css_margin(&self) -> &'static str {
        match self {
            PageMargins::Narrow => "0.375in 0.25in",
            PageMargins::Normal => "0.75in 0.65in",
            PageMargins::Wide => "1in 1in",
        }
    }
}

/// Excel-style page scaling mode.
/// - `Percent(p)`: manual scale 10%..=400%
/// - `FitTo { width_pages, height_pages }`:
///   - `Some(1), Some(1)` => Fit Sheet on One Page
///   - `Some(1), None`    => Fit All Columns on One Page (1 × Auto)
///   - `Some(1), Some(x)` => 1 × X pages
///   - `Some(x), Some(y)` => X × Y pages (e.g. X × 7)
///   - `None, Some(1)`    => Fit All Rows on One Page (Auto × 1)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageScaleMode {
    Percent(u16),
    FitTo {
        width_pages: Option<u16>,
        height_pages: Option<u16>,
    },
}

impl Default for PageScaleMode {
    fn default() -> Self {
        PageScaleMode::Percent(100)
    }
}

impl PageScaleMode {
    pub fn short_label(&self) -> String {
        match *self {
            PageScaleMode::Percent(p) => format!("{p}%"),
            PageScaleMode::FitTo {
                width_pages: Some(1),
                height_pages: Some(1),
            } => "1 Page".into(),
            PageScaleMode::FitTo {
                width_pages,
                height_pages,
            } => {
                let w = width_pages
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Auto".into());
                let h = height_pages
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Auto".into());
                format!("{w}×{h}")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSetup {
    #[serde(default)]
    pub orientation: PageOrientation,
    #[serde(default)]
    pub paper: PaperSize,
    #[serde(default)]
    pub margins: PageMargins,
    #[serde(default)]
    pub scale_mode: PageScaleMode,
    #[serde(default = "default_true")]
    pub show_gridlines: bool,
    #[serde(default = "default_true")]
    pub repeat_header_row: bool,
    /// Optional normalized print range `(top_left, bottom_right)`.
    #[serde(default)]
    pub print_area: Option<(CellPos, CellPos)>,
}

fn default_true() -> bool {
    true
}

impl Default for PageSetup {
    fn default() -> Self {
        Self {
            orientation: PageOrientation::Portrait,
            paper: PaperSize::Letter,
            margins: PageMargins::Normal,
            scale_mode: PageScaleMode::Percent(100),
            show_gridlines: true,
            repeat_header_row: true,
            print_area: None,
        }
    }
}

impl PageSetup {
    pub fn print_area_a1(&self) -> Option<String> {
        let (a, b) = self.print_area?;
        if a == b {
            Some(a.a1())
        } else {
            Some(format!("{}:{}", a.a1(), b.a1()))
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct PageLayoutResult {
    /// Effective scale ratio clamped to 0.10..=4.00 (e.g. 0.68 = 68%).
    pub effective_scale: f32,
    pub pages_wide: usize,
    pub pages_tall: usize,
    /// Indices into `visible_cols` where new horizontal pages start (excluding 0).
    pub col_breaks: Vec<usize>,
    /// Indices into `visible_rows` where new vertical pages start (excluding 0).
    pub row_breaks: Vec<usize>,
    /// (start_idx, end_idx_exclusive) per page column slice.
    pub col_slices: Vec<(usize, usize)>,
    /// (start_idx, end_idx_exclusive) per page row slice.
    pub row_slices: Vec<(usize, usize)>,
    pub page_w_pt: f32,
    pub page_h_pt: f32,
    pub margin_x_pt: f32,
    pub margin_y_pt: f32,
    pub printable_w_pt: f32,
    pub printable_h_pt: f32,
}

impl PageLayoutResult {
    pub fn total_pages(&self) -> usize {
        self.pages_wide.max(1) * self.pages_tall.max(1)
    }

    pub fn effective_pct(&self) -> u16 {
        (self.effective_scale * 100.0).round().clamp(10.0, 400.0) as u16
    }
}

/// Computes Excel-compatible page scaling, exact breaks, and slice ranges.
/// Screen CSS pixels map to points at 0.75 pt/px (96 dpi -> 72 pt/in).
pub fn compute_page_layout(
    col_widths_px: &[f32],
    row_count: usize,
    row_h_px: f32,
    setup: &PageSetup,
) -> PageLayoutResult {
    let px_to_pt = 0.75_f32;
    let (base_w, base_h) = setup.paper.portrait_pt();
    let (page_w_pt, page_h_pt) = match setup.orientation {
        PageOrientation::Portrait => (base_w, base_h),
        PageOrientation::Landscape => (base_h, base_w),
    };
    let (margin_x_pt, margin_y_pt) = setup.margins.side_pt();
    let printable_w_pt = (page_w_pt - margin_x_pt * 2.0).max(72.0);
    let printable_h_pt = (page_h_pt - margin_y_pt * 2.0).max(72.0);

    let total_w_pt: f32 = col_widths_px.iter().map(|w| w * px_to_pt).sum::<f32>().max(1.0);
    let eff_rows = row_count.max(1);
    let header_h_pt = if setup.repeat_header_row && eff_rows > 1 {
        row_h_px * px_to_pt
    } else {
        0.0
    };
    let total_h_pt: f32 = (eff_rows as f32 * row_h_px * px_to_pt).max(1.0);

    let effective_scale = match setup.scale_mode {
        PageScaleMode::Percent(pct) => (pct as f32 / 100.0).clamp(0.10, 4.00),
        PageScaleMode::FitTo {
            width_pages,
            height_pages,
        } => {
            let mut s = 1.0_f32;
            if let Some(wp) = width_pages {
                let target_w = printable_w_pt * (wp.max(1) as f32);
                s = s.min(target_w / total_w_pt);
            }
            if let Some(hp) = height_pages {
                let hp_f = hp.max(1) as f32;
                let extra_headers = if setup.repeat_header_row && hp > 1 && eff_rows > 1 {
                    header_h_pt * (hp_f - 1.0)
                } else {
                    0.0
                };
                let target_h = (printable_h_pt * hp_f - extra_headers).max(printable_h_pt * 0.5);
                s = s.min(target_h / total_h_pt);
            }
            // If user requested explicit fit-to larger than 100% (rare), don't upscale unless needed;
            // Excel caps Fit-To at 100% when content already fits.
            s.clamp(0.10, 1.00)
        }
    };

    // Slice columns into pages
    let mut col_slices: Vec<(usize, usize)> = Vec::new();
    let mut col_breaks: Vec<usize> = Vec::new();
    if col_widths_px.is_empty() {
        col_slices.push((0, 0));
    } else {
        let mut start = 0usize;
        let mut acc = 0.0_f32;
        for (i, &w_px) in col_widths_px.iter().enumerate() {
            let w_pt = w_px * px_to_pt * effective_scale;
            if i > start && acc + w_pt > printable_w_pt + 0.5 {
                col_slices.push((start, i));
                col_breaks.push(i);
                start = i;
                acc = w_pt;
            } else {
                acc += w_pt;
            }
        }
        col_slices.push((start, col_widths_px.len()));
    }

    // Slice rows into pages (accounting for repeated header row on pages > 0)
    let row_pt = row_h_px * px_to_pt * effective_scale;
    let scaled_hdr_pt = header_h_pt * effective_scale;
    let mut row_slices: Vec<(usize, usize)> = Vec::new();
    let mut row_breaks: Vec<usize> = Vec::new();
    let mut r_start = 0usize;
    let mut r_acc = 0.0_f32;
    let mut page_idx = 0usize;
    for r in 0..eff_rows {
        let avail = if page_idx > 0 && setup.repeat_header_row {
            (printable_h_pt - scaled_hdr_pt).max(row_pt)
        } else {
            printable_h_pt
        };
        if r > r_start && r_acc + row_pt > avail + 0.5 {
            row_slices.push((r_start, r));
            row_breaks.push(r);
            r_start = r;
            r_acc = row_pt;
            page_idx += 1;
        } else {
            r_acc += row_pt;
        }
    }
    row_slices.push((r_start, eff_rows));

    // When explicit FitTo is active, honor user target upper bounds gracefully if floating rounding created 1 spillover
    let (pages_wide, pages_tall) = (col_slices.len().max(1), row_slices.len().max(1));
    PageLayoutResult {
        effective_scale,
        pages_wide,
        pages_tall,
        col_breaks,
        row_breaks,
        col_slices,
        row_slices,
        page_w_pt,
        page_h_pt,
        margin_x_pt,
        margin_y_pt,
        printable_w_pt,
        printable_h_pt,
    }
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Generates a self-contained printable HTML document honoring PageSetup scaling,
/// paper size, orientation, margins, conditional formatting, and summary footer.
pub fn export_sheet_print_html(
    sheet: &Sheet,
    visible_cols: &[usize],
    visible_rows: &[usize],
    setup: &PageSetup,
    show_summary_footer: bool,
) -> String {
    let col_widths: Vec<f32> = visible_cols.iter().map(|&c| sheet.col_width(c)).collect();
    let total_rows_for_layout = visible_rows.len() + usize::from(show_summary_footer);
    let layout = compute_page_layout(&col_widths, total_rows_for_layout, 27.0, setup);
    let data_rows: Vec<usize> = visible_rows.iter().copied().filter(|&r| r > 0).collect();
    let cond_map = sheet.eval_cond_formats(&data_rows);
    let orient_css = match setup.orientation {
        PageOrientation::Portrait => "portrait",
        PageOrientation::Landscape => "landscape",
    };
    let border_css = if setup.show_gridlines {
        "1px solid #d7dcd8"
    } else {
        "none"
    };
    let scale_pct = layout.effective_scale * 100.0;

    let mut html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<style>
@page {{ size: {paper} {orient}; margin: {margin}; }}
* {{ box-sizing: border-box; }}
body {{ margin: 0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; color: #1f2320; background: #fff; }}
.toolbar {{ padding: 10px 16px; background: #236b42; color: #fff; display: flex; justify-content: space-between; align-items: center; font-size: 13px; }}
.toolbar button {{ background: #fff; color: #236b42; border: none; border-radius: 5px; padding: 6px 12px; font-weight: 600; cursor: pointer; }}
.sheet-page {{ width: {pw:.1}pt; min-height: {ph:.1}pt; padding: {my:.1}pt {mx:.1}pt; margin: 16px auto; background: #fff; box-shadow: 0 2px 10px rgba(0,0,0,0.08); page-break-after: always; break-after: page; overflow: hidden; }}
.sheet-page:last-child {{ page-break-after: auto; break-after: auto; }}
.page-meta {{ display: flex; justify-content: space-between; font-size: 9pt; color: #6b726d; margin-bottom: 6pt; }}
.scaled {{ transform-origin: top left; transform: scale({scale:.4}); width: {inv_w:.2}%; }}
table {{ border-collapse: collapse; table-layout: fixed; }}
th, td {{ border: {border}; padding: 3px 6px; font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; position: relative; }}
th {{ background: #f1f3f1; font-weight: 600; }}
td.num {{ text-align: right; font-variant-numeric: tabular-nums; }}
td.ctr {{ text-align: center; }}
tfoot td {{ background: #edf4ee; font-weight: 600; border-top: 2px solid #236b42; font-variant-numeric: tabular-nums; }}
.bar {{ position: absolute; left: 2px; top: 2px; bottom: 2px; opacity: 0.24; border-radius: 2px; z-index: 0; }}
.val {{ position: relative; z-index: 1; }}
.dot {{ display: inline-block; width: 7px; height: 7px; border-radius: 50%; margin-right: 4px; }}
@media print {{
  body {{ background: #fff; }}
  .toolbar {{ display: none; }}
  .sheet-page {{ margin: 0; padding: 0; box-shadow: none; width: auto; min-height: auto; }}
}}
</style>
</head>
<body>
<div class="toolbar">
  <span><strong>{title}</strong> &middot; {mode} (effective {pct:.0}%) &middot; {wide}&times;{tall} pages ({total} total)</span>
  <button onclick="window.print()">Print / Save PDF</button>
</div>
"#,
        title = html_escape(&sheet.title),
        paper = setup.paper.css_size(),
        orient = orient_css,
        margin = setup.margins.css_margin(),
        pw = layout.page_w_pt,
        ph = layout.page_h_pt,
        mx = layout.margin_x_pt,
        my = layout.margin_y_pt,
        scale = layout.effective_scale,
        inv_w = 100.0 / layout.effective_scale,
        border = border_css,
        mode = html_escape(&setup.scale_mode.short_label()),
        pct = scale_pct,
        wide = layout.pages_wide,
        tall = layout.pages_tall,
        total = layout.total_pages(),
    );

    let total_pages = layout.total_pages();
    let mut page_num = 1usize;
    let header_row = visible_rows.first().copied();

    for &(rs, re) in &layout.row_slices {
        for &(cs, ce) in &layout.col_slices {
            let cols_slice = &visible_cols[cs..ce];
            html.push_str(&format!(
                r#"<div class="sheet-page"><div class="page-meta"><span>{title}</span><span>Page {page_num} of {total_pages} ({scale:.0}%)</span></div><div class="scaled"><table><colgroup>"#,
                title = html_escape(&sheet.title),
                scale = scale_pct,
            ));
            for &c in cols_slice {
                html.push_str(&format!(r#"<col style="width:{:.1}px">"#, sheet.col_width(c)));
            }
            html.push_str("</colgroup>");

            // Repeat header row on subsequent vertical pages
            if setup.repeat_header_row && rs > 0 {
                if let Some(hr) = header_row {
                    html.push_str("<thead><tr>");
                    for &c in cols_slice {
                        let txt = html_escape(&sheet.display_text(CellPos::new(c, hr)));
                        let lbl = if txt.is_empty() { col_to_letters(c) } else { txt };
                        html.push_str(&format!("<th>{lbl}</th>"));
                    }
                    html.push_str("</tr></thead>");
                }
            }

            html.push_str("<tbody>");
            for &r in &visible_rows[rs.min(visible_rows.len())..re.min(visible_rows.len())] {
                html.push_str("<tr>");
                for &c in cols_slice {
                    let pos = CellPos::new(c, r);
                    let st = sheet.get_style(pos);
                    let cond = cond_map.get(&pos).copied().unwrap_or_default();
                    let bg = cond.bg_color.or(st.fill_color);
                    let fg = cond.text_color.or(st.text_color);
                    let align = sheet.effective_align(pos);
                    let cls = match align {
                        HAlign::Right => "num",
                        HAlign::Center => "ctr",
                        _ => "",
                    };
                    let mut css = String::new();
                    if let Some(h) = bg {
                        css.push_str(&format!("background:#{h:06x};"));
                    }
                    if let Some(h) = fg {
                        css.push_str(&format!("color:#{h:06x};"));
                    }
                    if st.bold {
                        css.push_str("font-weight:700;");
                    }
                    if st.italic {
                        css.push_str("font-style:italic;");
                    }
                    let txt = html_escape(&sheet.display_text(pos));
                    let bar_html = if let Some((frac, color)) = cond.data_bar {
                        format!(
                            r#"<span class="bar" style="width:{:.1}%;background:#{color:06x}"></span>"#,
                            (frac * 96.0).clamp(2.0, 96.0)
                        )
                    } else {
                        String::new()
                    };
                    let dot_html = if let Some(color) = cond.icon_color {
                        format!(r#"<span class="dot" style="background:#{color:06x}"></span>"#)
                    } else {
                        String::new()
                    };
                    html.push_str(&format!(
                        r#"<td class="{cls}" style="{css}">{bar_html}<span class="val">{dot_html}{txt}</span></td>"#
                    ));
                }
                html.push_str("</tr>");
            }
            html.push_str("</tbody>");

            if show_summary_footer && re >= visible_rows.len() {
                html.push_str("<tfoot><tr>");
                for &c in cols_slice {
                    let kind = sheet.col_summaries.get(&c).copied().unwrap_or(SummaryKind::None);
                    let txt = html_escape(&sheet.format_summary_cell(c, kind, &data_rows));
                    html.push_str(&format!(r#"<td class="num">{txt}</td>"#));
                }
                html.push_str("</tr></tfoot>");
            }

            html.push_str("</table></div></div>\n");
            page_num += 1;
        }
    }

    html.push_str("</body></html>");
    html
}

#[allow(dead_code)]
pub fn cond_kind_label(kind: &CondFormatKind) -> String {
    match kind {
        CondFormatKind::GreaterThan(v) => format!("> {v}"),
        CondFormatKind::LessThan(v) => format!("< {v}"),
        CondFormatKind::Between(a, b) => format!("{a}..{b}"),
        CondFormatKind::Contains(s) => format!("Contains \"{s}\""),
        CondFormatKind::Duplicates => "Duplicates".into(),
        CondFormatKind::TopN(n) => format!("Top {n}"),
        CondFormatKind::DataBar { .. } => "Data Bar".into(),
        CondFormatKind::ColorScale { .. } => "Color Scale".into(),
        CondFormatKind::IconSet => "Icon Set".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_one_page_scales_down_to_single_page() {
        let cols = vec![140.0; 10]; // 1400 px = 1050 pt (> Letter printable 518.4 pt)
        let setup = PageSetup {
            scale_mode: PageScaleMode::FitTo {
                width_pages: Some(1),
                height_pages: Some(1),
            },
            ..Default::default()
        };
        let layout = compute_page_layout(&cols, 40, 27.0, &setup);
        assert_eq!(layout.pages_wide, 1);
        assert_eq!(layout.pages_tall, 1);
        assert!(layout.effective_scale < 0.6 && layout.effective_scale > 0.4);
    }

    #[test]
    fn fit_one_by_x_and_x_by_seven() {
        let cols = vec![160.0; 8];
        let setup_1x3 = PageSetup {
            scale_mode: PageScaleMode::FitTo {
                width_pages: Some(1),
                height_pages: Some(3),
            },
            ..Default::default()
        };
        let l1 = compute_page_layout(&cols, 120, 27.0, &setup_1x3);
        assert_eq!(l1.pages_wide, 1);
        assert!(l1.pages_tall <= 3);

        let setup_2x7 = PageSetup {
            scale_mode: PageScaleMode::FitTo {
                width_pages: Some(2),
                height_pages: Some(7),
            },
            ..Default::default()
        };
        let l2 = compute_page_layout(&cols, 280, 27.0, &setup_2x7);
        assert!(l2.pages_wide <= 2);
        assert!(l2.pages_tall <= 7);
        assert_eq!(setup_2x7.scale_mode.short_label(), "2×7");
    }

    #[test]
    fn percent_scale_and_landscape_affect_breaks() {
        let cols = vec![120.0; 8]; // 720 pt
        let portrait = PageSetup {
            orientation: PageOrientation::Portrait,
            scale_mode: PageScaleMode::Percent(100),
            ..Default::default()
        };
        let landscape = PageSetup {
            orientation: PageOrientation::Landscape,
            scale_mode: PageScaleMode::Percent(100),
            ..Default::default()
        };
        let lp = compute_page_layout(&cols, 20, 27.0, &portrait);
        let ll = compute_page_layout(&cols, 20, 27.0, &landscape);
        assert!(lp.pages_wide >= 2);
        assert!(ll.pages_wide <= lp.pages_wide);

        let zoomed_out = PageSetup {
            scale_mode: PageScaleMode::Percent(50),
            ..portrait
        };
        let lz = compute_page_layout(&cols, 20, 27.0, &zoomed_out);
        assert_eq!(lz.pages_wide, 1);
        assert_eq!(lz.effective_pct(), 50);
    }

    #[test]
    fn print_area_formats_a1_and_scales_to_selection() {
        let mut setup = PageSetup {
            scale_mode: PageScaleMode::FitTo { width_pages: Some(1), height_pages: Some(1) },
            print_area: Some((CellPos::new(0, 0), CellPos::new(4, 7))),
            ..Default::default()
        };
        assert_eq!(setup.print_area_a1().as_deref(), Some("A1:E8"));
        // 5 columns @ 110px = 412.5pt fits Letter printable 518.4pt at 100%!
        let layout = compute_page_layout(&vec![110.0; 5], 8, 27.0, &setup);
        assert_eq!(layout.pages_wide, 1);
        assert_eq!(layout.pages_tall, 1);
        assert_eq!(layout.effective_pct(), 100);

        setup.print_area = None;
        assert_eq!(setup.print_area_a1(), None);
    }
}
