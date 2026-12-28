//! Cross-platform AI agent discovery, bundled SKILL.md installer, CLI helpers,
//! and lightweight JSON-RPC 2.0 MCP server over stdio (zero external crates).

use crate::cards::FlashCardDeck;
use crate::deck::SlideDeck;
use crate::model::{Sheet, Workbook};
use crate::note::Note;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::Command;

pub const BUNDLED_SKILL_MD: &str = include_str!("../skills/omabinder/SKILL.md");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedAgent {
    pub id: String,
    pub label: String,
    pub binary: String,
}

const KNOWN_AGENTS: &[(&str, &str, &str)] = &[
    ("claude", "Claude Code", "claude"),
    ("codex", "Codex CLI", "codex"),
    ("gemini", "Gemini CLI", "gemini"),
    ("aider", "Aider", "aider"),
    ("opencode", "OpenCode", "opencode"),
    ("llm", "LLM CLI", "llm"),
    ("ollama", "Ollama", "ollama"),
];

pub fn detect_agents() -> Vec<DetectedAgent> {
    let mut found = Vec::new();
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    let dirs: Vec<PathBuf> = std::env::split_paths(&path_var).collect();
    for &(id, label, bin) in KNOWN_AGENTS {
        let exe_name = if cfg!(target_os = "windows") {
            format!("{bin}.exe")
        } else {
            bin.to_string()
        };
        let exists = dirs.iter().any(|d| {
            let p = d.join(&exe_name);
            p.is_file() || (cfg!(target_os = "windows") && d.join(format!("{bin}.cmd")).is_file())
        });
        if exists {
            found.push(DetectedAgent {
                id: id.to_string(),
                label: label.to_string(),
                binary: exe_name,
            });
        }
    }
    found
}

pub fn install_bundled_skill() -> Result<PathBuf, String> {
    let home = crate::platform::home_dir()
        .ok_or_else(|| "Could not locate home directory.".to_string())?;
    let dir = home.join(".agents").join("skills").join("omabinder");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create skills directory: {e}"))?;
    let dest = dir.join("SKILL.md");
    if let Ok(meta) = std::fs::symlink_metadata(&dest) {
        if meta.file_type().is_symlink() {
            return Err("Refusing to overwrite symlink at SKILL.md.".into());
        }
    }
    std::fs::write(&dest, BUNDLED_SKILL_MD)
        .map_err(|e| format!("Could not write SKILL.md: {e}"))?;
    Ok(dest)
}

pub fn build_context_prompt(sheet: &Sheet, instruction: &str) -> String {
    let (kind, body) = if let Some(note) = &sheet.note {
        ("Markdown Note", note.markdown.clone())
    } else if let Some(deck) = &sheet.deck {
        (
            "Slide Deck",
            serde_json::to_string_pretty(deck).unwrap_or_default(),
        )
    } else if let Some(cards) = &sheet.cards {
        (
            "Flash Cards",
            serde_json::to_string_pretty(cards).unwrap_or_default(),
        )
    } else {
        let mut preview = String::new();
        for (pos, cell) in sheet.cells.iter().take(60) {
            preview.push_str(&format!("{}: {}\n", pos.a1(), cell.raw));
        }
        ("Spreadsheet", preview)
    };
    format!(
        "You are helping inside Omabinder.\nItem type: {kind}\nTitle: {}\n\nCurrent content:\n{body}\n\nUser request: {instruction}",
        sheet.title
    )
}

pub fn run_agent_prompt(binary: &str, prompt: &str) -> Result<String, String> {
    let args: Vec<&str> = if binary.starts_with("claude") {
        vec!["-p", prompt]
    } else if binary.starts_with("ollama") {
        vec!["run", "llama3.2", prompt]
    } else {
        vec![prompt]
    };
    let output = Command::new(binary)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to run {binary}: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("{binary} exited with status {}", output.status)
        } else {
            err
        });
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(if text.is_empty() {
        "Agent completed with no output.".into()
    } else {
        text
    })
}

fn sheet_kind(sheet: &Sheet) -> &'static str {
    if sheet.is_note() {
        "note"
    } else if sheet.is_deck() {
        "deck"
    } else if sheet.is_cards() {
        "cards"
    } else {
        "sheet"
    }
}

/// Handles headless CLI flags (`--list`, `--agents`, `--install-skill`, `--mcp`).
/// Returns `true` when the CLI flag was handled and the GUI should not launch.
pub fn maybe_run_cli(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--install-skill") {
        match install_bundled_skill() {
            Ok(p) => println!("Installed Omabinder skill to {}", p.display()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return true;
    }
    if args.iter().any(|a| a == "--agents") {
        let agents = detect_agents();
        println!(
            "{}",
            serde_json::to_string_pretty(
                &agents
                    .iter()
                    .map(|a| json!({"id": a.id, "label": a.label, "binary": a.binary}))
                    .collect::<Vec<_>>()
            )
            .unwrap_or_else(|_| "[]".into())
        );
        return true;
    }
    if args.iter().any(|a| a == "--list") {
        let wb = Workbook::load_from_disk().unwrap_or_else(|| crate::samples::default_workbook());
        let items: Vec<Value> = wb
            .sheets
            .iter()
            .map(|s| json!({"id": s.id, "kind": sheet_kind(s), "title": s.title, "preview": s.preview_text()}))
            .collect();
        println!("{}", serde_json::to_string_pretty(&items).unwrap_or_else(|_| "[]".into()));
        return true;
    }
    if args.iter().any(|a| a == "--mcp") {
        run_mcp_stdio();
        return true;
    }
    false
}

fn run_mcp_stdio() {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let mut wb = Workbook::load_from_disk().unwrap_or_else(|| crate::samples::default_workbook());
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if let Some(resp) = handle_mcp_request(&mut wb, &req) {
            if let Ok(text) = serde_json::to_string(&resp) {
                let _ = writeln!(stdout, "{text}");
                let _ = stdout.flush();
            }
        }
    }
}

pub fn handle_mcp_request(wb: &mut Workbook, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned()?;
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "omabinder", "version": env!("CARGO_PKG_VERSION") }
        }),
        "tools/list" => json!({
            "tools": [
                { "name": "omabinder_list_items", "description": "List all notes, sheets, decks, and flash card sets in the binder.", "inputSchema": { "type": "object", "properties": {} } },
                { "name": "omabinder_read_item", "description": "Read an item by numeric id.", "inputSchema": { "type": "object", "properties": { "id": { "type": "integer" } }, "required": ["id"] } },
                { "name": "omabinder_create_note", "description": "Create a new Markdown note.", "inputSchema": { "type": "object", "properties": { "title": { "type": "string" }, "markdown": { "type": "string" } }, "required": ["title", "markdown"] } },
                { "name": "omabinder_create_deck", "description": "Create a new slide deck presentation.", "inputSchema": { "type": "object", "properties": { "title": { "type": "string" } }, "required": ["title"] } },
                { "name": "omabinder_create_cards", "description": "Create a new flash card deck.", "inputSchema": { "type": "object", "properties": { "title": { "type": "string" } }, "required": ["title"] } },
                { "name": "omabinder_spell_check", "description": "Check spelling of supplied text.", "inputSchema": { "type": "object", "properties": { "text": { "type": "string" } }, "required": ["text"] } }
            ]
        }),
        "tools/call" => {
            let tool = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let payload = match tool {
                "omabinder_list_items" => {
                    let list: Vec<Value> = wb
                        .sheets
                        .iter()
                        .map(|s| json!({"id": s.id, "kind": sheet_kind(s), "title": s.title}))
                        .collect();
                    serde_json::to_string_pretty(&list).unwrap_or_else(|_| "[]".into())
                }
                "omabinder_read_item" => {
                    let target = args.get("id").and_then(Value::as_u64).unwrap_or(0);
                    wb.sheets
                        .iter()
                        .find(|s| s.id == target)
                        .and_then(|s| serde_json::to_string_pretty(s).ok())
                        .unwrap_or_else(|| "Item not found".into())
                }
                "omabinder_create_note" => {
                    let title = args.get("title").and_then(Value::as_str).unwrap_or("AI Note");
                    let md = args.get("markdown").and_then(Value::as_str).unwrap_or("");
                    let id = wb.add_sheet(title);
                    if let Some(s) = wb.sheets.iter_mut().find(|s| s.id == id) {
                        let mut n = Note::new();
                        n.markdown = md.to_string();
                        s.note = Some(n);
                        s.cells.clear();
                    }
                    wb.save_to_disk();
                    format!("Created note #{id}: {title}")
                }
                "omabinder_create_deck" => {
                    let title = args.get("title").and_then(Value::as_str).unwrap_or("AI Presentation");
                    let id = wb.add_sheet(title);
                    if let Some(s) = wb.sheets.iter_mut().find(|s| s.id == id) {
                        s.deck = Some(SlideDeck::new());
                        s.cells.clear();
                    }
                    wb.save_to_disk();
                    format!("Created slide deck #{id}: {title}")
                }
                "omabinder_create_cards" => {
                    let title = args.get("title").and_then(Value::as_str).unwrap_or("AI Flash Cards");
                    let id = wb.add_sheet(title);
                    if let Some(s) = wb.sheets.iter_mut().find(|s| s.id == id) {
                        s.cards = Some(FlashCardDeck::new());
                        s.cells.clear();
                    }
                    wb.save_to_disk();
                    format!("Created flash card deck #{id}: {title}")
                }
                "omabinder_spell_check" => {
                    let text = args.get("text").and_then(Value::as_str).unwrap_or("");
                    let issues = crate::spell::SpellChecker::new().check_text(text);
                    serde_json::to_string_pretty(
                        &issues
                            .iter()
                            .map(|i| json!({"word": i.word, "suggestions": i.suggestions}))
                            .collect::<Vec<_>>(),
                    )
                    .unwrap_or_else(|_| "[]".into())
                }
                _ => format!("Unknown tool: {tool}"),
            };
            json!({ "content": [{ "type": "text", "text": payload }] })
        }
        _ => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Unknown method: {method}") }
            }));
        }
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_skill_has_frontmatter_and_sections() {
        assert!(BUNDLED_SKILL_MD.starts_with("---\nname: omabinder\n"));
        assert!(BUNDLED_SKILL_MD.contains("BARCODE39"));
        assert!(BUNDLED_SKILL_MD.contains("--mcp"));
    }

    #[test]
    fn builds_context_prompt_for_note() {
        let mut sheet = Sheet::new(1, "Notes", "Just now");
        let mut n = Note::new();
        n.markdown = "# Hello".into();
        sheet.note = Some(n);
        let p = build_context_prompt(&sheet, "Summarize this");
        assert!(p.contains("Markdown Note"));
        assert!(p.contains("# Hello"));
        assert!(p.contains("Summarize this"));
    }

    #[test]
    fn mcp_initialize_and_tools_list() {
        let mut wb = crate::samples::default_workbook();
        let init = handle_mcp_request(&mut wb, &json!({"jsonrpc":"2.0","id":1,"method":"initialize"})).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "omabinder");
        let tools = handle_mcp_request(&mut wb, &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})).unwrap();
        let list = tools["result"]["tools"].as_array().unwrap();
        assert!(list.len() >= 6);
    }
}
