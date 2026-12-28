//! Unified Data Model (UDM / ER Diagram) model, scanners (SQLite, SQL DDL, CSV),
//! auto-layout, Mermaid `erDiagram` export, and crisp vector SVG rendering.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UdmColumn {
    pub name: String,
    pub data_type: String,
    #[serde(default)]
    pub is_pk: bool,
    #[serde(default)]
    pub is_fk: bool,
    #[serde(default = "default_true")]
    pub nullable: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UdmTable {
    pub name: String,
    pub columns: Vec<UdmColumn>,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UdmRelation {
    pub from_table: String,
    pub from_col: String,
    pub to_table: String,
    pub to_col: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UdmDiagram {
    pub tables: Vec<UdmTable>,
    pub relations: Vec<UdmRelation>,
    #[serde(default)]
    pub source_label: String,
}

impl UdmDiagram {
    pub fn sample() -> Self {
        let mut d = Self {
            tables: vec![
                UdmTable {
                    name: "customers".into(),
                    columns: vec![
                        UdmColumn { name: "id".into(), data_type: "INTEGER".into(), is_pk: true, is_fk: false, nullable: false },
                        UdmColumn { name: "name".into(), data_type: "TEXT".into(), is_pk: false, is_fk: false, nullable: false },
                        UdmColumn { name: "email".into(), data_type: "TEXT".into(), is_pk: false, is_fk: false, nullable: true },
                    ],
                    x: 0.0,
                    y: 0.0,
                },
                UdmTable {
                    name: "orders".into(),
                    columns: vec![
                        UdmColumn { name: "id".into(), data_type: "INTEGER".into(), is_pk: true, is_fk: false, nullable: false },
                        UdmColumn { name: "customer_id".into(), data_type: "INTEGER".into(), is_pk: false, is_fk: true, nullable: false },
                        UdmColumn { name: "total".into(), data_type: "REAL".into(), is_pk: false, is_fk: false, nullable: false },
                        UdmColumn { name: "created_at".into(), data_type: "DATE".into(), is_pk: false, is_fk: false, nullable: true },
                    ],
                    x: 0.0,
                    y: 0.0,
                },
            ],
            relations: vec![UdmRelation {
                from_table: "orders".into(),
                from_col: "customer_id".into(),
                to_table: "customers".into(),
                to_col: "id".into(),
            }],
            source_label: "Sample ER Model".into(),
        };
        d.auto_layout();
        d
    }

    pub fn auto_layout(&mut self) {
        let cols_per_row = 3usize;
        let col_w = 260.0;
        let row_h = 220.0;
        for (i, tbl) in self.tables.iter_mut().enumerate() {
            tbl.x = 24.0 + (i % cols_per_row) as f32 * col_w;
            tbl.y = 24.0 + (i / cols_per_row) as f32 * row_h;
        }
    }

    pub fn preview_text(&self) -> String {
        format!("{} tables · {} relations", self.tables.len(), self.relations.len())
    }

    pub fn matches_search(&self, q: &str) -> bool {
        self.source_label.to_lowercase().contains(q)
            || self.tables.iter().any(|t| {
                t.name.to_lowercase().contains(q)
                    || t.columns.iter().any(|c| c.name.to_lowercase().contains(q))
            })
    }

    pub fn infer_relations_by_name(&mut self) {
        let table_names: BTreeSet<String> = self.tables.iter().map(|t| t.name.to_lowercase()).collect();
        let existing: BTreeSet<(String, String, String, String)> = self
            .relations
            .iter()
            .map(|r| (r.from_table.clone(), r.from_col.clone(), r.to_table.clone(), r.to_col.clone()))
            .collect();
        let mut added = Vec::new();
        for t in &mut self.tables {
            for c in &mut t.columns {
                if let Some(stem) = c.name.to_lowercase().strip_suffix("_id") {
                    let plural = format!("{stem}s");
                    let target = if table_names.contains(stem) {
                        Some(stem.to_string())
                    } else if table_names.contains(&plural) {
                        Some(plural)
                    } else {
                        None
                    };
                    if let Some(target) = target {
                        if target != t.name.to_lowercase() {
                            c.is_fk = true;
                            let key = (t.name.clone(), c.name.clone(), target.clone(), "id".to_string());
                            if !existing.contains(&key) {
                                added.push(UdmRelation {
                                    from_table: t.name.clone(),
                                    from_col: c.name.clone(),
                                    to_table: target,
                                    to_col: "id".into(),
                                });
                            }
                        }
                    }
                }
            }
        }
        self.relations.extend(added);
    }

    pub fn to_mermaid(&self) -> String {
        let mut out = String::from("erDiagram\n");
        for tbl in &self.tables {
            out.push_str(&format!("  {} {{\n", sanitize_ident(&tbl.name)));
            for col in &tbl.columns {
                let mut key_tag = String::new();
                if col.is_pk {
                    key_tag.push_str(" PK");
                } else if col.is_fk {
                    key_tag.push_str(" FK");
                }
                let ty = sanitize_ident(&col.data_type);
                let nm = sanitize_ident(&col.name);
                out.push_str(&format!("    {ty} {nm}{key_tag}\n"));
            }
            out.push_str("  }\n");
        }
        for rel in &self.relations {
            out.push_str(&format!(
                "  {} ||--o{{ {} : \"{} -> {}\"\n",
                sanitize_ident(&rel.to_table),
                sanitize_ident(&rel.from_table),
                rel.from_col,
                rel.to_col
            ));
        }
        out
    }

    pub fn to_svg(&self) -> String {
        let card_w = 220.0_f32;
        let hdr_h = 30.0_f32;
        let row_h = 22.0_f32;
        let max_x = self.tables.iter().map(|t| t.x + card_w + 40.0).fold(600.0_f32, f32::max);
        let max_y = self
            .tables
            .iter()
            .map(|t| t.y + hdr_h + (t.columns.len().max(1) as f32) * row_h + 40.0)
            .fold(320.0_f32, f32::max);

        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{max_x:.0}" height="{max_y:.0}" viewBox="0 0 {max_x:.0} {max_y:.0}" font-family="system-ui,sans-serif">"##
        );
        svg.push_str(&format!(r##"<rect width="{max_x:.0}" height="{max_y:.0}" fill="#f6f8f7"/>"##));

        // Draw relation connector lines behind table cards
        for rel in &self.relations {
            let from = self.tables.iter().find(|t| t.name.eq_ignore_ascii_case(&rel.from_table));
            let to = self.tables.iter().find(|t| t.name.eq_ignore_ascii_case(&rel.to_table));
            if let (Some(ft), Some(tt)) = (from, to) {
                let x1 = ft.x + card_w / 2.0;
                let y1 = ft.y + hdr_h / 2.0;
                let x2 = tt.x + card_w / 2.0;
                let y2 = tt.y + hdr_h / 2.0;
                svg.push_str(&format!(
                    r##"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="#0f7a53" stroke-width="2" stroke-dasharray="5,4"/>"##
                ));
            }
        }

        // Draw entity cards
        for tbl in &self.tables {
            let h = hdr_h + (tbl.columns.len().max(1) as f32) * row_h + 8.0;
            svg.push_str(&format!(
                r##"<rect x="{:.1}" y="{:.1}" width="{card_w:.1}" height="{h:.1}" rx="8" fill="#ffffff" stroke="#cbd5d0" stroke-width="1.2"/>"##,
                tbl.x, tbl.y
            ));
            svg.push_str(&format!(
                r##"<rect x="{:.1}" y="{:.1}" width="{card_w:.1}" height="{hdr_h:.1}" rx="8" fill="#0f7a53"/>"##,
                tbl.x, tbl.y
            ));
            svg.push_str(&format!(
                r##"<text x="{:.1}" y="{:.1}" fill="#ffffff" font-size="13" font-weight="700">{}</text>"##,
                tbl.x + 12.0,
                tbl.y + 19.5,
                escape_xml(&tbl.name)
            ));
            for (i, col) in tbl.columns.iter().enumerate() {
                let cy = tbl.y + hdr_h + 18.0 + i as f32 * row_h;
                let badge = if col.is_pk { "PK " } else if col.is_fk { "FK " } else { "" };
                svg.push_str(&format!(
                    r##"<text x="{:.1}" y="{cy:.1}" fill="#18201b" font-size="11.5">{}{}</text>"##,
                    tbl.x + 12.0,
                    badge,
                    escape_xml(&col.name)
                ));
                svg.push_str(&format!(
                    r##"<text x="{:.1}" y="{cy:.1}" text-anchor="end" fill="#5c6b64" font-size="10.5">{}</text>"##,
                    tbl.x + card_w - 10.0,
                    escape_xml(&col.data_type)
                ));
            }
        }
        svg.push_str("</svg>");
        svg
    }
}

fn sanitize_ident(s: &str) -> String {
    let clean: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if clean.is_empty() { "field".into() } else { clean }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn infer_type(samples: &[&str]) -> &'static str {
    let non_empty: Vec<&str> = samples.iter().copied().map(str::trim).filter(|s| !s.is_empty()).collect();
    if non_empty.is_empty() {
        return "TEXT";
    }
    if non_empty.iter().all(|s| s.parse::<i64>().is_ok()) {
        "INTEGER"
    } else if non_empty.iter().all(|s| s.parse::<f64>().is_ok()) {
        "REAL"
    } else if non_empty.iter().all(|s| matches!(s.to_ascii_lowercase().as_str(), "true" | "false" | "yes" | "no")) {
        "BOOLEAN"
    } else if non_empty.iter().all(|s| s.len() == 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-') {
        "DATE"
    } else {
        "TEXT"
    }
}

/// Scans a CSV string into a `UdmTable` with inferred column types and PK/FK hints.
pub fn scan_csv(table_name: &str, csv_text: &str) -> Result<UdmTable, String> {
    let mut lines = csv_text.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return Err("CSV file is empty.".into());
    };
    let sep = if header_line.contains('\t') { '\t' } else { ',' };
    let headers: Vec<String> = header_line
        .split(sep)
        .map(|h| h.trim().trim_matches('"').to_string())
        .filter(|h| !h.is_empty())
        .collect();
    if headers.is_empty() {
        return Err("CSV header row has no columns.".into());
    }
    let rows: Vec<Vec<&str>> = lines
        .take(50)
        .map(|l| l.split(sep).map(|v| v.trim().trim_matches('"')).collect())
        .collect();
    let mut columns = Vec::with_capacity(headers.len());
    for (idx, h) in headers.iter().enumerate() {
        let samples: Vec<&str> = rows.iter().filter_map(|r| r.get(idx).copied()).collect();
        let lower = h.to_ascii_lowercase();
        let is_pk = lower == "id";
        let is_fk = lower.ends_with("_id") && !is_pk;
        columns.push(UdmColumn {
            name: h.clone(),
            data_type: infer_type(&samples).into(),
            is_pk,
            is_fk,
            nullable: samples.iter().any(|s| s.is_empty()),
        });
    }
    Ok(UdmTable {
        name: sanitize_ident(table_name),
        columns,
        x: 0.0,
        y: 0.0,
    })
}

/// Scans a SQLite database file directly using the bundled `rusqlite` driver.
pub fn scan_sqlite_path(path: &Path) -> Result<UdmDiagram, String> {
    let conn = rusqlite::Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| format!("Could not open SQLite database: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .map_err(|e| format!("Could not list SQLite tables: {e}"))?;
    let table_names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| format!("Failed reading tables: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let mut tables = Vec::new();
    let mut relations = Vec::new();

    for name in table_names {
        let escaped = name.replace('"', "\"\"");
        let mut fk_cols = BTreeSet::new();
        if let Ok(mut fk_stmt) = conn.prepare(&format!(r#"PRAGMA foreign_key_list("{escaped}")"#)) {
            if let Ok(iter) = fk_stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            }) {
                for (to_table, from_col, to_col) in iter.flatten() {
                    fk_cols.insert(from_col.clone());
                    relations.push(UdmRelation {
                        from_table: name.clone(),
                        from_col,
                        to_table,
                        to_col,
                    });
                }
            }
        }

        let mut columns = Vec::new();
        if let Ok(mut col_stmt) = conn.prepare(&format!(r#"PRAGMA table_info("{escaped}")"#)) {
            if let Ok(iter) = col_stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(5)?,
                ))
            }) {
                for (cname, ctype, notnull, pk) in iter.flatten() {
                    columns.push(UdmColumn {
                        is_fk: fk_cols.contains(&cname),
                        name: cname,
                        data_type: if ctype.trim().is_empty() { "TEXT".into() } else { ctype },
                        is_pk: pk > 0,
                        nullable: notnull == 0,
                    });
                }
            }
        }
        tables.push(UdmTable { name, columns, x: 0.0, y: 0.0 });
    }

    let mut diagram = UdmDiagram {
        tables,
        relations,
        source_label: path.file_name().and_then(|n| n.to_str()).unwrap_or("SQLite DB").to_string(),
    };
    diagram.auto_layout();
    Ok(diagram)
}

/// Scans `CREATE TABLE` DDL statements from any SQL dialect (PostgreSQL, MySQL, SQL Server, SQLite).
pub fn scan_sql_ddl_text(sql: &str, source_label: &str) -> UdmDiagram {
    let mut tables = Vec::new();
    let mut relations = Vec::new();
    let lower_all = sql.to_ascii_lowercase();
    let mut offset = 0usize;

    while let Some(rel_pos) = lower_all[offset..].find("create table") {
        let start = offset + rel_pos + "create table".len();
        let Some(open_rel) = sql[start..].find('(') else { break };
        let header = sql[start..start + open_rel].trim();
        let table_name = header
            .split_whitespace()
            .last()
            .unwrap_or("table")
            .trim_matches(|c| matches!(c, '"' | '`' | '[' | ']' | ';'))
            .split('.')
            .next_back()
            .unwrap_or("table")
            .to_string();

        let body_start = start + open_rel + 1;
        let mut depth = 1usize;
        let mut end = body_start;
        for (i, ch) in sql[body_start..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = body_start + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        if depth != 0 {
            break;
        }
        let body = &sql[body_start..end];
        let mut columns = Vec::new();
        for item in body.split(',') {
            let line = item.trim();
            if line.is_empty() {
                continue;
            }
            let l = line.to_ascii_lowercase();
            if l.starts_with("foreign key") {
                if let (Some(fk_s), Some(fk_e), Some(ref_pos)) = (line.find('('), line.find(')'), l.find("references")) {
                    let from_col = line[fk_s + 1..fk_e].trim().trim_matches(|c| matches!(c, '"' | '`' | '[' | ']')).to_string();
                    let after_ref = line[ref_pos + "references".len()..].trim();
                    if let Some(to_open) = after_ref.find('(') {
                        let to_table = after_ref[..to_open].trim().trim_matches(|c| matches!(c, '"' | '`' | '[' | ']')).to_string();
                        let to_col = after_ref[to_open + 1..]
                            .split(')')
                            .next()
                            .unwrap_or("id")
                            .trim()
                            .trim_matches(|c| matches!(c, '"' | '`' | '[' | ']'))
                            .to_string();
                        relations.push(UdmRelation {
                            from_table: table_name.clone(),
                            from_col,
                            to_table,
                            to_col,
                        });
                    }
                }
                continue;
            }
            if l.starts_with("primary key") || l.starts_with("constraint ") || l.starts_with("unique") || l.starts_with("check") {
                continue;
            }
            let mut parts = line.split_whitespace();
            if let (Some(cname), Some(ctype)) = (parts.next(), parts.next()) {
                let clean_name = cname.trim_matches(|c| matches!(c, '"' | '`' | '[' | ']')).to_string();
                columns.push(UdmColumn {
                    name: clean_name,
                    data_type: ctype.to_ascii_uppercase(),
                    is_pk: l.contains("primary key"),
                    is_fk: l.contains("references"),
                    nullable: !l.contains("not null"),
                });
            }
        }
        tables.push(UdmTable { name: table_name, columns, x: 0.0, y: 0.0 });
        offset = end + 1;
    }

    let mut diagram = UdmDiagram {
        tables,
        relations,
        source_label: source_label.to_string(),
    };
    diagram.infer_relations_by_name();
    diagram.auto_layout();
    diagram
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_csv_and_infers_types_and_keys() {
        let csv = "id,customer_id,amount,order_date,note\n1,42,19.99,2026-12-28,hi\n2,43,5.00,2026-12-29,ok\n";
        let tbl = scan_csv("orders", csv).unwrap();
        assert_eq!(tbl.name, "orders");
        assert!(tbl.columns[0].is_pk && tbl.columns[0].data_type == "INTEGER");
        assert!(tbl.columns[1].is_fk);
        assert_eq!(tbl.columns[2].data_type, "REAL");
        assert_eq!(tbl.columns[3].data_type, "DATE");
    }

    #[test]
    fn scans_sqlite_schema_and_relations() {
        let path = std::env::temp_dir().join(format!("omabinder-udm-test-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE users (id INTEGER PRIMARY KEY, email TEXT NOT NULL);
             CREATE TABLE posts (id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, FOREIGN KEY(user_id) REFERENCES users(id));",
        )
        .unwrap();
        drop(conn);

        let diagram = scan_sqlite_path(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(diagram.tables.len(), 2);
        assert_eq!(diagram.relations.len(), 1);
        assert_eq!(diagram.relations[0].from_table, "posts");
        assert_eq!(diagram.relations[0].to_table, "users");
        assert!(diagram.to_mermaid().starts_with("erDiagram\n"));
        assert!(diagram.to_svg().starts_with("<svg "));
    }

    #[test]
    fn scans_sql_ddl_from_any_dialect() {
        let ddl = "CREATE TABLE accounts (id INT PRIMARY KEY, name VARCHAR(80) NOT NULL);\n\
                   CREATE TABLE entries (id INT PRIMARY KEY, account_id INT, FOREIGN KEY (account_id) REFERENCES accounts(id));";
        let d = scan_sql_ddl_text(ddl, "schema.sql");
        assert_eq!(d.tables.len(), 2);
        assert_eq!(d.relations.len(), 1);
    }
}
