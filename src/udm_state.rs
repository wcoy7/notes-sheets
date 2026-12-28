//! `AppState` methods for Unified Data Model (UDM / ER Diagram) documents.

use crate::state::AppState;
use crate::udm::{self, UdmColumn, UdmDiagram, UdmTable};

impl AppState {
    pub fn active_is_udm(&self) -> bool {
        self.workbook.active().is_udm()
    }

    pub fn udm_scan_sqlite_file(&mut self) {
        let Ok(Some(path)) = crate::platform::pick_file(
            "Scan SQLite Database",
            &[("SQLite DB", &["db", "sqlite", "sqlite3"])],
        ) else {
            return;
        };
        match udm::scan_sqlite_path(&path) {
            Ok(diagram) => {
                let msg = format!("Scanned {} tables and {} relations", diagram.tables.len(), diagram.relations.len());
                self.workbook.active_mut().udm = Some(diagram);
                self.persist();
                self.status_toast = Some(msg);
            }
            Err(err) => self.status_toast = Some(err),
        }
    }

    pub fn udm_scan_sql_file(&mut self) {
        let Ok(Some(path)) = crate::platform::pick_file(
            "Scan SQL Schema (PostgreSQL / MySQL / SQL Server / SQLite)",
            &[("SQL", &["sql", "ddl", "txt"])],
        ) else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.status_toast = Some("Could not read SQL file".into());
            return;
        };
        let label = path.file_name().and_then(|n| n.to_str()).unwrap_or("schema.sql");
        let diagram = udm::scan_sql_ddl_text(&text, label);
        let msg = format!("Scanned {} tables and {} relations from {label}", diagram.tables.len(), diagram.relations.len());
        self.workbook.active_mut().udm = Some(diagram);
        self.persist();
        self.status_toast = Some(msg);
    }

    pub fn udm_scan_csv_file(&mut self) {
        let Ok(Some(path)) = crate::platform::pick_file(
            "Scan CSV File into UDM Table",
            &[("CSV / TSV", &["csv", "tsv", "txt"])],
        ) else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.status_toast = Some("Could not read CSV file".into());
            return;
        };
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("csv_table");
        match udm::scan_csv(stem, &text) {
            Ok(table) => {
                let d = self.workbook.active_mut().udm.get_or_insert_with(UdmDiagram::default);
                d.tables.push(table);
                d.source_label = format!("Added {stem}");
                d.infer_relations_by_name();
                d.auto_layout();
                self.persist();
                self.status_toast = Some(format!("Added table \"{stem}\" from CSV"));
            }
            Err(err) => self.status_toast = Some(err),
        }
    }

    pub fn udm_add_table(&mut self) {
        let d = self.workbook.active_mut().udm.get_or_insert_with(UdmDiagram::default);
        let n = d.tables.len() + 1;
        d.tables.push(UdmTable {
            name: format!("table_{n}"),
            columns: vec![
                UdmColumn { name: "id".into(), data_type: "INTEGER".into(), is_pk: true, is_fk: false, nullable: false },
                UdmColumn { name: "name".into(), data_type: "TEXT".into(), is_pk: false, is_fk: false, nullable: true },
            ],
            x: 0.0,
            y: 0.0,
        });
        d.auto_layout();
        self.persist();
    }

    pub fn udm_auto_layout(&mut self) {
        if let Some(d) = self.workbook.active_mut().udm.as_mut() {
            d.infer_relations_by_name();
            d.auto_layout();
            self.persist();
            self.status_toast = Some("Auto-laid out UDM diagram".into());
        }
    }

    pub fn udm_export_svg(&mut self) {
        let Some(d) = self.workbook.active().udm.as_ref() else { return };
        let svg = d.to_svg();
        let fname = format!("{}.svg", self.workbook.active().title.replace(' ', "-").to_lowercase());
        let Ok(Some(dir)) = crate::platform::pick_folder("Export UDM SVG to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, svg) {
            Ok(()) => self.status_toast = Some(format!("Exported SVG diagram to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }

    pub fn udm_export_mermaid(&mut self) {
        let Some(d) = self.workbook.active().udm.as_ref() else { return };
        let mmd = d.to_mermaid();
        let fname = format!("{}.mmd", self.workbook.active().title.replace(' ', "-").to_lowercase());
        let Ok(Some(dir)) = crate::platform::pick_folder("Export Mermaid ER Diagram to folder") else {
            return;
        };
        let path = dir.join(fname);
        match std::fs::write(&path, mmd) {
            Ok(()) => self.status_toast = Some(format!("Exported Mermaid ER diagram to {}", path.display())),
            Err(e) => self.status_toast = Some(format!("Export failed: {e}")),
        }
    }
}
