use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{CellStyle, HAlign, NumberFormat, Sheet, parse_csv};
use crate::syntax::execute_sql_query;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DataSourceKind {
    #[default]
    WorkbookSheet,
    Sqlite,
    SqlServer,
    Postgres,
    MySql,
    Odbc,
    RestJsonCsv,
}

impl DataSourceKind {
    pub const ALL: &'static [DataSourceKind] = &[
        DataSourceKind::WorkbookSheet,
        DataSourceKind::Sqlite,
        DataSourceKind::SqlServer,
        DataSourceKind::Postgres,
        DataSourceKind::MySql,
        DataSourceKind::Odbc,
        DataSourceKind::RestJsonCsv,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            DataSourceKind::WorkbookSheet => "Sheet",
            DataSourceKind::Sqlite => "SQLite",
            DataSourceKind::SqlServer => "SQL Server",
            DataSourceKind::Postgres => "PostgreSQL",
            DataSourceKind::MySql => "MySQL",
            DataSourceKind::Odbc => "ODBC",
            DataSourceKind::RestJsonCsv => "JSON / CSV / API",
        }
    }

    pub fn target_hint(&self) -> &'static str {
        match self {
            DataSourceKind::WorkbookSheet => "Sheet name (or leave blank for active)",
            DataSourceKind::Sqlite => r"C:\path\to\database.sqlite",
            DataSourceKind::SqlServer => "localhost:1433",
            DataSourceKind::Postgres => "localhost:5432 or postgres://...",
            DataSourceKind::MySql => "localhost:3306 or mysql://...",
            DataSourceKind::Odbc => "DSN=MyDatabase; or Driver={...};Server=...;",
            DataSourceKind::RestJsonCsv => "https://api.example.com/data.json or local path",
        }
    }

    pub fn needs_auth(&self) -> bool {
        matches!(
            self,
            DataSourceKind::SqlServer | DataSourceKind::Postgres | DataSourceKind::MySql | DataSourceKind::Odbc
        )
    }
}

/// Saved connection profile. Passwords are NEVER written to disk (kept in session memory only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataSourceConfig {
    pub id: u64,
    pub name: String,
    pub kind: DataSourceKind,
    pub target: String,
    #[serde(default)]
    pub database: String,
    #[serde(default)]
    pub username: String,
    #[serde(default = "default_true")]
    pub trust_cert: bool,
    #[serde(default = "default_max_rows")]
    pub max_rows: usize,
}

fn default_true() -> bool {
    true
}

fn default_max_rows() -> usize {
    500
}

impl DataSourceConfig {
    pub fn default_new(id: u64, kind: DataSourceKind) -> Self {
        Self {
            id,
            name: format!("{} Source", kind.label()),
            kind,
            target: match kind {
                DataSourceKind::Postgres => "localhost:5432".into(),
                DataSourceKind::MySql => "localhost:3306".into(),
                DataSourceKind::SqlServer => "localhost:1433".into(),
                _ => String::new(),
            },
            database: String::new(),
            username: String::new(),
            trust_cert: true,
            max_rows: 500,
        }
    }

    fn storage_path() -> Option<PathBuf> {
        let base = if cfg!(target_os = "windows") {
            std::env::var_os("APPDATA")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
        } else if cfg!(target_os = "linux") {
            crate::platform::config_home()
        } else {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
        }?;
        Some(base.join("notes-sheets").join("data_sources.json"))
    }

    pub fn load_all() -> Vec<DataSourceConfig> {
        let Some(path) = Self::storage_path() else {
            return Vec::new();
        };
        let Ok(data) = std::fs::read_to_string(path) else {
            return Vec::new();
        };
        serde_json::from_str(&data).unwrap_or_default()
    }

    pub fn save_all(list: &[DataSourceConfig]) {
        let Some(path) = Self::storage_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(list) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SchemaTable {
    pub name: String,
    pub columns: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ExternalDataset {
    pub source_name: String,
    pub table_name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub message: String,
    pub error: Option<String>,
}

impl ExternalDataset {
    pub fn err(source: impl Into<String>, msg: impl Into<String>) -> Self {
        Self {
            source_name: source.into(),
            error: Some(msg.into()),
            ..Default::default()
        }
    }
}

/// Converts an `ExternalDataset` into a lightweight virtual `Sheet` so every
/// Report Writer template, chart, KPI card, group subtotal, and HTML exporter
/// works seamlessly against ANY external database with zero duplicated code!
pub fn dataset_to_virtual_sheet(ds: &ExternalDataset, fallback_id: u64) -> Sheet {
    let title = if ds.table_name.is_empty() {
        ds.source_name.clone()
    } else {
        format!("{} · {}", ds.source_name, ds.table_name)
    };
    let mut s = Sheet::new(fallback_id, title, "Live Query");
    let cols = ds.columns.len().max(1);
    let rows = (ds.rows.len() + 1).max(2);
    s.col_count = cols;
    s.row_count = rows;
    s.col_widths = vec![128.0; cols];

    for (c, col_name) in ds.columns.iter().enumerate() {
        s.set_cell(
            c,
            0,
            col_name.clone(),
            CellStyle {
                bold: true,
                fill_color: Some(0xF1F3F1),
                ..CellStyle::default()
            },
        );
    }

    for (ri, rvals) in ds.rows.iter().enumerate() {
        for (c, val) in rvals.iter().enumerate() {
            if c >= cols {
                break;
            }
            let cleaned = val.trim();
            let is_num = cleaned.replace(['$', ','], "").parse::<f64>().is_ok() && !cleaned.is_empty();
            let st = if is_num {
                CellStyle {
                    align: HAlign::Right,
                    format: NumberFormat::Automatic,
                    ..CellStyle::default()
                }
            } else {
                CellStyle::default()
            };
            s.set_cell(c, ri + 1, cleaned.to_string(), st);
        }
    }
    s.recalc();
    s
}

/// Enforces read-only SQL guardrails so accidental DROP/DELETE/UPDATE cannot run from Report Writer.
pub fn validate_read_only_sql(sql: &str) -> Result<(), String> {
    let stripped: String = sql
        .lines()
        .map(|l| {
            let mut line = l;
            if let Some(p) = line.find("--") { line = &line[..p]; }
            if let Some(p) = line.find("//") { line = &line[..p]; }
            line
        })
        .collect::<Vec<_>>()
        .join(" ");
    let first = stripped
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    if matches!(
        first.as_str(),
        "INSERT" | "UPDATE" | "DELETE" | "DROP" | "ALTER" | "TRUNCATE" | "CREATE" | "GRANT" | "REVOKE"
    ) {
        return Err(format!("Blocked write statement ({first}). Report Writer runs read-only queries."));
    }
    Ok(())
}

pub fn test_connection(
    cfg: &DataSourceConfig,
    password: &str,
    active_sheet: &Sheet,
) -> Result<String, String> {
    match cfg.kind {
        DataSourceKind::WorkbookSheet => Ok(format!(
            "Ready — {} ({} cols, {} data rows)",
            active_sheet.title,
            active_sheet.col_count,
            active_sheet.last_data_row()
        )),
        DataSourceKind::Sqlite => {
            let tables = sqlite_list_tables(&cfg.target)?;
            Ok(format!("Connected to SQLite — {} table(s) found", tables.len()))
        }
        DataSourceKind::Postgres => {
            let tables = postgres_list_tables(cfg, password)?;
            Ok(format!("Connected to PostgreSQL — {} table(s) found", tables.len()))
        }
        DataSourceKind::MySql => {
            let tables = mysql_list_tables(cfg, password)?;
            Ok(format!("Connected to MySQL — {} table(s) found", tables.len()))
        }
        DataSourceKind::SqlServer => {
            let tables = mssql_list_tables(cfg, password)?;
            Ok(format!("Connected to SQL Server — {} table(s) found", tables.len()))
        }
        DataSourceKind::Odbc => {
            let tables = odbc_list_tables(cfg, password)?;
            Ok(format!("Connected via ODBC — {} table(s) found", tables.len()))
        }
        DataSourceKind::RestJsonCsv => {
            let ds = rest_or_file_load(&cfg.target, &cfg.name, cfg.max_rows.min(10));
            if let Some(err) = ds.error {
                Err(err)
            } else {
                Ok(format!(
                    "Loaded {} column(s), {} preview row(s)",
                    ds.columns.len(),
                    ds.rows.len()
                ))
            }
        }
    }
}

pub fn list_tables(
    cfg: &DataSourceConfig,
    password: &str,
    active_sheet: &Sheet,
) -> Result<Vec<SchemaTable>, String> {
    match cfg.kind {
        DataSourceKind::WorkbookSheet => {
            let cols: Vec<String> = (0..active_sheet.col_count)
                .filter(|&c| active_sheet.col_has_any_data(c))
                .map(|c| active_sheet.display_text(crate::formula::CellPos::new(c, 0)))
                .collect();
            Ok(vec![SchemaTable {
                name: active_sheet.title.clone(),
                columns: cols,
            }])
        }
        DataSourceKind::Sqlite => sqlite_list_tables(&cfg.target),
        DataSourceKind::Postgres => postgres_list_tables(cfg, password),
        DataSourceKind::MySql => mysql_list_tables(cfg, password),
        DataSourceKind::SqlServer => mssql_list_tables(cfg, password),
        DataSourceKind::Odbc => odbc_list_tables(cfg, password),
        DataSourceKind::RestJsonCsv => {
            let ds = rest_or_file_load(&cfg.target, &cfg.name, 5);
            if let Some(err) = ds.error {
                Err(err)
            } else {
                Ok(vec![SchemaTable {
                    name: if ds.table_name.is_empty() { cfg.name.clone() } else { ds.table_name },
                    columns: ds.columns,
                }])
            }
        }
    }
}

pub fn run_query(
    cfg: &DataSourceConfig,
    password: &str,
    sql: &str,
    active_sheet: &Sheet,
) -> ExternalDataset {
    let max_rows = cfg.max_rows.clamp(1, 5000);
    if cfg.kind != DataSourceKind::RestJsonCsv {
        if let Err(msg) = validate_read_only_sql(sql) {
            return ExternalDataset::err(&cfg.name, msg);
        }
    }
    match cfg.kind {
        DataSourceKind::WorkbookSheet => {
            let res = execute_sql_query(sql, active_sheet);
            ExternalDataset {
                source_name: active_sheet.title.clone(),
                table_name: active_sheet.title.clone(),
                columns: res.columns,
                rows: res.rows,
                message: res.message,
                error: res.error,
            }
        }
        DataSourceKind::Sqlite => sqlite_run_query(&cfg.target, &cfg.name, sql, max_rows),
        DataSourceKind::Postgres => postgres_run_query(cfg, password, sql, max_rows),
        DataSourceKind::MySql => mysql_run_query(cfg, password, sql, max_rows),
        DataSourceKind::SqlServer => mssql_run_query(cfg, password, sql, max_rows),
        DataSourceKind::Odbc => odbc_run_query(cfg, password, sql, max_rows),
        DataSourceKind::RestJsonCsv => rest_or_file_load(&cfg.target, &cfg.name, max_rows),
    }
}

// ── 1) SQLite (bundled, read-only) ────────────────────────────────────────────

fn sqlite_open_ro(path: &str) -> Result<rusqlite::Connection, String> {
    let p = path.trim();
    if p.is_empty() {
        return Err("Enter a SQLite file path (.db / .sqlite).".into());
    }
    rusqlite::Connection::open_with_flags(
        p,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_URI,
    )
    .map_err(|e| format!("SQLite open failed: {e}"))
}

fn sqlite_list_tables(path: &str) -> Result<Vec<SchemaTable>, String> {
    let conn = sqlite_open_ro(path)?;
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .map_err(|e| format!("SQLite schema query failed: {e}"))?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| format!("SQLite query failed: {e}"))?
        .filter_map(Result::ok)
        .collect();
    let mut tables = Vec::new();
    for name in names {
        let pragma = format!("PRAGMA table_info(\"{}\")", name.replace('"', "\"\""));
        let cols: Vec<String> = conn
            .prepare(&pragma)
            .and_then(|mut s| {
                let rows = s.query_map([], |r| r.get::<_, String>(1))?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        tables.push(SchemaTable { name, columns: cols });
    }
    Ok(tables)
}

fn sqlite_run_query(path: &str, source_name: &str, sql: &str, max_rows: usize) -> ExternalDataset {
    let conn = match sqlite_open_ro(path) {
        Ok(c) => c,
        Err(e) => return ExternalDataset::err(source_name, e),
    };
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(e) => return ExternalDataset::err(source_name, format!("SQLite error: {e}")),
    };
    let col_count = stmt.column_count();
    let columns: Vec<String> = (0..col_count)
        .map(|i| stmt.column_name(i).unwrap_or("col").to_string())
        .collect();
    let mut rows_out = Vec::new();
    let mut rows = match stmt.query([]) {
        Ok(r) => r,
        Err(e) => return ExternalDataset::err(source_name, format!("SQLite error: {e}")),
    };
    while let Ok(Some(row)) = rows.next() {
        if rows_out.len() >= max_rows {
            break;
        }
        let mut rvals = Vec::with_capacity(col_count);
        for i in 0..col_count {
            let v = row.get_ref(i).ok();
            let s = match v {
                Some(rusqlite::types::ValueRef::Null) | None => String::new(),
                Some(rusqlite::types::ValueRef::Integer(n)) => n.to_string(),
                Some(rusqlite::types::ValueRef::Real(f)) => format!("{f}"),
                Some(rusqlite::types::ValueRef::Text(b)) => String::from_utf8_lossy(b).into_owned(),
                Some(rusqlite::types::ValueRef::Blob(b)) => format!("<{} bytes>", b.len()),
            };
            rvals.push(s);
        }
        rows_out.push(rvals);
    }
    let msg = format!("SQLite: {} row(s) returned", rows_out.len());
    ExternalDataset {
        source_name: source_name.into(),
        table_name: String::new(),
        columns,
        rows: rows_out,
        message: msg,
        error: None,
    }
}

// ── 2) PostgreSQL (pure Rust TCP) ─────────────────────────────────────────────

fn postgres_connect(cfg: &DataSourceConfig, password: &str) -> Result<postgres::Client, String> {
    let t = cfg.target.trim();
    let conn_str = if t.starts_with("postgres://") || t.starts_with("postgresql://") {
        t.to_string()
    } else {
        let (host, port) = split_host_port(t, 5432);
        let db = if cfg.database.is_empty() { "postgres" } else { &cfg.database };
        let user = if cfg.username.is_empty() { "postgres" } else { &cfg.username };
        format!("host={host} port={port} dbname={db} user={user} password='{password}' connect_timeout=8")
    };
    postgres::Client::connect(&conn_str, postgres::NoTls)
        .map_err(|e| format!("PostgreSQL connect failed: {e}"))
}

fn postgres_list_tables(cfg: &DataSourceConfig, password: &str) -> Result<Vec<SchemaTable>, String> {
    let mut client = postgres_connect(cfg, password)?;
    let rows = client
        .query(
            "SELECT table_schema || '.' || table_name AS full_name, column_name \
             FROM information_schema.columns \
             WHERE table_schema NOT IN ('pg_catalog','information_schema') \
             ORDER BY table_schema, table_name, ordinal_position",
            &[],
        )
        .map_err(|e| format!("PostgreSQL schema error: {e}"))?;
    let mut out: Vec<SchemaTable> = Vec::new();
    for r in rows {
        let tname: String = r.get(0);
        let cname: String = r.get(1);
        if let Some(last) = out.last_mut().filter(|t| t.name == tname) {
            last.columns.push(cname);
        } else {
            out.push(SchemaTable { name: tname, columns: vec![cname] });
        }
    }
    Ok(out)
}

fn postgres_run_query(cfg: &DataSourceConfig, password: &str, sql: &str, max_rows: usize) -> ExternalDataset {
    let mut client = match postgres_connect(cfg, password) {
        Ok(c) => c,
        Err(e) => return ExternalDataset::err(&cfg.name, e),
    };
    let rows = match client.query(sql, &[]) {
        Ok(r) => r,
        Err(e) => return ExternalDataset::err(&cfg.name, format!("PostgreSQL error: {e}")),
    };
    let columns: Vec<String> = rows
        .first()
        .map(|r| r.columns().iter().map(|c| c.name().to_string()).collect())
        .unwrap_or_default();
    let mut out_rows = Vec::new();
    for r in rows.iter().take(max_rows) {
        let mut rvals = Vec::with_capacity(columns.len());
        for i in 0..columns.len() {
            let s = r
                .try_get::<_, Option<String>>(i)
                .ok()
                .flatten()
                .or_else(|| r.try_get::<_, Option<i64>>(i).ok().flatten().map(|v| v.to_string()))
                .or_else(|| r.try_get::<_, Option<i32>>(i).ok().flatten().map(|v| v.to_string()))
                .or_else(|| r.try_get::<_, Option<f64>>(i).ok().flatten().map(|v| format!("{v}")))
                .or_else(|| r.try_get::<_, Option<bool>>(i).ok().flatten().map(|v| v.to_string()))
                .unwrap_or_default();
            rvals.push(s);
        }
        out_rows.push(rvals);
    }
    let msg = format!("PostgreSQL: {} row(s) returned", out_rows.len());
    ExternalDataset {
        source_name: cfg.name.clone(),
        table_name: String::new(),
        columns,
        rows: out_rows,
        message: msg,
        error: None,
    }
}

// ── 3) MySQL / MariaDB ────────────────────────────────────────────────────────

fn mysql_connect(cfg: &DataSourceConfig, password: &str) -> Result<mysql::PooledConn, String> {
    let t = cfg.target.trim();
    let opts = if t.starts_with("mysql://") {
        mysql::Opts::from_url(t).map_err(|e| format!("Invalid MySQL URL: {e}"))?
    } else {
        let (host, port) = split_host_port(t, 3306);
        let mut b = mysql::OptsBuilder::new()
            .ip_or_hostname(Some(host))
            .tcp_port(port)
            .user(if cfg.username.is_empty() { None } else { Some(cfg.username.clone()) })
            .pass(if password.is_empty() { None } else { Some(password.to_string()) })
            .db_name(if cfg.database.is_empty() { None } else { Some(cfg.database.clone()) });
        b = b.tcp_connect_timeout(Some(std::time::Duration::from_secs(8)));
        mysql::Opts::from(b)
    };
    let pool = mysql::Pool::new(opts).map_err(|e| format!("MySQL pool failed: {e}"))?;
    pool.get_conn().map_err(|e| format!("MySQL connect failed: {e}"))
}

fn mysql_list_tables(cfg: &DataSourceConfig, password: &str) -> Result<Vec<SchemaTable>, String> {
    use mysql::prelude::*;
    let mut conn = mysql_connect(cfg, password)?;
    let names: Vec<String> = conn
        .query("SHOW TABLES")
        .map_err(|e| format!("MySQL schema error: {e}"))?;
    let mut out = Vec::new();
    for name in names {
        let desc = format!("DESCRIBE `{}`", name.replace('`', "``"));
        let cols: Vec<String> = conn
            .query_map(&desc, |row: mysql::Row| {
                row.get::<String, _>(0).unwrap_or_default()
            })
            .unwrap_or_default();
        out.push(SchemaTable { name, columns: cols });
    }
    Ok(out)
}

fn mysql_run_query(cfg: &DataSourceConfig, password: &str, sql: &str, max_rows: usize) -> ExternalDataset {
    use mysql::prelude::*;
    let mut conn = match mysql_connect(cfg, password) {
        Ok(c) => c,
        Err(e) => return ExternalDataset::err(&cfg.name, e),
    };
    let result = match conn.query_iter(sql) {
        Ok(r) => r,
        Err(e) => return ExternalDataset::err(&cfg.name, format!("MySQL error: {e}")),
    };
    let columns: Vec<String> = result
        .columns()
        .as_ref()
        .iter()
        .map(|c| c.name_str().into_owned())
        .collect();
    let mut rows_out = Vec::new();
    for row_res in result {
        if rows_out.len() >= max_rows {
            break;
        }
        let Ok(row) = row_res else { continue };
        let mut rvals = Vec::with_capacity(columns.len());
        for i in 0..columns.len() {
            let v: mysql::Value = row.get(i).unwrap_or(mysql::Value::NULL);
            let s = match v {
                mysql::Value::NULL => String::new(),
                mysql::Value::Bytes(b) => String::from_utf8_lossy(&b).into_owned(),
                mysql::Value::Int(n) => n.to_string(),
                mysql::Value::UInt(n) => n.to_string(),
                mysql::Value::Float(f) => format!("{f}"),
                mysql::Value::Double(f) => format!("{f}"),
                mysql::Value::Date(y, m, d, h, min, s, _) => {
                    if h == 0 && min == 0 && s == 0 {
                        format!("{y:04}-{m:02}-{d:02}")
                    } else {
                        format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}:{s:02}")
                    }
                }
                mysql::Value::Time(neg, d, h, m, s, _) => {
                    format!("{}{} {:02}:{:02}:{:02}", if neg { "-" } else { "" }, d, h, m, s)
                }
            };
            rvals.push(s);
        }
        rows_out.push(rvals);
    }
    let msg = format!("MySQL: {} row(s) returned", rows_out.len());
    ExternalDataset {
        source_name: cfg.name.clone(),
        table_name: String::new(),
        columns,
        rows: rows_out,
        message: msg,
        error: None,
    }
}

// ── 4) SQL Server / MSSQL (tiberius + tokio current_thread) ──────────────────

fn mssql_exec_rows(
    cfg: &DataSourceConfig,
    password: &str,
    sql: &str,
    max_rows: usize,
) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Async runtime error: {e}"))?;
    rt.block_on(async {
        use tokio_util::compat::TokioAsyncWriteCompatExt;
        let (host, port) = split_host_port(&cfg.target, 1433);
        let mut tcfg = tiberius::Config::new();
        tcfg.host(&host);
        tcfg.port(port);
        if !cfg.database.is_empty() {
            tcfg.database(&cfg.database);
        }
        if !cfg.username.is_empty() {
            tcfg.authentication(tiberius::AuthMethod::sql_server(&cfg.username, password));
        }
        if cfg.trust_cert {
            tcfg.trust_cert();
        }
        let tcp = tokio::net::TcpStream::connect(tcfg.get_addr())
            .await
            .map_err(|e| format!("SQL Server TCP connect failed: {e}"))?;
        let _ = tcp.set_nodelay(true);
        let mut client = tiberius::Client::connect(tcfg, tcp.compat_write())
            .await
            .map_err(|e| format!("SQL Server login failed: {e}"))?;
        let stream = client
            .simple_query(sql)
            .await
            .map_err(|e| format!("SQL Server query error: {e}"))?;
        let rows = stream
            .into_first_result()
            .await
            .map_err(|e| format!("SQL Server read error: {e}"))?;
        let columns: Vec<String> = rows
            .first()
            .map(|r| r.columns().iter().map(|c| c.name().to_string()).collect())
            .unwrap_or_default();
        let mut out = Vec::new();
        for r in rows.iter().take(max_rows) {
            let mut rvals = Vec::with_capacity(columns.len());
            for i in 0..columns.len() {
                let s = r
                    .try_get::<&str, _>(i).ok().flatten().map(str::to_string)
                    .or_else(|| r.try_get::<i64, _>(i).ok().flatten().map(|v| v.to_string()))
                    .or_else(|| r.try_get::<i32, _>(i).ok().flatten().map(|v| v.to_string()))
                    .or_else(|| r.try_get::<f64, _>(i).ok().flatten().map(|v| format!("{v}")))
                    .or_else(|| r.try_get::<bool, _>(i).ok().flatten().map(|v| v.to_string()))
                    .unwrap_or_default();
                rvals.push(s);
            }
            out.push(rvals);
        }
        Ok((columns, out))
    })
}

fn mssql_list_tables(cfg: &DataSourceConfig, password: &str) -> Result<Vec<SchemaTable>, String> {
    let (_, rows) = mssql_exec_rows(
        cfg,
        password,
        "SELECT TABLE_SCHEMA + '.' + TABLE_NAME, COLUMN_NAME \
         FROM INFORMATION_SCHEMA.COLUMNS \
         ORDER BY TABLE_SCHEMA, TABLE_NAME, ORDINAL_POSITION",
        2000,
    )?;
    let mut out: Vec<SchemaTable> = Vec::new();
    for r in rows {
        if r.len() < 2 { continue; }
        let tname = &r[0];
        let cname = &r[1];
        if let Some(last) = out.last_mut().filter(|t| &t.name == tname) {
            last.columns.push(cname.clone());
        } else {
            out.push(SchemaTable { name: tname.clone(), columns: vec![cname.clone()] });
        }
    }
    Ok(out)
}

fn mssql_run_query(cfg: &DataSourceConfig, password: &str, sql: &str, max_rows: usize) -> ExternalDataset {
    match mssql_exec_rows(cfg, password, sql, max_rows) {
        Ok((columns, rows)) => {
            let msg = format!("SQL Server: {} row(s) returned", rows.len());
            ExternalDataset {
                source_name: cfg.name.clone(),
                table_name: String::new(),
                columns,
                rows,
                message: msg,
                error: None,
            }
        }
        Err(e) => ExternalDataset::err(&cfg.name, e),
    }
}

// ── 5) Windows ODBC (Oracle, Access, DB2, Snowflake, SAP, etc.) ──────────────

#[cfg_attr(not(feature = "odbc"), allow(dead_code))]
fn odbc_conn_string(cfg: &DataSourceConfig, password: &str) -> String {
    let mut cs = cfg.target.trim().to_string();
    if !cfg.username.is_empty() && !cs.to_ascii_uppercase().contains("UID=") {
        if !cs.ends_with(';') { cs.push(';'); }
        cs.push_str(&format!("UID={};", cfg.username));
    }
    if !password.is_empty() && !cs.to_ascii_uppercase().contains("PWD=") {
        if !cs.ends_with(';') { cs.push(';'); }
        cs.push_str(&format!("PWD={password};"));
    }
    cs
}

#[cfg(not(feature = "odbc"))]
const ODBC_DISABLED: &str = "ODBC support isn't in this build. Install unixODBC (omarchy pkg add unixodbc) and rebuild with the `odbc` feature.";

#[cfg(not(feature = "odbc"))]
fn odbc_list_tables(_cfg: &DataSourceConfig, _password: &str) -> Result<Vec<SchemaTable>, String> {
    Err(ODBC_DISABLED.into())
}

#[cfg(not(feature = "odbc"))]
fn odbc_run_query(cfg: &DataSourceConfig, _password: &str, _sql: &str, _max_rows: usize) -> ExternalDataset {
    ExternalDataset::err(&cfg.name, ODBC_DISABLED)
}

#[cfg(feature = "odbc")]
fn odbc_list_tables(cfg: &DataSourceConfig, password: &str) -> Result<Vec<SchemaTable>, String> {
    use odbc_api::{ConnectionOptions, Environment};
    let env = Environment::new().map_err(|e| format!("ODBC init failed: {e}"))?;
    let cs = odbc_conn_string(cfg, password);
    let conn = env
        .connect_with_connection_string(&cs, ConnectionOptions::default())
        .map_err(|e| format!("ODBC connect failed: {e}"))?;
    let cursor = conn
        .tables("", "", "%", "TABLE,VIEW")
        .map_err(|e| format!("ODBC tables error: {e}"))?;
    let mut out = Vec::new();
    for item in cursor {
        let row = item.map_err(|e| format!("ODBC fetch error: {e}"))?;
        let schema = row.schema.as_str().ok().flatten().unwrap_or("");
        let name = row.table.as_str().ok().flatten().unwrap_or("");
        if !name.is_empty() {
            let full = if schema.is_empty() {
                name.to_string()
            } else {
                format!("{schema}.{name}")
            };
            out.push(SchemaTable { name: full, columns: Vec::new() });
        }
    }
    Ok(out)
}

#[cfg(feature = "odbc")]
fn odbc_run_query(cfg: &DataSourceConfig, password: &str, sql: &str, max_rows: usize) -> ExternalDataset {
    use odbc_api::{ConnectionOptions, Cursor, Environment, ResultSetMetadata, buffers::TextRowSet};
    let env = match Environment::new() {
        Ok(e) => e,
        Err(e) => return ExternalDataset::err(&cfg.name, format!("ODBC init failed: {e}")),
    };
    let cs = odbc_conn_string(cfg, password);
    let conn = match env.connect_with_connection_string(&cs, ConnectionOptions::default()) {
        Ok(c) => c,
        Err(e) => return ExternalDataset::err(&cfg.name, format!("ODBC connect failed: {e}")),
    };
    let mut cursor = match conn.execute(sql, (), None) {
        Ok(Some(c)) => c,
        Ok(None) => {
            return ExternalDataset {
                source_name: cfg.name.clone(),
                message: "Query returned no result set.".into(),
                ..Default::default()
            };
        }
        Err(e) => return ExternalDataset::err(&cfg.name, format!("ODBC query error: {e}")),
    };
    let columns: Vec<String> = cursor
        .column_names()
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default();
    let mut buf = match TextRowSet::for_cursor(64, &mut cursor, Some(1024)) {
        Ok(b) => b,
        Err(e) => return ExternalDataset::err(&cfg.name, format!("ODBC buffer error: {e}")),
    };
    let mut row_set = match cursor.bind_buffer(&mut buf) {
        Ok(rs) => rs,
        Err(e) => return ExternalDataset::err(&cfg.name, format!("ODBC bind error: {e}")),
    };
    let mut rows_out = Vec::new();
    while let Ok(Some(batch)) = row_set.fetch() {
        for r in 0..batch.num_rows() {
            if rows_out.len() >= max_rows {
                break;
            }
            let rvals: Vec<String> = (0..columns.len())
                .map(|c| batch.at_as_str(c, r).ok().flatten().unwrap_or("").to_string())
                .collect();
            rows_out.push(rvals);
        }
        if rows_out.len() >= max_rows {
            break;
        }
    }
    let msg = format!("ODBC: {} row(s) returned", rows_out.len());
    ExternalDataset {
        source_name: cfg.name.clone(),
        table_name: String::new(),
        columns,
        rows: rows_out,
        message: msg,
        error: None,
    }
}

// ── 6) REST JSON / CSV URL or Local File ─────────────────────────────────────

fn rest_or_file_load(target: &str, source_name: &str, max_rows: usize) -> ExternalDataset {
    let t = target.trim();
    if t.is_empty() {
        return ExternalDataset::err(source_name, "Enter a URL (https://...) or local JSON/CSV file path.");
    }
    let body = if t.starts_with("http://") || t.starts_with("https://") {
        match ureq::get(t).call() {
            Ok(mut resp) => match resp.body_mut().read_to_string() {
                Ok(s) => s,
                Err(e) => return ExternalDataset::err(source_name, format!("Failed reading HTTP body: {e}")),
            },
            Err(e) => return ExternalDataset::err(source_name, format!("HTTP request failed: {e}")),
        }
    } else {
        match std::fs::read_to_string(t) {
            Ok(s) => s,
            Err(e) => return ExternalDataset::err(source_name, format!("File read failed: {e}")),
        }
    };

    let trimmed = body.trim_start();
    if trimmed.starts_with('[') || trimmed.starts_with('{') {
        parse_json_dataset(&body, source_name, max_rows)
    } else {
        let parsed = parse_csv(&body);
        if parsed.is_empty() {
            return ExternalDataset::err(source_name, "Empty CSV data.");
        }
        let columns = parsed[0].clone();
        let rows: Vec<Vec<String>> = parsed.into_iter().skip(1).take(max_rows).collect();
        let msg = format!("CSV: {} row(s) loaded", rows.len());
        ExternalDataset {
            source_name: source_name.into(),
            table_name: source_name.into(),
            columns,
            rows,
            message: msg,
            error: None,
        }
    }
}

fn parse_json_dataset(body: &str, source_name: &str, max_rows: usize) -> ExternalDataset {
    let val: serde_json::Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(e) => return ExternalDataset::err(source_name, format!("Invalid JSON: {e}")),
    };
    let arr_opt = match &val {
        serde_json::Value::Array(a) => Some(a.as_slice()),
        serde_json::Value::Object(map) => ["data", "items", "results", "rows", "records"]
            .iter()
            .find_map(|k| map.get(*k).and_then(|v| v.as_array()).map(|a| a.as_slice())),
        _ => None,
    };
    let Some(arr) = arr_opt else {
        return ExternalDataset::err(source_name, "JSON must be an array of objects (or contain data/items/results/rows).");
    };
    let mut col_set = BTreeSet::new();
    for item in arr.iter().take(max_rows) {
        if let Some(obj) = item.as_object() {
            for k in obj.keys() {
                col_set.insert(k.clone());
            }
        }
    }
    let columns: Vec<String> = col_set.into_iter().collect();
    let mut rows = Vec::new();
    for item in arr.iter().take(max_rows) {
        let Some(obj) = item.as_object() else { continue };
        let rvals: Vec<String> = columns
            .iter()
            .map(|k| match obj.get(k) {
                Some(serde_json::Value::String(s)) => s.clone(),
                Some(serde_json::Value::Number(n)) => n.to_string(),
                Some(serde_json::Value::Bool(b)) => b.to_string(),
                Some(serde_json::Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            })
            .collect();
        rows.push(rvals);
    }
    let msg = format!("JSON: {} row(s) loaded", rows.len());
    ExternalDataset {
        source_name: source_name.into(),
        table_name: source_name.into(),
        columns,
        rows,
        message: msg,
        error: None,
    }
}

fn split_host_port(target: &str, default_port: u16) -> (String, u16) {
    let t = target.trim();
    if let Some((h, p)) = t.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return (h.to_string(), port);
        }
    }
    (if t.is_empty() { "localhost".into() } else { t.to_string() }, default_port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_in_memory_and_temp_file_query_work() {
        let dir = std::env::temp_dir().join(format!("ns_db_test_{}.sqlite", std::process::id()));
        {
            let conn = rusqlite::Connection::open(&dir).unwrap();
            conn.execute("CREATE TABLE sales (region TEXT, amount REAL)", []).unwrap();
            conn.execute("INSERT INTO sales VALUES ('North', 1200.5), ('South', 850.0)", []).unwrap();
        }
        let cfg = DataSourceConfig {
            id: 1,
            name: "Test SQLite".into(),
            kind: DataSourceKind::Sqlite,
            target: dir.to_string_lossy().into_owned(),
            ..DataSourceConfig::default_new(1, DataSourceKind::Sqlite)
        };
        let dummy = Sheet::new(1, "S", "Now");
        let tables = list_tables(&cfg, "", &dummy).unwrap();
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].name, "sales");
        assert_eq!(tables[0].columns, vec!["region", "amount"]);

        let ds = run_query(&cfg, "", "SELECT region, amount FROM sales ORDER BY amount DESC", &dummy);
        assert!(ds.error.is_none());
        assert_eq!(ds.rows.len(), 2);
        assert_eq!(ds.rows[0][0], "North");

        // Write statement blocked
        let blocked = run_query(&cfg, "", "DROP TABLE sales", &dummy);
        assert!(blocked.error.is_some());

        // Virtual sheet adapter feeds Report Writer directly
        let vs = dataset_to_virtual_sheet(&ds, 999);
        assert_eq!(vs.display_text(crate::formula::CellPos::new(0, 1)), "North");

        let _ = std::fs::remove_file(dir);
    }

    #[test]
    fn json_parser_and_read_only_guard() {
        let ds = parse_json_dataset(r#"{"data":[{"city":"Lisbon","cost":100},{"city":"Porto","cost":200}]}"#, "API", 10);
        assert!(ds.error.is_none());
        assert_eq!(ds.columns, vec!["city", "cost"]);
        assert_eq!(ds.rows.len(), 2);
        assert!(validate_read_only_sql("DELETE FROM t").is_err());
        assert!(validate_read_only_sql("-- hi\nSELECT * FROM t").is_ok());
    }
}
