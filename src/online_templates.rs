//! Community Online Templates client backed by the `templates` branch on GitHub.

use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Receiver, Sender, channel};

const BASE_RAW_URL: &str = "https://raw.githubusercontent.com/wcoy7/omabinder/templates/";
const INDEX_URL: &str = "https://raw.githubusercontent.com/wcoy7/omabinder/templates/index.json";
const USER_AGENT: &str = concat!("omabinder/", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnlineTemplate {
    pub id: String,
    pub name: String,
    pub category: String,
    pub author: String,
    pub kind: String,
    pub description: String,
    pub file: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OnlineTemplateCatalog {
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    pub templates: Vec<OnlineTemplate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnlineTemplateStatus {
    Idle,
    Loading,
    Loaded(Vec<OnlineTemplate>),
    Installing(String),
    Error(String),
}

pub enum OnlineTemplateMsg {
    Refresh,
    Install(OnlineTemplate),
}

pub enum OnlineTemplateEvent {
    Status(OnlineTemplateStatus),
    Downloaded { entry: OnlineTemplate, body: String },
}

pub struct OnlineTemplateHandle {
    pub tx: Sender<OnlineTemplateMsg>,
    pub rx: Receiver<OnlineTemplateEvent>,
}

pub fn validate_template_path(path: &str) -> bool {
    path.starts_with("templates/")
        && !path.contains("..")
        && !path.contains('\\')
        && !path.chars().any(char::is_whitespace)
}

pub fn start(waker: rune::Waker) -> OnlineTemplateHandle {
    let (tx, inbox) = channel::<OnlineTemplateMsg>();
    let (ev_tx, rx) = channel::<OnlineTemplateEvent>();
    std::thread::spawn(move || {
        while let Ok(msg) = inbox.recv() {
            match msg {
                OnlineTemplateMsg::Refresh => {
                    let _ = ev_tx.send(OnlineTemplateEvent::Status(OnlineTemplateStatus::Loading));
                    waker();
                    match fetch_catalog() {
                        Ok(list) => {
                            let _ = ev_tx.send(OnlineTemplateEvent::Status(
                                OnlineTemplateStatus::Loaded(list),
                            ));
                        }
                        Err(err) => {
                            let _ = ev_tx.send(OnlineTemplateEvent::Status(
                                OnlineTemplateStatus::Error(err),
                            ));
                        }
                    }
                    waker();
                }
                OnlineTemplateMsg::Install(entry) => {
                    let _ = ev_tx.send(OnlineTemplateEvent::Status(
                        OnlineTemplateStatus::Installing(entry.name.clone()),
                    ));
                    waker();
                    match fetch_template_body(&entry.file) {
                        Ok(body) => {
                            let _ = ev_tx.send(OnlineTemplateEvent::Downloaded { entry, body });
                        }
                        Err(err) => {
                            let _ = ev_tx.send(OnlineTemplateEvent::Status(
                                OnlineTemplateStatus::Error(err),
                            ));
                        }
                    }
                    waker();
                }
            }
        }
    });
    OnlineTemplateHandle { tx, rx }
}

fn fetch_catalog() -> Result<Vec<OnlineTemplate>, String> {
    let body = ureq::get(INDEX_URL)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Could not fetch online templates: {e}"))?
        .into_body()
        .read_to_string()
        .map_err(|e| format!("Could not read templates catalog: {e}"))?;
    let catalog: OnlineTemplateCatalog = serde_json::from_str(&body)
        .map_err(|e| format!("Invalid templates catalog JSON: {e}"))?;
    if catalog.schema_version != 1 {
        return Err("Unsupported online templates catalog version.".into());
    }
    Ok(catalog
        .templates
        .into_iter()
        .filter(|t| validate_template_path(&t.file))
        .collect())
}

fn fetch_template_body(rel_path: &str) -> Result<String, String> {
    if !validate_template_path(rel_path) {
        return Err("Refusing unsafe template path.".into());
    }
    let url = format!("{BASE_RAW_URL}{rel_path}");
    ureq::get(&url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Could not download template: {e}"))?
        .into_body()
        .read_to_string()
        .map_err(|e| format!("Could not read template body: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_template_paths() {
        assert!(validate_template_path("templates/meeting-notes.md"));
        assert!(validate_template_path("templates/pitch-deck.json"));
        assert!(!validate_template_path("../Cargo.toml"));
        assert!(!validate_template_path("templates/../secret.json"));
        assert!(!validate_template_path("https://evil.example/x.md"));
    }

    #[test]
    fn parses_catalog_json() {
        let json = r#"{"schemaVersion":1,"templates":[{"id":"a","name":"Test","category":"Work","author":"me","kind":"note","description":"desc","file":"templates/a.md"}]}"#;
        let cat: OnlineTemplateCatalog = serde_json::from_str(json).unwrap();
        assert_eq!(cat.schema_version, 1);
        assert_eq!(cat.templates.len(), 1);
        assert_eq!(cat.templates[0].kind, "note");
    }
}
