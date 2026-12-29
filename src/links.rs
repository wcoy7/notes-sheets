//! Cross-document `[[wiki link]]` extraction and backlink lookup across the binder.

use crate::model::{Sheet, Workbook};

/// Extracts all unique `[[Target]]` link names from `text` in order of appearance.
pub fn extract_wiki_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else { break };
        let inner = after[..end].trim();
        let target = inner.split('|').next().unwrap_or("").trim();
        if !target.is_empty() && !out.iter().any(|existing: &String| existing.eq_ignore_ascii_case(target)) {
            out.push(target.to_string());
        }
        rest = &after[end + 2..];
    }
    out
}

fn sheet_searchable_text(sheet: &Sheet) -> String {
    let mut buf = String::new();
    if let Some(note) = &sheet.note {
        buf.push_str(&note.markdown);
    } else if let Some(deck) = &sheet.deck {
        for s in &deck.slides {
            buf.push_str(&s.title);
            buf.push(' ');
            buf.push_str(&s.body);
            buf.push(' ');
            buf.push_str(&s.notes);
            buf.push(' ');
        }
    } else if let Some(cards) = &sheet.cards {
        for c in &cards.cards {
            buf.push_str(&c.front);
            buf.push(' ');
            buf.push_str(&c.back);
            buf.push(' ');
        }
    } else if let Some(kb) = &sheet.kanban {
        for c in &kb.cards {
            buf.push_str(&c.title);
            buf.push(' ');
            buf.push_str(&c.summary);
            buf.push(' ');
            if !c.linked_doc_title.is_empty() {
                buf.push_str(&format!("[[{}]] ", c.linked_doc_title));
            }
        }
    } else if let Some(cal) = &sheet.calendar {
        for ev in &cal.events {
            buf.push_str(&ev.title);
            buf.push(' ');
        }
    } else if let Some(cv) = &sheet.canvas {
        for n in &cv.nodes {
            buf.push_str(&n.text);
            buf.push(' ');
        }
    }
    buf
}

/// Returns `(sheet_id, title)` for every binder item whose text contains `[[<target_title>]]`.
pub fn backlinks_to(wb: &Workbook, target_title: &str) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for sheet in &wb.sheets {
        if sheet.title.eq_ignore_ascii_case(target_title) {
            continue;
        }
        let links = extract_wiki_links(&sheet_searchable_text(sheet));
        if links.iter().any(|l| l.eq_ignore_ascii_case(target_title)) {
            out.push((sheet.id, sheet.title.clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_deduplicates_wiki_links() {
        let links = extract_wiki_links("See [[Monthly Budget]] and [[Project Plan|plan]] plus [[monthly budget]].");
        assert_eq!(links, vec!["Monthly Budget", "Project Plan"]);
    }
}
