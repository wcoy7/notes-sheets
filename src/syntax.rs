use rune::{Color, Span};

use crate::formula::{CellPos, col_to_letters, format_plain_number};
use crate::model::Sheet;

struct Palette {
    keyword: Color,
    func: Color,
    string: Color,
    number: Color,
    field: Color,
    comment: Color,
    op: Color,
}

impl Palette {
    fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                keyword: Color::srgb(0x60A5FA), // sky blue
                func: Color::srgb(0xC084FC),    // lavender
                string: Color::srgb(0x4ADE80),  // mint green
                number: Color::srgb(0xFBBF24),  // warm amber
                field: Color::srgb(0x2DD4BF),   // bright teal
                comment: Color::srgb(0x7F8A82), // muted gray
                op: Color::srgb(0xCBD5E1),      // soft slate
            }
        } else {
            Self {
                keyword: Color::srgb(0x1D4ED8), // royal blue
                func: Color::srgb(0x7C3AED),    // vivid purple
                string: Color::srgb(0x15803D),  // emerald green
                number: Color::srgb(0xB45309),  // rich amber
                field: Color::srgb(0x0F766E),   // deep teal
                comment: Color::srgb(0x6B726D), // muted gray
                op: Color::srgb(0x475569),      // slate
            }
        }
    }
}

const SQL_KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "GROUP", "BY", "ORDER", "ASC", "DESC", "HAVING", "LIMIT",
    "OFFSET", "AS", "AND", "OR", "NOT", "IN", "LIKE", "BETWEEN", "IS", "NULL", "CASE", "WHEN",
    "THEN", "ELSE", "END", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "FULL", "CROSS", "ON",
    "DISTINCT", "UNION", "ALL", "TRUE", "FALSE", "TOP", "INSERT", "INTO", "VALUES", "UPDATE",
    "SET", "DELETE", "WITH",
];

const SQL_FUNCS: &[&str] = &[
    "SUM", "AVG", "COUNT", "MIN", "MAX", "COALESCE", "IFNULL", "NULLIF", "UPPER", "LOWER",
    "TRIM", "LEN", "LENGTH", "ROUND", "ABS", "IF", "IIF", "TEXT", "TOTEXT", "SUBSTR",
    "SUBSTRING", "DATE", "TODAY", "NOW", "CONCAT", "CAST", "ISNULL",
];

const CRYSTAL_KEYWORDS: &[&str] = &[
    "IF", "THEN", "ELSE", "AND", "OR", "NOT", "TRUE", "FALSE", "WHILE", "DO", "SELECT", "CASE",
    "DEFAULT", "LOCAL", "GLOBAL", "SHARED", "VAR",
];

/// Returns live Rune `Span` color highlights for raw SQL text.
pub fn sql_spans(src: &str, dark: bool) -> Vec<Span> {
    let pal = Palette::for_theme(dark);
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut out = Vec::new();

    while i < len {
        let b = bytes[i];

        // Line comment: -- ... or // ...
        if (b == b'-' && i + 1 < len && bytes[i + 1] == b'-')
            || (b == b'/' && i + 1 < len && bytes[i + 1] == b'/')
        {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(Span::new(start, i).color(pal.comment).italic());
            continue;
        }

        // Block comment: /* ... */
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            out.push(Span::new(start, i).color(pal.comment).italic());
            continue;
        }

        // Single-quoted string literal
        if b == b'\'' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\'' {
                    i += 1;
                    if i < len && bytes[i] == b'\'' {
                        i += 1;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
            out.push(Span::new(start, i).color(pal.string));
            continue;
        }

        // Double-quoted identifier / table / string
        if b == b'"' {
            let start = i;
            i += 1;
            while i < len && bytes[i] != b'"' {
                i += 1;
            }
            i = (i + 1).min(len);
            out.push(Span::new(start, i).color(pal.field));
            continue;
        }

        // Crystal/bracketed field reference: {Field} or [Column]
        if b == b'{' || b == b'[' {
            let close = if b == b'{' { b'}' } else { b']' };
            let start = i;
            i += 1;
            while i < len && bytes[i] != close {
                i += 1;
            }
            i = (i + 1).min(len);
            out.push(Span::new(start, i).color(pal.field).bold());
            continue;
        }

        // Numeric literal
        if b.is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            out.push(Span::new(start, i).color(pal.number));
            continue;
        }

        // Word: keyword, function, or identifier
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i].to_ascii_uppercase();
            if SQL_KEYWORDS.contains(&word.as_str()) {
                out.push(Span::new(start, i).color(pal.keyword).bold());
            } else if SQL_FUNCS.contains(&word.as_str()) {
                out.push(Span::new(start, i).color(pal.func).bold());
            } else {
                // Highlight unknown identifiers followed by '(' as functions
                let mut j = i;
                while j < len && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < len && bytes[j] == b'(' {
                    out.push(Span::new(start, i).color(pal.func));
                }
            }
            continue;
        }

        // Operators
        if matches!(
            b,
            b'=' | b'<' | b'>' | b'!' | b'+' | b'-' | b'*' | b'/' | b',' | b';' | b'(' | b')'
        ) {
            out.push(Span::new(i, i + 1).color(pal.op));
        }

        // Advance cleanly by UTF-8 char length
        let ch_len = src[i..].chars().next().map(char::len_utf8).unwrap_or(1);
        i += ch_len;
    }

    out
}

/// Returns live syntax highlights for Excel/Notes Sheets formulas (when starting with `=`).
pub fn formula_bar_spans(src: &str, dark: bool) -> Vec<Span> {
    if !src.trim_start().starts_with('=') {
        return Vec::new();
    }
    formula_expr_spans(src, dark)
}

/// Returns live syntax highlights for Crystal or Excel formula expressions unconditionally.
pub fn formula_expr_spans(src: &str, dark: bool) -> Vec<Span> {
    let pal = Palette::for_theme(dark);
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut out = Vec::new();

    while i < len {
        let b = bytes[i];

        // // comment
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let start = i;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(Span::new(start, i).color(pal.comment).italic());
            continue;
        }

        // String literal "..."
        if b == b'"' {
            let start = i;
            i += 1;
            while i < len && bytes[i] != b'"' {
                i += 1;
            }
            i = (i + 1).min(len);
            out.push(Span::new(start, i).color(pal.string));
            continue;
        }

        // Crystal field {Name}
        if b == b'{' {
            let start = i;
            i += 1;
            while i < len && bytes[i] != b'}' {
                i += 1;
            }
            i = (i + 1).min(len);
            out.push(Span::new(start, i).color(pal.field).bold());
            continue;
        }

        // Number
        if b.is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            out.push(Span::new(start, i).color(pal.number));
            continue;
        }

        // Identifier / function / cell ref / Crystal keyword
        if b.is_ascii_alphabetic() || b == b'$' || b == b'_' {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$' || bytes[i] == b':')
            {
                i += 1;
            }
            let raw_tok = &src[start..i];
            let upper = raw_tok.to_ascii_uppercase();
            let mut j = i;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < len && bytes[j] == b'(' {
                out.push(Span::new(start, i).color(pal.func).bold());
            } else if CRYSTAL_KEYWORDS.contains(&upper.as_str()) {
                out.push(Span::new(start, i).color(pal.keyword).bold());
            } else if looks_like_cell_ref(raw_tok) {
                out.push(Span::new(start, i).color(pal.keyword));
            }
            continue;
        }

        if matches!(
            b,
            b'=' | b'<' | b'>' | b'+' | b'-' | b'*' | b'/' | b'^' | b'&' | b',' | b';' | b'(' | b')'
        ) {
            out.push(Span::new(i, i + 1).color(pal.op));
        }

        let ch_len = src[i..].chars().next().map(char::len_utf8).unwrap_or(1);
        i += ch_len;
    }

    out
}

fn looks_like_cell_ref(tok: &str) -> bool {
    let check_single = |part: &str| {
        let p = part.trim_start_matches('$');
        let letters_end = p.bytes().take_while(|b| b.is_ascii_alphabetic()).count();
        if letters_end == 0 || letters_end > 3 {
            return false;
        }
        let rest = p[letters_end..].trim_start_matches('$');
        !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())
    };
    if let Some((a, b)) = tok.split_once(':') {
        check_single(a) && check_single(b)
    } else {
        check_single(tok)
    }
}

// ── Lightweight In-Memory SQL Query Evaluator over Active Sheet ──────────────

#[derive(Clone, Debug, Default)]
pub struct SqlResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub message: String,
    pub error: Option<String>,
}

pub fn default_sql_for_sheet(sheet: &Sheet) -> String {
    let cols: Vec<String> = (0..sheet.col_count)
        .filter(|&c| sheet.col_has_any_data(c))
        .take(6)
        .map(|c| {
            let h = sheet.display_text(CellPos::new(c, 0)).trim().to_string();
            if h.is_empty() { col_to_letters(c) } else { h }
        })
        .collect();
    let sel = if cols.is_empty() { "*".into() } else { cols.join(", ") };
    let num_col = cols.get(1).cloned().unwrap_or_else(|| "B".into());
    format!(
        "-- Query active sheet live\nSELECT {sel}\nFROM \"{}\"\nWHERE {num_col} > 0\nORDER BY {num_col} DESC\nLIMIT 25",
        sheet.title
    )
}

pub fn execute_sql_query(sql: &str, sheet: &Sheet) -> SqlResult {
    // Strip -- and // comments
    let cleaned: String = sql
        .lines()
        .map(|l| {
            let mut line = l;
            if let Some(p) = line.find("--") { line = &line[..p]; }
            if let Some(p) = line.find("//") { line = &line[..p]; }
            line
        })
        .collect::<Vec<_>>()
        .join(" ");
    let q = cleaned.trim().trim_end_matches(';').trim();
    if q.is_empty() {
        return SqlResult {
            error: Some("Enter a SELECT query to run against the active sheet.".into()),
            ..Default::default()
        };
    }

    let upper = q.to_ascii_uppercase();
    if !upper.starts_with("SELECT ") {
        return SqlResult {
            error: Some("Only SELECT queries are supported on sheet data.".into()),
            ..Default::default()
        };
    }

    // Locate major clauses in order
    let find_kw = |kw: &str, from: usize| -> Option<usize> {
        let needle = format!(" {kw} ");
        upper[from..].find(&needle).map(|p| from + p)
    };

    let from_pos = find_kw("FROM", 6);
    let where_pos = from_pos.and_then(|f| find_kw("WHERE", f + 5));
    let order_pos = find_kw("ORDER BY", where_pos.or(from_pos).unwrap_or(6));
    let limit_pos = find_kw("LIMIT", order_pos.or(where_pos).or(from_pos).unwrap_or(6));

    let select_end = from_pos
        .or(where_pos)
        .or(order_pos)
        .or(limit_pos)
        .unwrap_or(q.len());
    let select_clause = q[7..select_end].trim();

    let where_clause = where_pos.map(|wp| {
        let end = order_pos.or(limit_pos).unwrap_or(q.len());
        q[wp + 7..end].trim()
    });
    let order_clause = order_pos.map(|op| {
        let end = limit_pos.unwrap_or(q.len());
        q[op + 10..end].trim()
    });
    let limit_val: Option<usize> = limit_pos.and_then(|lp| {
        q[lp + 7..].split_whitespace().next()?.parse::<usize>().ok()
    });

    // Resolve column helper (matches header name case-insensitively or A/B/C letter)
    let resolve_col = |name: &str| -> Option<usize> {
        let clean = name.trim().trim_matches(|c| c == '"' || c == '[' || c == ']' || c == '{' || c == '}');
        let cl = clean.to_ascii_lowercase();
        for c in 0..sheet.col_count {
            let h = sheet.display_text(CellPos::new(c, 0)).trim().to_ascii_lowercase();
            if (!h.is_empty() && h == cl) || col_to_letters(c).to_ascii_lowercase() == cl {
                return Some(c);
            }
        }
        None
    };

    let col_label = |c: usize| -> String {
        let h = sheet.display_text(CellPos::new(c, 0)).trim().to_string();
        if h.is_empty() { col_to_letters(c) } else { h }
    };

    // Gather non-empty data rows (skip explicit Total row to keep queries clean)
    let last = sheet.last_data_row();
    let mut rows: Vec<usize> = (1..=last)
        .filter(|&r| {
            let any = (0..sheet.col_count).any(|c| !sheet.display_text(CellPos::new(c, r)).trim().is_empty());
            if !any { return false; }
            let first = sheet.display_text(CellPos::new(0, r)).trim().to_ascii_lowercase();
            !matches!(first.as_str(), "total" | "grand total" | "subtotal")
        })
        .collect();

    // Apply WHERE
    if let Some(wc) = where_clause {
        if !wc.is_empty() {
            rows.retain(|&r| eval_where(wc, r, sheet, &resolve_col));
        }
    }

    // Apply ORDER BY
    if let Some(oc) = order_clause {
        let mut parts = oc.split_whitespace();
        if let Some(cname) = parts.next() {
            let desc = parts.next().is_some_and(|p| p.eq_ignore_ascii_case("DESC"));
            if let Some(sc) = resolve_col(cname) {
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
                    if desc { ord.reverse() } else { ord }
                });
            }
        }
    }

    // Check aggregate SELECT (e.g. SELECT COUNT(*), SUM(Budget), AVG(Actual))
    let sel_items: Vec<&str> = select_clause.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    let has_agg = sel_items.iter().any(|it| {
        let u = it.to_ascii_uppercase();
        u.starts_with("SUM(") || u.starts_with("AVG(") || u.starts_with("COUNT(") || u.starts_with("MIN(") || u.starts_with("MAX(")
    });

    if has_agg {
        let mut cols_out = Vec::new();
        let mut row_out = Vec::new();
        for item in sel_items {
            let (expr_part, alias) = split_alias(item);
            let u = expr_part.to_ascii_uppercase();
            cols_out.push(alias.unwrap_or_else(|| expr_part.to_string()));
            if let (Some(lp), Some(rp)) = (expr_part.find('('), expr_part.rfind(')')) {
                let fn_name = u[..lp].trim();
                let arg = expr_part[lp + 1..rp].trim();
                if fn_name == "COUNT" && arg == "*" {
                    row_out.push(rows.len().to_string());
                } else if let Some(c) = resolve_col(arg) {
                    let nums: Vec<f64> = rows
                        .iter()
                        .filter_map(|&r| sheet.get_value(CellPos::new(c, r)).to_number().ok().filter(|v| v.is_finite()))
                        .collect();
                    let val = match fn_name {
                        "COUNT" => rows.iter().filter(|&&r| !sheet.display_text(CellPos::new(c, r)).trim().is_empty()).count() as f64,
                        "SUM" => nums.iter().sum(),
                        "AVG" => if nums.is_empty() { 0.0 } else { nums.iter().sum::<f64>() / nums.len() as f64 },
                        "MIN" => nums.iter().copied().reduce(f64::min).unwrap_or(0.0),
                        "MAX" => nums.iter().copied().reduce(f64::max).unwrap_or(0.0),
                        _ => 0.0,
                    };
                    row_out.push(format_plain_number(val));
                } else {
                    row_out.push("?".into());
                }
            } else {
                row_out.push(expr_part.to_string());
            }
        }
        return SqlResult {
            columns: cols_out,
            rows: vec![row_out],
            message: format!("1 aggregate row from {} matched row(s)", rows.len()),
            error: None,
        };
    }

    // Standard projection
    let selected_cols: Vec<(usize, String)> = if select_clause == "*" {
        (0..sheet.col_count)
            .filter(|&c| sheet.col_has_any_data(c))
            .map(|c| (c, col_label(c)))
            .collect()
    } else {
        let mut list = Vec::new();
        for item in sel_items {
            let (cname, alias) = split_alias(item);
            if let Some(c) = resolve_col(cname) {
                list.push((c, alias.unwrap_or_else(|| col_label(c))));
            }
        }
        if list.is_empty() {
            return SqlResult {
                error: Some(format!("No matching columns found for \"{select_clause}\".")),
                ..Default::default()
            };
        }
        list
    };

    let matched_total = rows.len();
    if let Some(lim) = limit_val {
        rows.truncate(lim);
    }

    let out_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|&r| {
            selected_cols
                .iter()
                .map(|(c, _)| sheet.display_text(CellPos::new(*c, r)))
                .collect()
        })
        .collect();

    SqlResult {
        columns: selected_cols.into_iter().map(|(_, l)| l).collect(),
        rows: out_rows,
        message: format!("Showing {} of {} matching row(s)", rows.len(), matched_total),
        error: None,
    }
}

fn split_alias(item: &str) -> (&str, Option<String>) {
    let upper = item.to_ascii_uppercase();
    if let Some(pos) = upper.find(" AS ") {
        let expr = item[..pos].trim();
        let alias = item[pos + 4..].trim().trim_matches('"').to_string();
        (expr, Some(alias))
    } else {
        (item.trim(), None)
    }
}

fn eval_where<F>(wc: &str, r: usize, sheet: &Sheet, resolve_col: &F) -> bool
where
    F: Fn(&str) -> Option<usize>,
{
    let upper = wc.to_ascii_uppercase();
    for or_part in split_kw_ci(wc, &upper, " OR ") {
        let or_u = or_part.to_ascii_uppercase();
        let all_ok = split_kw_ci(or_part, &or_u, " AND ")
            .into_iter()
            .all(|cond| eval_single_cond(cond.trim(), r, sheet, resolve_col));
        if all_ok {
            return true;
        }
    }
    false
}

fn split_kw_ci<'a>(orig: &'a str, upper: &str, kw: &str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    while let Some(rel) = upper[start..].find(kw) {
        let pos = start + rel;
        parts.push(&orig[start..pos]);
        start = pos + kw.len();
    }
    parts.push(&orig[start..]);
    parts
}

fn eval_single_cond<F>(cond: &str, r: usize, sheet: &Sheet, resolve_col: &F) -> bool
where
    F: Fn(&str) -> Option<usize>,
{
    let upper = cond.to_ascii_uppercase();
    if let Some(lp) = upper.find(" LIKE ") {
        let lhs = cond[..lp].trim();
        let rhs = cond[lp + 6..].trim().trim_matches(|c| c == '\'' || c == '"').replace('%', "").to_ascii_lowercase();
        let Some(c) = resolve_col(lhs) else { return false };
        return sheet.display_text(CellPos::new(c, r)).to_ascii_lowercase().contains(&rhs);
    }
    for op in [">=", "<=", "!=", "<>", ">", "<", "="] {
        if let Some(pos) = cond.find(op) {
            let lhs = cond[..pos].trim();
            let rhs = cond[pos + op.len()..].trim().trim_matches(|c| c == '\'' || c == '"');
            let Some(c) = resolve_col(lhs) else { return false };
            let cell_pos = CellPos::new(c, r);
            if let (Ok(lv), Ok(rv)) = (sheet.get_value(cell_pos).to_number(), rhs.replace(['$', ','], "").parse::<f64>()) {
                return match op {
                    ">=" => lv >= rv,
                    "<=" => lv <= rv,
                    "!=" | "<>" => (lv - rv).abs() > 1e-9,
                    ">" => lv > rv,
                    "<" => lv < rv,
                    "=" => (lv - rv).abs() <= 1e-9,
                    _ => false,
                };
            }
            let ls = sheet.display_text(cell_pos).to_ascii_lowercase();
            let rs = rhs.to_ascii_lowercase();
            return match op {
                "=" => ls == rs,
                "!=" | "<>" => ls != rs,
                _ => false,
            };
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::CellStyle;

    #[test]
    fn highlights_sql_and_formulas_cleanly() {
        let spans = sql_spans("SELECT SUM(Budget) FROM \"Sales\" WHERE Budget > 100 -- note", false);
        assert!(spans.len() >= 8);
        assert!(formula_bar_spans("Plain text", false).is_empty());
        assert!(!formula_bar_spans("=SUM(D2:D8) + IF(B2>100, \"Hi\", \"Lo\")", false).is_empty());
    }

    #[test]
    fn executes_select_where_order_and_aggregates() {
        let mut s = Sheet::new(1, "Budget", "Now");
        s.set_cell(0, 0, "Category", CellStyle::default());
        s.set_cell(1, 0, "Amount", CellStyle::default());
        s.set_cell(0, 1, "Rent", CellStyle::default());
        s.set_cell(1, 1, "1850", CellStyle::default());
        s.set_cell(0, 2, "Groceries", CellStyle::default());
        s.set_cell(1, 2, "520", CellStyle::default());
        s.set_cell(0, 3, "Transit", CellStyle::default());
        s.set_cell(1, 3, "120", CellStyle::default());
        s.recalc();

        let res = execute_sql_query("SELECT Category, Amount FROM Budget WHERE Amount > 200 ORDER BY Amount DESC", &s);
        assert!(res.error.is_none());
        assert_eq!(res.rows.len(), 2);
        assert_eq!(res.rows[0][0], "Rent");

        let agg = execute_sql_query("SELECT COUNT(*), SUM(Amount), AVG(Amount) FROM Budget", &s);
        assert_eq!(agg.rows[0][0], "3");
        assert_eq!(agg.rows[0][1], "2490");
    }
}
