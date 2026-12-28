//! Lightweight pure-Rust spell checker with optional system dictionary loading.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellIssue {
    pub word: String,
    pub suggestions: Vec<String>,
}

pub struct SpellChecker {
    words: HashSet<String>,
}

const BUILTIN_WORDS: &[&str] = &[
    "a", "about", "above", "account", "across", "action", "active", "add", "after", "again",
    "all", "allow", "also", "always", "amount", "an", "and", "another", "answer", "any", "app",
    "are", "area", "as", "at", "auto", "average", "back", "backup", "balance", "barcode", "be",
    "because", "been", "before", "below", "between", "binder", "blank", "block", "bold", "book",
    "both", "budget", "build", "bullet", "but", "by", "can", "cancel", "card", "cards", "category",
    "cell", "cells", "change", "chart", "charts", "check", "checkbox", "checklist", "choose",
    "clear", "click", "close", "cloud", "code", "color", "colour", "column", "columns", "command",
    "common", "complete", "config", "copy", "correct", "count", "create", "csv", "current", "data",
    "date", "debt", "deck", "default", "delete", "design", "desktop", "details", "dialog",
    "document", "documents", "does", "done", "down", "download", "draft", "duplicate", "each",
    "edit", "editor", "email", "empty", "enable", "end", "enter", "entry", "error", "every",
    "excel", "export", "false", "fast", "feature", "features", "field", "file", "files", "filter",
    "find", "first", "fitness", "flash", "flip", "folder", "folders", "font", "footer", "for",
    "format", "formula", "formulas", "found", "from", "front", "full", "function", "functions",
    "gallery", "get", "github", "go", "good", "got", "grid", "group", "habit", "has", "have",
    "header", "heading", "headings", "help", "here", "hidden", "hide", "home", "how", "html",
    "icon", "id", "if", "image", "images", "import", "in", "income", "index", "info", "input",
    "insert", "install", "into", "invoice", "is", "it", "italic", "item", "items", "its", "json",
    "just", "keep", "key", "keys", "label", "last", "layout", "left", "license", "like", "line",
    "link", "linux", "lisbon", "list", "lists", "load", "local", "lookup", "macos", "main", "make",
    "many", "markdown", "match", "max", "menu", "merge", "min", "mode", "monthly", "more", "move",
    "much", "must", "my", "name", "native", "new", "next", "no", "none", "not", "note", "notes",
    "now", "number", "numbers", "of", "off", "ok", "omabinder", "omarchy", "on", "one", "only",
    "open", "option", "options", "or", "order", "other", "our", "out", "over", "page", "pages",
    "paste", "path", "payoff", "plan", "please", "point", "points", "present", "presentation",
    "presenter", "prev", "preview", "print", "product", "project", "prompt", "pull", "push",
    "qr", "query", "question", "quick", "quote", "read", "ready", "receive", "recent", "record",
    "redo", "refresh", "release", "releases", "remove", "rename", "reorder", "report", "reports",
    "reset", "restore", "result", "review", "ribbon", "right", "row", "rows", "rule", "run",
    "rust", "same", "save", "savings", "scale", "screen", "search", "second", "section", "see",
    "select", "selected", "selection", "separate", "set", "settings", "setup", "share", "shared",
    "sheet", "sheets", "shift", "shortcut", "show", "shuffle", "sidebar", "simple", "size",
    "skin", "slide", "slides", "smart", "so", "some", "sort", "source", "sources", "space",
    "speaker", "spell", "spelling", "spreadsheet", "spreadsheets", "sql", "sqlite", "start",
    "state", "statement", "status", "stop", "study", "style", "styles", "subtitle", "sum",
    "summary", "sync", "system", "tab", "table", "tables", "tag", "task", "tasks", "template",
    "templates", "test", "text", "than", "that", "the", "their", "them", "theme", "themes",
    "then", "there", "these", "they", "this", "those", "three", "through", "time", "title", "to",
    "today", "toggle", "too", "toolbar", "top", "total", "tracker", "trip", "true", "two", "type",
    "underline", "undo", "up", "update", "updates", "url", "use", "user", "using", "valid",
    "value", "values", "version", "view", "was", "we", "well", "were", "what", "when", "where",
    "which", "while", "who", "will", "window", "windows", "with", "word", "words", "work",
    "workbook", "write", "writer", "year", "yes", "you", "your", "zoom",
];

impl Default for SpellChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl SpellChecker {
    pub fn new() -> Self {
        let mut words: HashSet<String> = BUILTIN_WORDS.iter().map(|w| (*w).to_string()).collect();
        for dict in ["/usr/share/dict/words", "/usr/share/dict/american-english"] {
            if Path::new(dict).is_file() {
                if let Ok(content) = std::fs::read_to_string(dict) {
                    for line in content.lines() {
                        let w = line.trim().to_ascii_lowercase();
                        if !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphabetic()) {
                            words.insert(w);
                        }
                    }
                }
                break;
            }
        }
        Self { words }
    }

    pub fn builtin_only() -> Self {
        let words: HashSet<String> = BUILTIN_WORDS.iter().map(|w| (*w).to_string()).collect();
        Self { words }
    }

    pub fn is_known(&self, word: &str) -> bool {
        if word.len() <= 1 || !word.bytes().all(|b| b.is_ascii_alphabetic()) {
            return true;
        }
        let lower = word.to_ascii_lowercase();
        if self.words.contains(&lower) {
            return true;
        }
        if let Some(stem) = lower.strip_suffix('s') {
            if self.words.contains(stem) {
                return true;
            }
        }
        false
    }

    pub fn suggest(&self, word: &str, max: usize) -> Vec<String> {
        let lower = word.to_ascii_lowercase();
        let mut scored: Vec<(usize, &str)> = Vec::new();
        for dict_word in &self.words {
            let len_diff = dict_word.len().abs_diff(lower.len());
            if len_diff > 2 {
                continue;
            }
            let d = damerau_levenshtein(&lower, dict_word);
            if d > 0 && d <= 2 {
                scored.push((d, dict_word.as_str()));
            }
        }
        scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        scored
            .into_iter()
            .take(max)
            .map(|(_, w)| w.to_string())
            .collect()
    }

    pub fn check_text(&self, text: &str) -> Vec<SpellIssue> {
        let mut seen = BTreeSet::new();
        let mut issues = Vec::new();
        for raw in text.split(|c: char| !c.is_ascii_alphabetic()) {
            if raw.len() <= 1 {
                continue;
            }
            let lower = raw.to_ascii_lowercase();
            if seen.contains(&lower) {
                continue;
            }
            if !self.is_known(raw) {
                seen.insert(lower);
                let suggestions = self.suggest(raw, 3);
                issues.push(SpellIssue {
                    word: raw.to_string(),
                    suggestions,
                });
            }
        }
        issues
    }
}

fn damerau_levenshtein(a: &str, b: &str) -> usize {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let (m, n) = (ab.len(), bb.len());
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            let cost = usize::from(ab[i - 1] != bb[j - 1]);
            let mut best = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && ab[i - 1] == bb[j - 2] && ab[i - 2] == bb[j - 1] {
                best = best.min(dp[i - 2][j - 2] + 1);
            }
            dp[i][j] = best;
        }
    }
    dp[m][n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_misspellings_and_suggests_corrections() {
        let checker = SpellChecker::builtin_only();
        let issues = checker.check_text("Check teh spelling to recieve a good result");
        let words: Vec<&str> = issues.iter().map(|i| i.word.as_str()).collect();
        assert!(words.contains(&"teh"));
        assert!(words.contains(&"recieve"));
        let teh = issues.iter().find(|i| i.word == "teh").unwrap();
        assert!(teh.suggestions.iter().any(|s| s == "the"));
        let recieve = issues.iter().find(|i| i.word == "recieve").unwrap();
        assert!(recieve.suggestions.iter().any(|s| s == "receive"));
    }
}
