use crate::model::{CellStyle, HAlign, NumberFormat, Sheet};
use calamine::{Data, Range, Reader, Xlsx, open_workbook_auto};
use std::io::Cursor;
use std::path::Path;

/// Parse an Excel workbook (`.xlsx`, `.xls`, `.xlsm`, `.xlsb`, or `.ods`) from disk
/// into one or more Notes Sheets `Sheet`s.
pub fn parse_excel_file(path: &Path, start_id: u64) -> Result<Vec<Sheet>, String> {
    let base_name = clean_stem(path);
    let mut wb = open_workbook_auto(path)
        .map_err(|e| format!("Could not open Excel file: {e}"))?;
    let names = wb.sheet_names();
    if names.is_empty() {
        return Err(format!("No worksheets found in {base_name}"));
    }

    let single_sheet = names.len() == 1;
    let mut out = Vec::new();
    let mut next_id = start_id;

    for name in names {
        let Ok(range) = wb.worksheet_range(&name) else {
            continue;
        };
        let formulas = wb.worksheet_formula(&name).ok();
        let title = pick_sheet_title(&base_name, &name, single_sheet);
        if let Some(sheet) = build_sheet_from_ranges(next_id, title, &range, formulas.as_ref()) {
            out.push(sheet);
            next_id += 1;
        }
    }

    if out.is_empty() {
        return Err(format!("No data found in {base_name}"));
    }
    Ok(out)
}

/// Parse `.xlsx` bytes directly (used by unit tests and in-memory imports).
#[allow(dead_code)]
pub fn parse_xlsx_bytes(bytes: &[u8], base_name: &str, start_id: u64) -> Result<Vec<Sheet>, String> {
    let mut wb: Xlsx<_> = Xlsx::new(Cursor::new(bytes))
        .map_err(|e| format!("Could not open XLSX data: {e}"))?;
    let names = wb.sheet_names();
    if names.is_empty() {
        return Err(format!("No worksheets found in {base_name}"));
    }

    let single_sheet = names.len() == 1;
    let mut out = Vec::new();
    let mut next_id = start_id;

    for name in names {
        let Ok(range) = wb.worksheet_range(&name) else {
            continue;
        };
        let formulas = wb.worksheet_formula(&name).ok();
        let title = pick_sheet_title(base_name, &name, single_sheet);
        if let Some(sheet) = build_sheet_from_ranges(next_id, title, &range, formulas.as_ref()) {
            out.push(sheet);
            next_id += 1;
        }
    }

    if out.is_empty() {
        return Err(format!("No data found in {base_name}"));
    }
    Ok(out)
}

fn clean_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Imported Sheet".into())
}

fn pick_sheet_title(base_name: &str, sheet_name: &str, single_sheet: bool) -> String {
    let trimmed = sheet_name.trim();
    if single_sheet
        && (trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("Sheet1")
            || trimmed.eq_ignore_ascii_case("Sheet"))
    {
        return base_name.to_string();
    }
    if trimmed.is_empty() {
        base_name.to_string()
    } else if single_sheet {
        format!("{base_name} — {trimmed}")
    } else {
        trimmed.to_string()
    }
}

fn build_sheet_from_ranges(
    id: u64,
    title: String,
    range: &Range<Data>,
    formulas: Option<&Range<String>>,
) -> Option<Sheet> {
    let (r_off, c_off) = range.start().unwrap_or((0, 0));
    let (fr_off, fc_off) = formulas.and_then(|f| f.start()).unwrap_or((0, 0));
    let r_off = r_off as usize;
    let c_off = c_off as usize;
    let fr_off = fr_off as usize;
    let fc_off = fc_off as usize;

    let mut max_row = 0usize;
    let mut max_col = 0usize;
    let mut has_any = false;

    for (r, c, val) in range.used_cells() {
        if !matches!(val, Data::Empty) {
            has_any = true;
            max_row = max_row.max(r + r_off);
            max_col = max_col.max(c + c_off);
        }
    }
    if let Some(f_range) = formulas {
        for (r, c, f) in f_range.used_cells() {
            if !f.trim().is_empty() {
                has_any = true;
                max_row = max_row.max(r + fr_off);
                max_col = max_col.max(c + fc_off);
            }
        }
    }

    if !has_any {
        return None;
    }

    let mut sheet = Sheet::new(id, title, "Just now");
    sheet.col_count = (max_col + 4).max(12);
    sheet.row_count = (max_row + 15).max(35);
    sheet.col_widths = vec![118.0; sheet.col_count];

    let mut col_max_chars = vec![0usize; sheet.col_count];

    // Write data values first
    for (r, c, val) in range.used_cells() {
        let r = r + r_off;
        let c = c + c_off;
        let (raw, style) = match val {
            Data::Empty => continue,
            Data::String(s) => (s.clone(), CellStyle::default()),
            Data::Int(i) => (
                i.to_string(),
                CellStyle {
                    align: HAlign::Right,
                    format: NumberFormat::Automatic,
                    ..CellStyle::default()
                },
            ),
            Data::Float(f) => (
                format_float_clean(*f),
                CellStyle {
                    align: HAlign::Right,
                    format: NumberFormat::Automatic,
                    ..CellStyle::default()
                },
            ),
            Data::Bool(b) => (
                if *b { "TRUE".into() } else { "FALSE".into() },
                CellStyle {
                    align: HAlign::Center,
                    ..CellStyle::default()
                },
            ),
            Data::DateTime(dt) => (
                excel_serial_to_date(dt.as_f64()),
                CellStyle::default(),
            ),
            Data::DateTimeIso(s) | Data::DurationIso(s) => (s.clone(), CellStyle::default()),
            Data::Error(e) => (
                format!("{e:?}"),
                CellStyle {
                    align: HAlign::Center,
                    text_color: Some(0xB42318),
                    ..CellStyle::default()
                },
            ),
        };
        if c < col_max_chars.len() {
            col_max_chars[c] = col_max_chars[c].max(raw.chars().count());
        }
        sheet.set_cell(c, r, raw, style);
    }

    // Overlay formulas so the Notes Sheets formula engine evaluates them live
    if let Some(f_range) = formulas {
        for (r, c, f) in f_range.used_cells() {
            let r = r + fr_off;
            let c = c + fc_off;
            let trimmed = f.trim();
            if trimmed.is_empty() {
                continue;
            }
            let raw = if trimmed.starts_with('=') {
                trimmed.to_string()
            } else {
                format!("={trimmed}")
            };
            let existing_style = sheet
                .cells
                .get(&crate::formula::CellPos::new(c, r))
                .map(|cell| cell.style)
                .unwrap_or(CellStyle {
                    align: HAlign::Right,
                    format: NumberFormat::Automatic,
                    ..CellStyle::default()
                });
            sheet.set_cell(c, r, raw, existing_style);
        }
    }

    // Heuristic: style row 0 as a header row when it has >= 2 text cells
    let header_text_count = (0..=max_col)
        .filter(|&c| {
            sheet
                .cells
                .get(&crate::formula::CellPos::new(c, 0))
                .is_some_and(|cell| {
                    let t = cell.raw.trim();
                    !t.is_empty() && !t.starts_with('=') && t.parse::<f64>().is_err()
                })
        })
        .count();
    if header_text_count >= 2 && max_row >= 1 {
        for c in 0..=max_col {
            if let Some(cell) = sheet.cells.get_mut(&crate::formula::CellPos::new(c, 0)) {
                cell.style.bold = true;
                if cell.style.fill_color.is_none() {
                    cell.style.fill_color = Some(0xF1F3F1);
                }
            }
        }
    }

    sheet.recalc();

    // Refine column widths using evaluated display text
    for c in 0..=max_col {
        let mut max_len = col_max_chars.get(c).copied().unwrap_or(0);
        for r in 0..=max_row.min(50) {
            let disp = sheet.display_text(crate::formula::CellPos::new(c, r));
            max_len = max_len.max(disp.chars().count());
        }
        if max_len > 0 {
            let w = (max_len as f32 * 7.6 + 26.0).clamp(80.0, 240.0);
            if c < sheet.col_widths.len() {
                sheet.col_widths[c] = w;
            }
        }
    }

    Some(sheet)
}

fn format_float_clean(f: f64) -> String {
    if !f.is_finite() {
        return String::new();
    }
    if (f - f.round()).abs() < 1e-12 && f.abs() < 1e15 {
        format!("{}", f.round() as i64)
    } else {
        let s = format!("{f:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Convert an Excel 1900-system serial date number into `YYYY-MM-DD`.
pub fn excel_serial_to_date(serial: f64) -> String {
    if !serial.is_finite() || serial < 0.0 {
        return String::new();
    }
    // Excel's 1900 epoch with the Lotus 1-2-3 leap-year bug (day 60 = 1900-02-29)
    // Day 0 is 1899-12-30 in the proleptic Gregorian calendar for serials >= 61.
    let days = serial.floor() as i64;
    let adj_days = if days >= 60 { days } else { days + 1 };
    let (y, m, d) = days_from_epoch_1899_12_30(adj_days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Howard Hinnant's civil-from-days algorithm shifted to epoch 1899-12-30.
fn days_from_epoch_1899_12_30(excel_days: i64) -> (i64, u32, u32) {
    // 1899-12-30 is -25569 days from 1970-01-01
    let z = excel_days - 25569 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula::CellPos;
    use std::io::Write;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    fn build_minimal_xlsx() -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default();

            zw.start_file("[Content_Types].xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>
</Types>"#,
            )
            .unwrap();

            zw.start_file("_rels/.rels", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
            )
            .unwrap();

            zw.start_file("xl/_rels/workbook.xml.rels", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>
</Relationships>"#,
            )
            .unwrap();

            zw.start_file("xl/workbook.xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Sheet1" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
            )
            .unwrap();

            zw.start_file("xl/sharedStrings.xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="4" uniqueCount="4">
  <si><t>Item</t></si>
  <si><t>Amount</t></si>
  <si><t>Rent</t></si>
  <si><t>Total</t></si>
</sst>"#,
            )
            .unwrap();

            zw.start_file("xl/worksheets/sheet1.xml", opts).unwrap();
            zw.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
    <row r="1">
      <c r="A1" t="s"><v>0</v></c>
      <c r="B1" t="s"><v>1</v></c>
    </row>
    <row r="2">
      <c r="A2" t="s"><v>2</v></c>
      <c r="B2"><v>1850</v></c>
    </row>
    <row r="3">
      <c r="A3" t="s"><v>3</v></c>
      <c r="B3"><f>SUM(B2:B2)</f><v>1850</v></c>
    </row>
  </sheetData>
</worksheet>"#,
            )
            .unwrap();

            zw.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn parses_xlsx_values_and_formulas() {
        let bytes = build_minimal_xlsx();
        let sheets = parse_xlsx_bytes(&bytes, "Budget", 10).expect("should parse minimal xlsx");
        assert_eq!(sheets.len(), 1);
        let s = &sheets[0];
        assert_eq!(s.title, "Budget");
        assert_eq!(s.display_text(CellPos::new(0, 0)), "Item");
        assert!(s.get_style(CellPos::new(0, 0)).bold);
        assert_eq!(s.display_text(CellPos::new(0, 1)), "Rent");
        assert_eq!(s.display_text(CellPos::new(1, 1)), "1850");
        assert_eq!(s.get_raw(CellPos::new(1, 2)), "=SUM(B2:B2)");
        assert_eq!(s.display_text(CellPos::new(1, 2)), "1850");
    }

    #[test]
    fn converts_excel_serial_dates() {
        assert_eq!(excel_serial_to_date(46022.0), "2025-12-31");
        assert_eq!(excel_serial_to_date(44927.0), "2023-01-01");
    }
}
