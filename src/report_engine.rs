//! Crystal Reports 2020/2025 parity engine:
//! - Phase 1: Multi-level nested groups & stateful Running Totals
//! - Phase 2: Cross-Tab matrix computation & Vector PDF 1.4 Report Exporter (rules, tables, bars, vector barcodes)
//! - Phase 3: Embedded Subreport row filtering & UDM-backed SQL Join builder

use crate::formula::CellPos;
use crate::model::Sheet;
use crate::report::{
    BandKind, GroupSpec, JoinType, ReportAgg, ReportControlKind, ReportDef, ReportJoin,
    RunningTotalDef, RunningTotalReset,
};
use crate::udm::UdmDiagram;
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Phase 1: Multi-level nested grouping & Running Totals
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct GroupNode {
    pub col: usize,
    pub key: String,
    pub rows: Vec<usize>,
    pub children: Vec<GroupNode>,
}

/// Groups `rows` recursively by `groups` (GH1, GH2, …) with per-level sort direction.
pub fn build_nested_groups(sheet: &Sheet, rows: &[usize], groups: &[GroupSpec]) -> Vec<GroupNode> {
    let Some((first, rest)) = groups.split_first() else {
        return Vec::new();
    };
    let mut buckets: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for &r in rows {
        let key = sheet.display_text(CellPos::new(first.col, r)).trim().to_string();
        let key = if key.is_empty() { "(Blank)".to_string() } else { key };
        buckets.entry(key).or_default().push(r);
    }
    let mut nodes: Vec<GroupNode> = buckets
        .into_iter()
        .map(|(key, group_rows)| {
            let children = build_nested_groups(sheet, &group_rows, rest);
            GroupNode {
                col: first.col,
                key,
                rows: group_rows,
                children,
            }
        })
        .collect();
    if first.descending {
        nodes.reverse();
    }
    nodes
}

/// Computes cumulative running total values for each row in `rows`.
pub fn eval_running_totals(sheet: &Sheet, rows: &[usize], rt: &RunningTotalDef) -> Vec<f64> {
    let mut out = Vec::with_capacity(rows.len());
    let mut acc = 0.0f64;
    let mut count = 0usize;
    let mut last_group: Option<String> = None;
    for (idx, &r) in rows.iter().enumerate() {
        let should_reset = match rt.reset {
            RunningTotalReset::Never => false,
            RunningTotalReset::OnPage => idx > 0 && idx % 30 == 0,
            RunningTotalReset::OnGroup(gcol) => {
                let gval = sheet.display_text(CellPos::new(gcol, r));
                let changed = last_group.as_deref() != Some(gval.as_str());
                last_group = Some(gval);
                idx > 0 && changed
            }
        };
        if should_reset {
            acc = 0.0;
            count = 0;
        }
        let raw = sheet.display_text(CellPos::new(rt.col, r));
        let cleaned = raw.replace([',', '$'], "");
        let num = cleaned.trim().parse::<f64>().unwrap_or(0.0);
        count += 1;
        match rt.agg {
            ReportAgg::Count => out.push(count as f64),
            ReportAgg::Avg => {
                acc += num;
                out.push(acc / count as f64);
            }
            ReportAgg::Min => {
                acc = if count == 1 { num } else { acc.min(num) };
                out.push(acc);
            }
            ReportAgg::Max => {
                acc = if count == 1 { num } else { acc.max(num) };
                out.push(acc);
            }
            ReportAgg::Sum => {
                acc += num;
                out.push(acc);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Phase 2: Cross-Tab matrix computation
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct CrossTabResult {
    pub row_labels: Vec<String>,
    pub col_labels: Vec<String>,
    pub matrix: Vec<Vec<f64>>,
    pub row_totals: Vec<f64>,
    pub col_totals: Vec<f64>,
    pub grand_total: f64,
}

pub fn compute_crosstab(
    sheet: &Sheet,
    rows: &[usize],
    row_col: usize,
    col_col: usize,
    value_col: usize,
    agg: ReportAgg,
) -> CrossTabResult {
    let mut r_set: Vec<String> = Vec::new();
    let mut c_set: Vec<String> = Vec::new();
    let mut buckets: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();

    for &r in rows {
        let rk = sheet.display_text(CellPos::new(row_col, r)).trim().to_string();
        let ck = sheet.display_text(CellPos::new(col_col, r)).trim().to_string();
        let rk = if rk.is_empty() { "(Blank)".into() } else { rk };
        let ck = if ck.is_empty() { "(Blank)".into() } else { ck };
        if !r_set.contains(&rk) {
            r_set.push(rk.clone());
        }
        if !c_set.contains(&ck) {
            c_set.push(ck.clone());
        }
        let raw = sheet.display_text(CellPos::new(value_col, r)).replace([',', '$'], "");
        let v = raw.trim().parse::<f64>().unwrap_or(0.0);
        buckets.entry((rk, ck)).or_default().push(v);
    }

    r_set.sort();
    c_set.sort();

    let mut matrix = vec![vec![0.0; c_set.len()]; r_set.len()];
    let mut row_totals = vec![0.0; r_set.len()];
    let mut col_totals = vec![0.0; c_set.len()];
    let mut grand_total = 0.0;

    for (ri, rk) in r_set.iter().enumerate() {
        for (ci, ck) in c_set.iter().enumerate() {
            if let Some(vals) = buckets.get(&(rk.clone(), ck.clone())) {
                let v = match agg {
                    ReportAgg::Count => vals.len() as f64,
                    ReportAgg::Avg => vals.iter().sum::<f64>() / vals.len().max(1) as f64,
                    ReportAgg::Min => vals.iter().copied().fold(f64::INFINITY, f64::min),
                    ReportAgg::Max => vals.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                    ReportAgg::Sum => vals.iter().sum::<f64>(),
                };
                matrix[ri][ci] = v;
                row_totals[ri] += v;
                col_totals[ci] += v;
                grand_total += v;
            }
        }
    }

    CrossTabResult {
        row_labels: r_set,
        col_labels: c_set,
        matrix,
        row_totals,
        col_totals,
        grand_total,
    }
}

// ---------------------------------------------------------------------------
// Phase 3: Embedded Subreports & UDM-backed SQL Join Builder
// ---------------------------------------------------------------------------

/// Filters child sheet rows whose `link_child_col` matches `parent_key`.
pub fn filter_subreport_rows(child: &Sheet, link_child_col: usize, parent_key: &str) -> Vec<usize> {
    let target = parent_key.trim().to_lowercase();
    (1..child.row_count)
        .filter(|&r| {
            child
                .display_text(CellPos::new(link_child_col, r))
                .trim()
                .to_lowercase()
                == target
        })
        .collect()
}

/// Converts foreign-key relations discovered by the UDM scanner into SQL JOIN definitions.
pub fn suggest_joins_from_udm(udm: &UdmDiagram) -> Vec<ReportJoin> {
    udm.relations
        .iter()
        .map(|rel| ReportJoin {
            left_table: rel.from_table.clone(),
            left_col: rel.from_col.clone(),
            right_table: rel.to_table.clone(),
            right_col: rel.to_col.clone(),
            join_type: JoinType::Left,
        })
        .collect()
}

/// Generates a `SELECT ... FROM ... JOIN ...` query from a base table and `ReportJoin` list.
pub fn build_joined_sql(base_table: &str, joins: &[ReportJoin]) -> String {
    let mut sql = format!("SELECT * FROM {base_table}");
    for j in joins {
        sql.push(' ');
        sql.push_str(&j.to_sql_clause());
    }
    sql
}

// ---------------------------------------------------------------------------
// Phase 2: Vector PDF 1.4 Report Exporter (bands, rules, tables, vector barcodes)
// ---------------------------------------------------------------------------

fn pdf_escape(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '\\' => Some("\\\\".to_string()),
            '(' => Some("\\(".to_string()),
            ')' => Some("\\)".to_string()),
            ' '..='~' => Some(c.to_string()),
            _ => Some(" ".to_string()),
        })
        .collect()
}

fn hex_to_pdf_rgb(hex: u32) -> (f32, f32, f32) {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    (r, g, b)
}

/// Renders a Crystal-style multi-page vector PDF 1.4 report with header band,
/// accent rule, vector 1D/2D barcodes, Cross-Tab matrices, repeating table headers,
/// alternating detail rows, and `Page X of Y` footers.
pub fn render_vector_report_pdf(report: &ReportDef, sheet: &Sheet, rows: &[usize]) -> Vec<u8> {
    let (ar, ag, ab) = hex_to_pdf_rgb(report.accent_color);
    let mut pages_streams: Vec<String> = Vec::new();
    let mut stream = String::new();
    let mut y = 742.0f32;

    let max_cols = sheet.col_count.min(6).max(1);
    let col_w = 540.0 / max_cols as f32;

    let push_table_header = |buf: &mut String, cur_y: &mut f32| {
        buf.push_str(&format!("0.92 0.95 0.93 rg\n36 {:.1} 540 18 re f\n", *cur_y - 4.0));
        for c in 0..max_cols {
            let htxt = sheet.display_text(CellPos::new(c, 0));
            buf.push_str(&format!(
                "BT /F1 8.5 Tf 0.1 0.18 0.14 rg {:.1} {:.1} Td ({}) Tj ET\n",
                40.0 + c as f32 * col_w,
                *cur_y + 2.0,
                pdf_escape(&htxt)
            ));
        }
        *cur_y -= 20.0;
    };

    // Accent header bar on page 1
    stream.push_str(&format!("{ar:.3} {ag:.3} {ab:.3} rg\n36 {y:.1} 540 30 re f\n"));
    stream.push_str(&format!(
        "BT /F1 14 Tf 1 1 1 rg 46 {:.1} Td ({}) Tj ET\n",
        y + 9.0,
        pdf_escape(&report.title)
    ));
    y -= 20.0;

    if !report.subtitle.is_empty() {
        stream.push_str(&format!(
            "BT /F1 9 Tf 0.35 0.4 0.38 rg 36 {:.1} Td ({}) Tj ET\n",
            y,
            pdf_escape(&report.subtitle)
        ));
        y -= 16.0;
    }

    stream.push_str(&format!("{ar:.3} {ag:.3} {ab:.3} RG 0.8 w 36 {y:.1} m 576 {y:.1} l S\n"));
    y -= 16.0;

    // ReportHeader barcodes & Cross-Tab matrices
    if let Some(rh) = report.bands.iter().find(|b| b.kind == BandKind::ReportHeader) {
        let mut bx = 36.0f32;
        for ctrl in &rh.controls {
            if let ReportControlKind::Barcode { kind, value, label } = &ctrl.kind {
                stream.push_str(&format!(
                    "BT /F1 7.5 Tf 0.25 0.3 0.28 rg {bx:.1} {:.1} Td ({}) Tj ET\n",
                    y,
                    pdf_escape(&format!("{label} ({})", kind.short_label()))
                ));
                let by = y - 28.0;
                if let Ok(mods) = match kind {
                    crate::barcode::BarcodeKind::Code39 => crate::barcode::encode_code39(value),
                    crate::barcode::BarcodeKind::Code128 => crate::barcode::encode_code128(value),
                    _ => Err("2D".into()),
                } {
                    let mw = (110.0 / mods.len().max(1) as f32).clamp(0.6, 2.0);
                    stream.push_str("0 0 0 rg\n");
                    for (i, &on) in mods.iter().enumerate() {
                        if on {
                            stream.push_str(&format!("{:.2} {:.1} {:.2} 22 re f\n", bx + i as f32 * mw, by, mw));
                        }
                    }
                } else {
                    let mat_opt = match kind {
                        crate::barcode::BarcodeKind::QrCode => crate::barcode::encode_qr(value).ok(),
                        crate::barcode::BarcodeKind::DataMatrix => crate::barcode::encode_datamatrix(value).ok(),
                        crate::barcode::BarcodeKind::Pdf417 => crate::barcode::encode_pdf417(value).ok(),
                        crate::barcode::BarcodeKind::Aztec => crate::barcode::encode_aztec(value).ok(),
                        _ => None,
                    };
                    if let Some(mat) = mat_opt {
                        let cell = (26.0f32 / mat.len().max(1) as f32).clamp(0.6, 2.0);
                        stream.push_str("0 0 0 rg\n");
                        for (ri, r) in mat.iter().enumerate() {
                            for (ci, &on) in r.iter().enumerate() {
                                if on {
                                    stream.push_str(&format!(
                                        "{:.2} {:.2} {:.2} {:.2} re f\n",
                                        bx + ci as f32 * cell,
                                        by + (mat.len() - 1 - ri) as f32 * cell,
                                        cell,
                                        cell
                                    ));
                                }
                            }
                        }
                    }
                }
                bx += 132.0;
                if bx > 460.0 {
                    bx = 36.0;
                    y -= 44.0;
                }
            }
        }
        if bx > 36.0 {
            y -= 44.0;
        }

        // Vector Cross-Tab tables
        for ctrl in &rh.controls {
            if let ReportControlKind::CrossTab { title, row_col, col_col, value_col, agg } = &ctrl.kind {
                let ct = compute_crosstab(sheet, rows, *row_col, *col_col, *value_col, *agg);
                let ncols = (ct.col_labels.len().min(5) + 2).max(2);
                let cw = 540.0 / ncols as f32;
                stream.push_str(&format!(
                    "BT /F1 8.5 Tf {ar:.3} {ag:.3} {ab:.3} rg 36 {y:.1} Td (Cross-Tab: {}) Tj ET\n",
                    pdf_escape(title)
                ));
                y -= 14.0;
                stream.push_str(&format!("{ar:.3} {ag:.3} {ab:.3} rg\n36 {:.1} 540 15 re f\n", y - 3.0));
                for (ci, cl) in ct.col_labels.iter().take(5).enumerate() {
                    stream.push_str(&format!(
                        "BT /F1 7.5 Tf 1 1 1 rg {:.1} {:.1} Td ({}) Tj ET\n",
                        40.0 + (ci + 1) as f32 * cw,
                        y + 1.0,
                        pdf_escape(cl)
                    ));
                }
                stream.push_str(&format!(
                    "BT /F1 7.5 Tf 1 1 1 rg {:.1} {:.1} Td (Total) Tj ET\n",
                    40.0 + (ncols - 1) as f32 * cw,
                    y + 1.0
                ));
                y -= 16.0;
                for (ri, rl) in ct.row_labels.iter().take(10).enumerate() {
                    stream.push_str(&format!(
                        "BT /F1 7.5 Tf 0.15 0.18 0.16 rg 40 {:.1} Td ({}) Tj ET\n",
                        y,
                        pdf_escape(rl)
                    ));
                    for ci in 0..ct.col_labels.len().min(5) {
                        stream.push_str(&format!(
                            "BT /F1 7.5 Tf 0.25 0.3 0.28 rg {:.1} {:.1} Td ({:.1}) Tj ET\n",
                            40.0 + (ci + 1) as f32 * cw,
                            y,
                            ct.matrix[ri][ci]
                        ));
                    }
                    stream.push_str(&format!(
                        "BT /F1 7.5 Tf {ar:.3} {ag:.3} {ab:.3} rg {:.1} {:.1} Td ({:.1}) Tj ET\n",
                        40.0 + (ncols - 1) as f32 * cw,
                        y,
                        ct.row_totals[ri]
                    ));
                    y -= 13.0;
                }
                stream.push_str(&format!(
                    "BT /F1 8 Tf {ar:.3} {ag:.3} {ab:.3} rg 40 {y:.1} Td (Grand Total: {:.2}) Tj ET\n",
                    ct.grand_total
                ));
                y -= 18.0;
            }
        }
    }

    push_table_header(&mut stream, &mut y);

    // Multi-page detail loop with repeating headers
    for (idx, &r) in rows.iter().enumerate() {
        if y < 56.0 {
            pages_streams.push(std::mem::take(&mut stream));
            y = 742.0;
            push_table_header(&mut stream, &mut y);
        }
        if idx % 2 == 1 {
            stream.push_str(&format!("0.97 0.98 0.97 rg\n36 {:.1} 540 15 re f\n", y - 3.0));
        }
        for c in 0..max_cols {
            let txt = sheet.display_text(CellPos::new(c, r));
            let clipped: String = txt.chars().take(18).collect();
            stream.push_str(&format!(
                "BT /F1 8 Tf 0.15 0.18 0.16 rg {:.1} {:.1} Td ({}) Tj ET\n",
                40.0 + c as f32 * col_w,
                y + 1.0,
                pdf_escape(&clipped)
            ));
        }
        y -= 15.0;
    }
    pages_streams.push(stream);

    // Build multi-page PDF 1.4 objects
    let page_count = pages_streams.len();
    let mut objs: Vec<String> = Vec::new();
    let kids: Vec<String> = (0..page_count).map(|i| format!("{} 0 R", 4 + i * 2)).collect();
    objs.push("1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n".to_string());
    objs.push(format!(
        "2 0 obj << /Type /Pages /Kids [{}] /Count {} >> endobj\n",
        kids.join(" "),
        page_count
    ));
    objs.push("3 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n".to_string());

    for (i, mut pstream) in pages_streams.into_iter().enumerate() {
        let page_obj = 4 + i * 2;
        let content_obj = page_obj + 1;
        pstream.push_str(&format!(
            "BT /F1 7.5 Tf 0.45 0.5 0.48 rg 36 28 Td (Omabinder Vector Report  |  Page {} of {}  |  {} rows) Tj ET\n",
            i + 1,
            page_count,
            rows.len()
        ));
        objs.push(format!(
            "{page_obj} 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {content_obj} 0 R >> endobj\n"
        ));
        objs.push(format!(
            "{content_obj} 0 obj << /Length {} >> stream\n{}endstream endobj\n",
            pstream.len(),
            pstream
        ));
    }

    let mut pdf = Vec::from("%PDF-1.4\n".as_bytes());
    let mut offsets = vec![0usize];
    for obj in &objs {
        offsets.push(pdf.len());
        pdf.extend_from_slice(obj.as_bytes());
    }
    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in &offsets[1..] {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer << /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{create_report_from_template, ReportTemplateKind};

    #[test]
    fn nested_groups_running_totals_and_crosstab_work() {
        let mut s = Sheet::new(1, "Sales", "Now");
        s.set_raw(CellPos::new(0, 0), "Region".into());
        s.set_raw(CellPos::new(1, 0), "Category".into());
        s.set_raw(CellPos::new(2, 0), "Amount".into());
        let data = [
            ("North", "Books", "10"),
            ("North", "Tech", "30"),
            ("South", "Books", "20"),
        ];
        for (i, (r, c, a)) in data.iter().enumerate() {
            s.set_raw(CellPos::new(0, i + 1), (*r).into());
            s.set_raw(CellPos::new(1, i + 1), (*c).into());
            s.set_raw(CellPos::new(2, i + 1), (*a).into());
        }
        s.recalc();
        let rows = vec![1, 2, 3];

        let groups = build_nested_groups(
            &s,
            &rows,
            &[
                GroupSpec { col: 0, descending: false, new_page_before: false, keep_together: true },
                GroupSpec { col: 1, descending: false, new_page_before: false, keep_together: false },
            ],
        );
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].children.len(), 2);

        let rt = RunningTotalDef {
            id: 1,
            name: "RT".into(),
            col: 2,
            agg: ReportAgg::Sum,
            reset: RunningTotalReset::OnGroup(0),
        };
        assert_eq!(eval_running_totals(&s, &rows, &rt), vec![10.0, 40.0, 20.0]);

        let ct = compute_crosstab(&s, &rows, 0, 1, 2, ReportAgg::Sum);
        assert_eq!(ct.grand_total, 60.0);
        assert_eq!(ct.row_totals, vec![40.0, 20.0]);

        let sub = filter_subreport_rows(&s, 0, "North");
        assert_eq!(sub, vec![1, 2]);

        let rep = create_report_from_template(1, ReportTemplateKind::IncomeStatement, &s);
        let pdf = render_vector_report_pdf(&rep, &s, &rows);
        assert!(pdf.starts_with(b"%PDF-1.4"));
    }

    #[test]
    fn builds_sql_joins_from_udm() {
        let sql = build_joined_sql(
            "orders",
            &[ReportJoin {
                left_table: "orders".into(),
                left_col: "customer_id".into(),
                right_table: "customers".into(),
                right_col: "id".into(),
                join_type: JoinType::Left,
            }],
        );
        assert_eq!(sql, r#"SELECT * FROM orders LEFT JOIN "customers" ON "orders"."customer_id" = "customers"."id""#);
    }
}
