//! Notes: rich Markdown documents that live in the sidebar beside spreadsheets.
//!
//! A note is stored as Markdown (`Note::markdown`), with pasted images embedded in the note
//! itself (`Note::images`, referenced from the Markdown as `![alt](img:ID)`) so a note syncs
//! and exports as one piece. Font choices Markdown has no syntax for (family, size, colour)
//! are written as inline HTML spans, `<span style="font-family:…; font-size:…pt; color:#…">`,
//! which common Markdown renderers also honour.
//!
//! While a note is open it is edited as a rich [`TextEdit`]: marks carry bold, italic,
//! underline, strike, code, links and colour, blocks carry headings, lists, quotes, code and
//! rules, image pills carry images, and a parallel list of [`FontRun`]s carries per-range
//! font family and size. [`to_edit`] and [`from_edit`] convert between the two.

use rune::{Block, Mark, MarkRange, TextEdit};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Prefix of the pill id an inline image carries in the editor (`img:ID`).
pub const IMG_PREFIX: &str = "img:";
/// The text an image pill holds in the editor: the object replacement character.
pub const IMG_LABEL: &str = "\u{FFFC}";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// The note's content as Markdown.
    pub markdown: String,
    /// Embedded images by id.
    #[serde(default)]
    pub images: BTreeMap<String, NoteImage>,
    /// Whole-note typography.
    #[serde(default)]
    pub style: NoteStyle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteImage {
    /// MIME type of `data` (`image/png`, `image/jpeg`, …).
    pub mime: String,
    /// The image file's bytes, base64-encoded.
    pub data: String,
    /// Natural size in pixels.
    pub w: u32,
    pub h: u32,
    /// Width the image is shown at, in points (`None`: natural size, capped to the page).
    #[serde(default)]
    pub width_pt: Option<f32>,
}

impl NoteImage {
    pub fn bytes(&self) -> Vec<u8> {
        b64_decode(&self.data)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteStyle {
    /// Body font family (`None`: the app's UI font).
    #[serde(default)]
    pub family: Option<String>,
    /// Body size in points.
    pub size: f32,
    /// Line height as a multiple of the size.
    #[serde(default = "default_line_height")]
    pub line_height: f32,
    /// Maximum text column width in points (`None`: full width).
    #[serde(default = "default_page_width")]
    pub page_width: Option<f32>,
}

fn default_line_height() -> f32 {
    1.45
}
fn default_page_width() -> Option<f32> {
    Some(760.0)
}

impl Default for NoteStyle {
    fn default() -> Self {
        Self { family: None, size: 15.0, line_height: default_line_height(), page_width: default_page_width() }
    }
}

/// A byte range of the editor's text with its own font family and/or size.
#[derive(Clone, Debug, PartialEq)]
pub struct FontRun {
    pub start: usize,
    pub end: usize,
    pub family: Option<String>,
    pub size: Option<f32>,
}

impl Note {
    pub fn new() -> Self {
        Self { markdown: String::new(), images: BTreeMap::new(), style: NoteStyle::default() }
    }

    /// A short plain-text preview for the sidebar.
    pub fn preview(&self) -> String {
        // Only the start matters: parse the first lines, not the whole note.
        let mut head = &self.markdown[..];
        if head.len() > 800 {
            let mut cut = 800;
            while !head.is_char_boundary(cut) {
                cut -= 1;
            }
            head = &head[..head[..cut].rfind('\n').unwrap_or(cut)];
        }
        let doc = parse_markdown(head);
        let mut out = String::new();
        for line in doc.text.lines() {
            let line = line.replace(IMG_LABEL, "").trim().to_string();
            if line.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push_str(" · ");
            }
            out.push_str(&line);
            if out.chars().count() > 80 {
                break;
            }
        }
        if out.is_empty() { "Empty note".into() } else { out }
    }

    /// Plain text of the note, for search.
    pub fn plain_text(&self) -> String {
        to_edit(self).0.text.replace(IMG_LABEL, "")
    }

    /// Adds image bytes and returns the id to reference them by (the same bytes get the same id).
    pub fn add_image(&mut self, bytes: &[u8], mime: &str, size: (u32, u32)) -> String {
        let id = format!("{:016x}", fnv1a(bytes));
        self.images.entry(id.clone()).or_insert_with(|| NoteImage {
            mime: mime.to_string(),
            data: b64_encode(bytes),
            w: size.0,
            h: size.1,
            width_pt: None,
        });
        id
    }

    /// Drops images no longer referenced by the Markdown.
    pub fn prune_images(&mut self) {
        let md = &self.markdown;
        self.images.retain(|id, _| md.contains(&format!("({IMG_PREFIX}{id}")));
    }
}

/// Builds a fresh rich editor for `note`, and the font runs that go with it.
pub fn to_edit(note: &Note) -> (TextEdit, Vec<FontRun>) {
    let doc = parse_markdown(&note.markdown);
    let edit = TextEdit::from_parts(doc.text, doc.marks, doc.blocks).rich().allow_color(true);
    (edit, doc.fonts)
}

/// Writes the editor's content back to Markdown.
pub fn from_edit(edit: &TextEdit, fonts: &[FontRun]) -> String {
    write_markdown(&edit.text, edit.marks(), edit.blocks(), fonts)
}

// ───────────────────────────── Markdown writer ─────────────────────────────

#[derive(Clone, Debug, Default, PartialEq)]
struct Attrs {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    code: bool,
    link: Option<String>,
    color: Option<String>,
    family: Option<String>,
    size: Option<f32>,
    image: Option<String>,
}

impl Attrs {
    fn span_style(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(f) = &self.family {
            parts.push(format!("font-family:'{}'", f.replace('\'', "")));
        }
        if let Some(sz) = self.size {
            parts.push(format!("font-size:{}pt", trim_num(sz)));
        }
        if let Some(c) = &self.color {
            parts.push(format!("color:{c}"));
        }
        if parts.is_empty() { None } else { Some(parts.join("; ")) }
    }
}

fn trim_num(v: f32) -> String {
    let s = format!("{v:.1}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn attrs_at(pos: usize, marks: &[MarkRange], fonts: &[FontRun]) -> Attrs {
    let mut a = Attrs::default();
    for m in marks {
        if m.start <= pos && pos < m.end {
            match &m.mark {
                Mark::Bold => a.bold = true,
                Mark::Italic => a.italic = true,
                Mark::Underline => a.underline = true,
                Mark::Strike => a.strike = true,
                Mark::Code => a.code = true,
                Mark::Link(u) => a.link = Some(u.clone()),
                Mark::Color(c) => a.color = Some(c.clone()),
                Mark::Pill(id) => a.image = Some(id.clone()),
                _ => {}
            }
        }
    }
    for f in fonts {
        if f.start <= pos && pos < f.end {
            if f.family.is_some() {
                a.family = f.family.clone();
            }
            if f.size.is_some() {
                a.size = f.size;
            }
        }
    }
    a
}

fn escape_inline(s: &str, at_line_start: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, ch) in s.char_indices() {
        match ch {
            '\\' | '*' | '_' | '`' | '[' | ']' | '<' | '>' | '~' | '|' => {
                out.push('\\');
                out.push(ch);
            }
            '#' | '-' | '+' if at_line_start && i == 0 => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    // "1. " at the start of a paragraph would turn into a list.
    if at_line_start {
        let digits = out.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && matches!(out[digits..].chars().next(), Some('.') | Some(')')) {
            out.insert(digits, '\\');
        }
    }
    out
}

/// Markdown for one line's inline content, `start..end` of `text`.
fn write_inline(text: &str, start: usize, end: usize, marks: &[MarkRange], fonts: &[FontRun], code_block: bool) -> String {
    if code_block {
        return text[start..end].to_string();
    }
    // Boundaries where attributes may change.
    let mut cuts: Vec<usize> = vec![start, end];
    for m in marks {
        for p in [m.start, m.end] {
            if p > start && p < end {
                cuts.push(p);
            }
        }
    }
    for f in fonts {
        for p in [f.start, f.end] {
            if p > start && p < end {
                cuts.push(p);
            }
        }
    }
    cuts.retain(|&p| text.is_char_boundary(p));
    cuts.sort_unstable();
    cuts.dedup();

    let mut out = String::new();
    let mut i = 0;
    while i + 1 < cuts.len() {
        let (a, b) = (cuts[i], cuts[i + 1]);
        let attrs = attrs_at(a, marks, fonts);
        // Merge following segments with identical attributes.
        let mut j = i + 1;
        while j + 1 < cuts.len() && attrs_at(cuts[j], marks, fonts) == attrs {
            j += 1;
        }
        let b = if j > i + 1 { cuts[j] } else { b };
        let seg = &text[a..b];
        out.push_str(&write_segment(seg, &attrs, a == start));
        i = j;
    }
    out
}

fn write_segment(seg: &str, a: &Attrs, line_start: bool) -> String {
    if let Some(id) = &a.image {
        // One image per pill; the pill's text is the replacement character.
        let n = seg.matches(IMG_LABEL).count().max(1);
        return (0..n).map(|_| format!("![image]({id})")).collect();
    }
    // Keep leading/trailing spaces outside the delimiters so emphasis stays valid Markdown.
    let core = seg.trim_matches(' ');
    if core.is_empty() {
        return seg.to_string();
    }
    let lead = &seg[..seg.len() - seg.trim_start_matches(' ').len()];
    let trail = &seg[seg.trim_end_matches(' ').len()..];
    let mut body = if a.code {
        let ticks = if core.contains('`') { "``" } else { "`" };
        format!("{ticks}{core}{ticks}")
    } else {
        escape_inline(core, line_start && lead.is_empty())
    };
    if a.strike {
        body = format!("~~{body}~~");
    }
    if a.italic {
        body = format!("*{body}*");
    }
    if a.bold {
        body = format!("**{body}**");
    }
    if a.underline {
        body = format!("<u>{body}</u>");
    }
    if let Some(style) = a.span_style() {
        body = format!("<span style=\"{style}\">{body}</span>");
    }
    if let Some(url) = &a.link {
        body = format!("[{body}]({})", url.replace(' ', "%20").replace(')', "%29"));
    }
    format!("{lead}{body}{trail}")
}

fn write_markdown(text: &str, marks: &[MarkRange], blocks: &[Block], fonts: &[FontRun]) -> String {
    let mut out = String::new();
    let mut offset = 0usize;
    let mut in_code = false;
    let mut numbers: Vec<usize> = Vec::new();
    let lines: Vec<&str> = text.split('\n').collect();
    for (idx, line) in lines.iter().enumerate() {
        let start = offset;
        let end = start + line.len();
        offset = end + 1;
        let block = blocks.get(idx).copied().unwrap_or_default();

        if in_code && block != Block::Code {
            out.push_str("```\n");
            in_code = false;
        }
        if !matches!(block, Block::Numbered(_)) {
            numbers.clear();
        }
        let prev_block = if idx > 0 { blocks.get(idx - 1).copied().unwrap_or_default() } else { Block::Paragraph };
        // Separate paragraphs (and a list from what follows) with a blank line so Markdown keeps them apart.
        if idx > 0 && !in_code && block != Block::Code {
            let joined_list = (matches!(block, Block::Bullet(_)) && matches!(prev_block, Block::Bullet(_)))
                || (matches!(block, Block::Numbered(_)) && matches!(prev_block, Block::Numbered(_)));
            let joined_quote = block == Block::Quote && prev_block == Block::Quote;
            if !joined_list && !joined_quote {
                out.push('\n');
            }
        }
        match block {
            Block::Heading(l) => {
                out.push_str(&"#".repeat(l.clamp(1, 6) as usize));
                out.push(' ');
            }
            Block::Bullet(l) => {
                out.push_str(&"  ".repeat(l as usize));
                out.push_str("- ");
            }
            Block::Numbered(l) => {
                let l = l as usize;
                numbers.truncate(l + 1);
                while numbers.len() <= l {
                    numbers.push(0);
                }
                numbers[l] += 1;
                out.push_str(&"   ".repeat(l));
                out.push_str(&format!("{}. ", numbers[l]));
            }
            Block::Quote => out.push_str("> "),
            Block::Code => {
                if !in_code {
                    if idx > 0 {
                        out.push('\n');
                    }
                    out.push_str("```\n");
                    in_code = true;
                }
            }
            Block::Rule => {
                out.push_str("---\n");
                continue;
            }
            _ => {}
        }
        let inline = write_inline(text, start, end, marks, fonts, block == Block::Code);
        if block == Block::Paragraph && inline.is_empty() {
            // An empty paragraph: keep it as an explicit blank line.
            out.push_str("&nbsp;");
        }
        out.push_str(&inline);
        out.push('\n');
    }
    if in_code {
        out.push_str("```\n");
    }
    // A single empty paragraph is an empty note.
    if out.trim() == "&nbsp;" {
        return String::new();
    }
    out
}

// ───────────────────────────── Markdown reader ─────────────────────────────

#[derive(Default)]
struct Parsed {
    text: String,
    marks: Vec<MarkRange>,
    blocks: Vec<Block>,
    fonts: Vec<FontRun>,
}

impl Parsed {
    fn new_line(&mut self, block: Block) {
        if !self.blocks.is_empty() {
            self.text.push('\n');
        }
        self.blocks.push(block);
    }
}

fn parse_markdown(md: &str) -> Parsed {
    let mut p = Parsed::default();
    let mut in_fence: Option<String> = None;
    let mut pending_blank = false;
    let mut last_was_list_or_quote = false;
    for raw in md.lines() {
        let line = raw.trim_end_matches('\r');
        if let Some(fence) = &in_fence {
            if line.trim_start().starts_with(fence.as_str()) {
                in_fence = None;
                continue;
            }
            p.new_line(Block::Code);
            p.text.push_str(line);
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = Some(trimmed[..3].to_string());
            pending_blank = false;
            continue;
        }
        if trimmed.is_empty() {
            pending_blank = true;
            continue;
        }
        let _ = pending_blank;
        pending_blank = false;
        let indent = line.len() - trimmed.len();

        if trimmed == "&nbsp;" {
            p.new_line(Block::Paragraph);
            last_was_list_or_quote = false;
            continue;
        }
        if is_rule(trimmed) {
            p.new_line(Block::Rule);
            last_was_list_or_quote = false;
            continue;
        }
        if let Some((level, rest)) = heading(trimmed) {
            p.new_line(Block::Heading(level));
            parse_inline(rest.trim_end_matches(|c| c == '#' || c == ' '), &mut p);
            last_was_list_or_quote = false;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('>') {
            p.new_line(Block::Quote);
            parse_inline(rest.strip_prefix(' ').unwrap_or(rest), &mut p);
            last_was_list_or_quote = true;
            continue;
        }
        if let Some(rest) = bullet(trimmed) {
            let level = (indent / 2).min(rune::MAX_LIST_LEVEL as usize) as u8;
            p.new_line(Block::Bullet(level));
            // Task list boxes have no block of their own: keep them as a glyph.
            let rest = if let Some(r) = rest.strip_prefix("[ ] ") {
                p.text.push_str("☐ ");
                r
            } else if let Some(r) = rest.strip_prefix("[x] ").or_else(|| rest.strip_prefix("[X] ")) {
                p.text.push_str("☑ ");
                r
            } else {
                rest
            };
            parse_inline(rest, &mut p);
            last_was_list_or_quote = true;
            continue;
        }
        if let Some(rest) = numbered(trimmed) {
            let level = (indent / 3).min(rune::MAX_LIST_LEVEL as usize) as u8;
            p.new_line(Block::Numbered(level));
            parse_inline(rest, &mut p);
            last_was_list_or_quote = true;
            continue;
        }
        if indent >= 4 && !last_was_list_or_quote {
            p.new_line(Block::Code);
            p.text.push_str(&line[4.min(line.len())..]);
            continue;
        }
        p.new_line(Block::Paragraph);
        parse_inline(trimmed, &mut p);
        last_was_list_or_quote = false;
    }
    if p.blocks.is_empty() {
        p.blocks.push(Block::Paragraph);
    }
    p
}

fn is_rule(s: &str) -> bool {
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && (compact.chars().all(|c| c == '-') || compact.chars().all(|c| c == '*') || compact.chars().all(|c| c == '_'))
}

fn heading(s: &str) -> Option<(u8, &str)> {
    let n = s.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&n) {
        let rest = &s[n..];
        if rest.is_empty() {
            return Some((n as u8, ""));
        }
        if let Some(r) = rest.strip_prefix(' ') {
            return Some((n as u8, r));
        }
    }
    None
}

fn bullet(s: &str) -> Option<&str> {
    for m in ["- ", "* ", "+ "] {
        if let Some(r) = s.strip_prefix(m) {
            return Some(r);
        }
    }
    None
}

fn numbered(s: &str) -> Option<&str> {
    let n = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 || n > 9 {
        return None;
    }
    let rest = &s[n..];
    rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))
}

/// Open inline formatting while parsing one line.
#[derive(Clone)]
enum Open {
    Bold(usize, &'static str),
    Italic(usize, char),
    Strike(usize),
    Underline(usize),
    Tag(usize, String),
    Span { start: usize, family: Option<String>, size: Option<f32>, color: Option<String> },
}

fn parse_inline(src: &str, p: &mut Parsed) {
    let mut stack: Vec<Open> = Vec::new();
    let mut i = 0usize;
    let bytes = src.as_bytes();
    while i < src.len() {
        let rest = &src[i..];
        let c = rest.chars().next().unwrap();
        // Escapes
        if c == '\\' {
            if let Some(n) = rest[1..].chars().next() {
                if n.is_ascii_punctuation() {
                    p.text.push(n);
                    i += 1 + n.len_utf8();
                    continue;
                }
            }
        }
        // Code spans
        if c == '`' {
            let ticks = rest.chars().take_while(|&c| c == '`').count();
            let fence = &rest[..ticks];
            if let Some(close) = rest[ticks..].find(fence) {
                let code = &rest[ticks..ticks + close];
                let code = if code.starts_with(' ') && code.ends_with(' ') && code.len() > 1 { &code[1..code.len() - 1] } else { code };
                let s = p.text.len();
                p.text.push_str(code);
                if !code.is_empty() {
                    p.marks.push(MarkRange::new(s..p.text.len(), Mark::Code));
                }
                i += ticks + close + ticks;
                continue;
            }
        }
        // Images
        if rest.starts_with("![") {
            if let Some((alt, url, used)) = link_parts(&rest[1..]) {
                let _ = alt;
                let s = p.text.len();
                p.text.push_str(IMG_LABEL);
                let id = if let Some(id) = url.strip_prefix(IMG_PREFIX) { format!("{IMG_PREFIX}{id}") } else { url.to_string() };
                p.marks.push(MarkRange::new(s..p.text.len(), Mark::Pill(id)));
                i += 1 + used;
                continue;
            }
        }
        // Links
        if c == '[' {
            if let Some((label, url, used)) = link_parts(rest) {
                let s = p.text.len();
                parse_inline(label, p);
                if p.text.len() > s {
                    p.marks.push(MarkRange::new(s..p.text.len(), Mark::Link(url.replace("%20", " ").replace("%29", ")"))));
                }
                i += used;
                continue;
            }
        }
        // Autolinks <https://…>
        if c == '<' {
            if let Some(close) = rest.find('>') {
                let inner = &rest[1..close];
                if (inner.starts_with("http://") || inner.starts_with("https://") || inner.starts_with("mailto:")) && !inner.contains(' ') {
                    let s = p.text.len();
                    p.text.push_str(inner);
                    p.marks.push(MarkRange::new(s..p.text.len(), Mark::Link(inner.to_string())));
                    i += close + 1;
                    continue;
                }
                if let Some(used) = html_tag(&rest[..=close], p, &mut stack) {
                    i += used;
                    continue;
                }
            }
        }
        // Emphasis
        if rest.starts_with("~~") {
            if let Some(pos) = stack.iter().rposition(|o| matches!(o, Open::Strike(_))) {
                if let Open::Strike(s) = stack.remove(pos) {
                    push_mark(p, s, Mark::Strike);
                }
                i += 2;
                continue;
            } else if rest[2..].contains("~~") {
                stack.push(Open::Strike(p.text.len()));
                i += 2;
                continue;
            }
        }
        if rest.starts_with("**") || rest.starts_with("__") {
            let delim: &'static str = if rest.starts_with("**") { "**" } else { "__" };
            if let Some(pos) = stack.iter().rposition(|o| matches!(o, Open::Bold(_, d) if *d == delim)) {
                if let Open::Bold(s, _) = stack.remove(pos) {
                    push_mark(p, s, Mark::Bold);
                }
                i += 2;
                continue;
            } else if rest[2..].contains(delim) && !rest[2..].starts_with(' ') {
                stack.push(Open::Bold(p.text.len(), delim));
                i += 2;
                continue;
            }
        }
        if c == '*' || c == '_' {
            let prev_alnum = i > 0 && (bytes[i - 1] as char).is_alphanumeric();
            let next_alnum = rest[1..].chars().next().is_some_and(|n| n.is_alphanumeric());
            let intraword = c == '_' && prev_alnum && next_alnum;
            if !intraword {
                if let Some(pos) = stack.iter().rposition(|o| matches!(o, Open::Italic(_, d) if *d == c)) {
                    if let Open::Italic(s, _) = stack.remove(pos) {
                        push_mark(p, s, Mark::Italic);
                    }
                    i += 1;
                    continue;
                } else if rest[1..].contains(c) && !rest[1..].starts_with(' ') {
                    stack.push(Open::Italic(p.text.len(), c));
                    i += 1;
                    continue;
                }
            }
        }
        if let Some((ent, ch)) = ENTITIES.iter().find(|(e, _)| rest.starts_with(e)) {
            p.text.push(*ch);
            i += ent.len();
            continue;
        }
        p.text.push(c);
        i += c.len_utf8();
    }
    // Close anything left open at the end of the line.
    while let Some(o) = stack.pop() {
        close_open(p, o);
    }
}

const ENTITIES: [(&str, char); 5] = [("&nbsp;", '\u{a0}'), ("&amp;", '&'), ("&lt;", '<'), ("&gt;", '>'), ("&quot;", '"')];

fn push_mark(p: &mut Parsed, start: usize, mark: Mark) {
    if p.text.len() > start {
        p.marks.push(MarkRange::new(start..p.text.len(), mark));
    }
}

fn close_open(p: &mut Parsed, o: Open) {
    match o {
        Open::Bold(s, _) => push_mark(p, s, Mark::Bold),
        Open::Italic(s, _) => push_mark(p, s, Mark::Italic),
        Open::Strike(s) => push_mark(p, s, Mark::Strike),
        Open::Underline(s) => push_mark(p, s, Mark::Underline),
        Open::Tag(..) => {}
        Open::Span { start, family, size, color } => {
            if let Some(c) = color {
                push_mark(p, start, Mark::Color(c));
            }
            if (family.is_some() || size.is_some()) && p.text.len() > start {
                p.fonts.push(FontRun { start, end: p.text.len(), family, size });
            }
        }
    }
}

/// Parses `[label](url)` at the start of `s`: returns the label, url and bytes used.
fn link_parts(s: &str) -> Option<(&str, &str, usize)> {
    if !s.starts_with('[') {
        return None;
    }
    let mut depth = 0i32;
    let mut close = None;
    let mut esc = false;
    for (i, c) in s.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        match c {
            '\\' => esc = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    let after = &s[close + 1..];
    if !after.starts_with('(') {
        return None;
    }
    let end = after.find(')')?;
    let mut url = after[1..end].trim();
    // Drop an optional "title".
    if let Some(sp) = url.find(" \"") {
        url = &url[..sp];
    }
    let url = url.trim_start_matches('<').trim_end_matches('>');
    Some((&s[1..close], url, close + 1 + end + 1))
}

/// Handles an inline HTML tag at the start of `tag` (which ends at its `>`).
fn html_tag(tag: &str, p: &mut Parsed, stack: &mut Vec<Open>) -> Option<usize> {
    let lower = tag.to_ascii_lowercase();
    let at = p.text.len();
    let simple_open = |name: &str| lower == format!("<{name}>");
    let simple_close = |name: &str| lower == format!("</{name}>");
    if simple_open("u") || simple_open("ins") {
        stack.push(Open::Underline(at));
        return Some(tag.len());
    }
    for (name, mark) in [("b", Mark::Bold), ("strong", Mark::Bold), ("i", Mark::Italic), ("em", Mark::Italic), ("s", Mark::Strike), ("del", Mark::Strike)] {
        if simple_open(name) {
            stack.push(Open::Tag(at, name.to_string()));
            return Some(tag.len());
        }
        if simple_close(name) {
            if let Some(pos) = stack.iter().rposition(|o| matches!(o, Open::Tag(_, n) if n == name)) {
                if let Open::Tag(s, _) = stack.remove(pos) {
                    push_mark(p, s, mark);
                }
            }
            return Some(tag.len());
        }
    }
    if simple_close("u") || simple_close("ins") {
        if let Some(pos) = stack.iter().rposition(|o| matches!(o, Open::Underline(_))) {
            let o = stack.remove(pos);
            close_open(p, o);
        }
        return Some(tag.len());
    }
    if lower == "<br>" || lower == "<br/>" || lower == "<br />" {
        p.text.push(' ');
        return Some(tag.len());
    }
    if lower.starts_with("<span") {
        let style = attr_value(tag, "style").unwrap_or_default();
        let mut family = None;
        let mut size = None;
        let mut color = None;
        for decl in style.split(';') {
            let Some((k, v)) = decl.split_once(':') else { continue };
            let v = v.trim();
            match k.trim().to_ascii_lowercase().as_str() {
                "font-family" => {
                    let first = v.split(',').next().unwrap_or("").trim().trim_matches(|c| c == '\'' || c == '"');
                    if !first.is_empty() {
                        family = Some(first.to_string());
                    }
                }
                "font-size" => size = parse_size(v),
                "color" => color = normalize_color(v),
                _ => {}
            }
        }
        stack.push(Open::Span { start: at, family, size, color });
        return Some(tag.len());
    }
    if lower == "</span>" {
        if let Some(pos) = stack.iter().rposition(|o| matches!(o, Open::Span { .. })) {
            let o = stack.remove(pos);
            close_open(p, o);
        }
        return Some(tag.len());
    }
    None
}

fn attr_value(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let key = format!("{name}=");
    let pos = lower.find(&key)? + key.len();
    let rest = &tag[pos..];
    let q = rest.chars().next()?;
    if q == '"' || q == '\'' {
        let end = rest[1..].find(q)?;
        Some(rest[1..1 + end].to_string())
    } else {
        Some(rest.split(|c: char| c.is_whitespace() || c == '>').next()?.to_string())
    }
}

fn parse_size(v: &str) -> Option<f32> {
    let v = v.trim().to_ascii_lowercase();
    let (num, unit) = v.split_at(v.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(v.len()));
    let n: f32 = num.parse().ok()?;
    let pt = match unit.trim() {
        "pt" | "" => n,
        "px" => n * 0.75,
        "em" | "rem" => n * 15.0,
        _ => return None,
    };
    (4.0..=144.0).contains(&pt).then_some(pt)
}

/// `#rgb`/`#rrggbb` to lowercase `#rrggbb`.
pub fn normalize_color(v: &str) -> Option<String> {
    let v = v.trim().trim_start_matches('#').to_ascii_lowercase();
    if !v.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match v.len() {
        6 => Some(format!("#{v}")),
        3 => {
            let mut s = String::from("#");
            for c in v.chars() {
                s.push(c);
                s.push(c);
            }
            Some(s)
        }
        _ => None,
    }
}

// ───────────────────────────── Font runs ─────────────────────────────

/// The bytes an edit changed, from the common prefix and suffix of `old` and `new`:
/// `(start, old_end, new_end)`, or `None` when they are equal.
pub fn edit_range(old: &str, new: &str) -> Option<(usize, usize, usize)> {
    if old == new {
        return None;
    }
    let ob = old.as_bytes();
    let nb = new.as_bytes();
    let mut pre = 0;
    while pre < ob.len() && pre < nb.len() && ob[pre] == nb[pre] {
        pre += 1;
    }
    while pre > 0 && !(old.is_char_boundary(pre) && new.is_char_boundary(pre)) {
        pre -= 1;
    }
    let mut suf = 0;
    while suf < ob.len() - pre && suf < nb.len() - pre && ob[ob.len() - 1 - suf] == nb[nb.len() - 1 - suf] {
        suf += 1;
    }
    Some((pre, ob.len() - suf, nb.len() - suf))
}

/// Shifts font runs after an edit that changed `old` into `new`.
pub fn remap_runs(runs: &mut Vec<FontRun>, old: &str, new: &str) {
    let Some((pre, old_end, new_end)) = edit_range(old, new) else { return };
    if runs.is_empty() {
        return;
    }
    let delta = new_end as isize - old_end as isize;
    let map = |p: usize, is_end: bool| -> usize {
        if p < pre || (p == pre && !is_end) {
            p
        } else if p >= old_end {
            (p as isize + delta) as usize
        } else {
            // Inside the replaced range: starts snap to the edit's end, ends grow with typing.
            new_end
        }
    };
    for r in runs.iter_mut() {
        // Typing at a run's end extends it, like a typing style.
        let s = map(r.start, false);
        let e = if r.end == pre { new_end.max(r.end) } else { map(r.end, true) };
        r.start = s;
        r.end = e;
    }
    runs.retain(|r| r.end > r.start);
    for r in runs.iter_mut() {
        while r.start < new.len() && !new.is_char_boundary(r.start) {
            r.start += 1;
        }
        while r.end < new.len() && !new.is_char_boundary(r.end) {
            r.end += 1;
        }
        r.end = r.end.min(new.len());
    }
    runs.retain(|r| r.end > r.start);
}

/// Sets `family` and/or `size` over `range`, splitting runs it overlaps. `Some(None)` clears.
pub fn apply_font(runs: &mut Vec<FontRun>, range: std::ops::Range<usize>, family: Option<Option<String>>, size: Option<Option<f32>>) {
    if range.is_empty() {
        return;
    }
    let mut out: Vec<FontRun> = Vec::new();
    // Split existing runs at the range edges.
    for r in runs.drain(..) {
        if r.end <= range.start || r.start >= range.end {
            out.push(r);
            continue;
        }
        if r.start < range.start {
            out.push(FontRun { start: r.start, end: range.start, ..r.clone() });
        }
        if r.end > range.end {
            out.push(FontRun { start: range.end, end: r.end, ..r.clone() });
        }
        let mut mid = FontRun { start: r.start.max(range.start), end: r.end.min(range.end), ..r };
        if let Some(f) = &family {
            mid.family = f.clone();
        }
        if let Some(sz) = size {
            mid.size = sz;
        }
        if mid.family.is_some() || mid.size.is_some() {
            out.push(mid);
        }
    }
    // Fill gaps inside the range that had no run.
    let mut covered: Vec<(usize, usize)> = out.iter().filter(|r| r.end > range.start && r.start < range.end).map(|r| (r.start, r.end)).collect();
    covered.sort_unstable();
    let mut at = range.start;
    let mut gaps = Vec::new();
    for (s, e) in covered {
        if s > at {
            gaps.push(at..s);
        }
        at = at.max(e);
    }
    if at < range.end {
        gaps.push(at..range.end);
    }
    for g in gaps {
        let fam = family.clone().flatten();
        let sz = size.flatten();
        if fam.is_some() || sz.is_some() {
            out.push(FontRun { start: g.start, end: g.end, family: fam, size: sz });
        }
    }
    out.sort_by_key(|r| (r.start, r.end));
    // Merge neighbours with the same font.
    let mut merged: Vec<FontRun> = Vec::new();
    for r in out {
        if let Some(last) = merged.last_mut() {
            if last.end == r.start && last.family == r.family && last.size == r.size {
                last.end = r.end;
                continue;
            }
        }
        merged.push(r);
    }
    *runs = merged;
}

/// The family and size in effect at `pos` (from the runs only).
pub fn font_at(runs: &[FontRun], pos: usize) -> (Option<String>, Option<f32>) {
    let mut fam = None;
    let mut size = None;
    for r in runs {
        if r.start <= pos && pos < r.end.max(r.start + 1) {
            if r.family.is_some() {
                fam = r.family.clone();
            }
            if r.size.is_some() {
                size = r.size;
            }
        }
    }
    (fam, size)
}

// ───────────────────────────── Images ─────────────────────────────

/// Sniffs an image's MIME type and pixel size from its header.
pub fn sniff_image(bytes: &[u8]) -> Option<(&'static str, (u32, u32))> {
    if bytes.len() >= 24 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some(("image/png", (w, h)));
    }
    if bytes.len() >= 10 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        let w = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
        let h = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
        return Some(("image/gif", (w, h)));
    }
    if bytes.len() >= 30 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let chunk = &bytes[12..16];
        let (w, h) = match chunk {
            b"VP8 " => (
                (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3fff) as u32,
                (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3fff) as u32,
            ),
            b"VP8L" => {
                let b = &bytes[21..25];
                let w = 1 + (((b[1] as u32 & 0x3f) << 8) | b[0] as u32);
                let h = 1 + (((b[3] as u32 & 0xf) << 10) | ((b[2] as u32) << 2) | ((b[1] as u32 & 0xc0) >> 6));
                (w, h)
            }
            b"VP8X" => (
                1 + (bytes[24] as u32 | (bytes[25] as u32) << 8 | (bytes[26] as u32) << 16),
                1 + (bytes[27] as u32 | (bytes[28] as u32) << 8 | (bytes[29] as u32) << 16),
            ),
            _ => return None,
        };
        return Some(("image/webp", (w, h)));
    }
    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        // Walk JPEG segments to the first start-of-frame.
        let mut i = 2;
        while i + 9 < bytes.len() {
            if bytes[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = bytes[i + 1];
            if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
                i += 2;
                continue;
            }
            let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
            if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
                let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u32;
                return Some(("image/jpeg", (w, h)));
            }
            i += 2 + len;
        }
        return None;
    }
    None
}

pub fn is_image_path(path: &std::path::Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp")
    )
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn b64_decode(s: &str) -> Vec<u8> {
    let mut val = [255u8; 256];
    for (i, c) in B64.iter().enumerate() {
        val[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = val[c as usize];
        if v == 255 {
            continue;
        }
        buf = buf << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

// ───────────────────────────── Source highlighting ─────────────────────────────

/// Colours Markdown syntax in source mode: markup in `muted`, headings in `accent`.
pub fn source_spans(src: &str, muted: rune::Color, accent: rune::Color) -> Vec<rune::Span> {
    use rune::Span;
    let mut spans = Vec::new();
    let mut offset = 0usize;
    let mut in_fence = false;
    for line in src.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let body = line.trim_end_matches(['\n', '\r']);
        let trimmed = body.trim_start();
        let lead = body.len() - trimmed.len();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            spans.push(Span::new(start, start + body.len()).color(muted));
            continue;
        }
        if in_fence {
            spans.push(Span::new(start, start + body.len()).color(muted).mono());
            continue;
        }
        if let Some((level, _)) = heading(trimmed) {
            spans.push(Span::new(start + lead, start + lead + level as usize).color(muted));
            spans.push(Span::new(start + lead + level as usize, start + body.len()).color(accent).bold());
            continue;
        }
        let marker_len = if trimmed.starts_with('>') {
            1
        } else if let Some(r) = bullet(trimmed) {
            trimmed.len() - r.len()
        } else if let Some(r) = numbered(trimmed) {
            trimmed.len() - r.len()
        } else {
            0
        };
        if marker_len > 0 {
            spans.push(Span::new(start + lead, start + lead + marker_len).color(accent));
        }
        // Inline markup characters and tags.
        let b = body.as_bytes();
        let mut i = lead + marker_len;
        while i < b.len() {
            match b[i] {
                b'*' | b'_' | b'~' | b'`' => {
                    spans.push(Span::new(start + i, start + i + 1).color(muted));
                    i += 1;
                }
                b'<' => {
                    let end = body[i..].find('>').map(|e| i + e + 1).unwrap_or(i + 1);
                    spans.push(Span::new(start + i, start + end).color(muted));
                    i = end;
                }
                b'!' | b'[' | b']' | b'(' | b')' => {
                    spans.push(Span::new(start + i, start + i + 1).color(muted));
                    i += 1;
                }
                _ => i += 1,
            }
        }
    }
    spans
}

// ───────────────────────────── Export ─────────────────────────────

/// The note as a standalone Markdown file, with images written beside it in `assets_dir`
/// (named `<stem>-<id>.<ext>`) and linked by relative path.
pub fn export_markdown(note: &Note, assets_dir_name: &str) -> (String, Vec<(String, Vec<u8>)>) {
    let mut md = note.markdown.clone();
    let mut files = Vec::new();
    for (id, img) in &note.images {
        let ext = match img.mime.as_str() {
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            _ => "png",
        };
        let name = format!("{id}.{ext}");
        md = md.replace(&format!("({IMG_PREFIX}{id})"), &format!("({assets_dir_name}/{name})"));
        files.push((name, img.bytes()));
    }
    (md, files)
}

/// Imports a Markdown file: local images it links are embedded in the note.
pub fn import_markdown(src: &str, base_dir: &std::path::Path) -> Note {
    let mut note = Note::new();
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(pos) = rest.find("![") {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        if let Some((alt, url, used)) = link_parts(&tail[1..]) {
            let path = base_dir.join(url.replace("%20", " "));
            let embedded = (!url.contains("://"))
                .then(|| std::fs::read(&path).ok())
                .flatten()
                .and_then(|bytes| sniff_image(&bytes).map(|(mime, size)| note.add_image(&bytes, mime, size)));
            match embedded {
                Some(id) => out.push_str(&format!("![{alt}]({IMG_PREFIX}{id})")),
                None => out.push_str(&tail[..1 + used]),
            }
            rest = &tail[1 + used..];
        } else {
            out.push_str("![");
            rest = &tail[2..];
        }
    }
    out.push_str(rest);
    note.markdown = out;
    note
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(md: &str) -> String {
        let note = Note { markdown: md.to_string(), ..Note::new() };
        let (edit, fonts) = to_edit(&note);
        from_edit(&edit, &fonts)
    }

    #[test]
    fn headings_lists_and_emphasis_roundtrip() {
        let md = "# Title\n\nSome **bold** and *italic* and ~~gone~~ text.\n\n- one\n- two\n  - nested\n\n1. first\n2. second\n\n> quoted\n";
        assert_eq!(roundtrip(md), md);
    }

    #[test]
    fn code_blocks_and_rules_roundtrip() {
        let md = "Intro\n\n```\nfn main() {}\nlet x = 1;\n```\n\n---\n\nAfter `code` here\n";
        assert_eq!(roundtrip(md), md);
    }

    #[test]
    fn fonts_and_colors_roundtrip() {
        let md = "Plain <span style=\"font-family:'Liberation Serif'; font-size:20pt; color:#e05252\">fancy</span> end\n";
        assert_eq!(roundtrip(md), md);
        let note = Note { markdown: md.into(), ..Note::new() };
        let (edit, fonts) = to_edit(&note);
        assert_eq!(edit.text, "Plain fancy end");
        assert_eq!(fonts, vec![FontRun { start: 6, end: 11, family: Some("Liberation Serif".into()), size: Some(20.0) }]);
        assert!(edit.marks().iter().any(|m| m.mark == Mark::Color("#e05252".into())));
    }

    #[test]
    fn images_and_links_roundtrip() {
        let md = "See ![image](img:00ff) and [the site](https://example.com) and <u>under</u>\n";
        assert_eq!(roundtrip(md), md);
        let note = Note { markdown: md.into(), ..Note::new() };
        let (edit, _) = to_edit(&note);
        assert!(edit.pills().any(|(_, id)| id == "img:00ff"));
    }

    #[test]
    fn empty_lines_survive() {
        let md = "a\n\n&nbsp;\n\nb\n";
        assert_eq!(roundtrip(md), md);
        assert_eq!(roundtrip(""), "");
    }

    #[test]
    fn special_characters_are_escaped() {
        let note = Note::new();
        let (mut edit, fonts) = to_edit(&note);
        edit.replace_text("2. not a list * star # hash");
        let md = from_edit(&edit, &fonts);
        let back = Note { markdown: md, ..Note::new() };
        assert_eq!(to_edit(&back).0.text, "2. not a list * star # hash");
    }

    #[test]
    fn font_runs_follow_edits() {
        let mut runs = vec![FontRun { start: 6, end: 11, family: Some("X".into()), size: None }];
        remap_runs(&mut runs, "Plain fancy end", "Very plain fancy end");
        assert_eq!((runs[0].start, runs[0].end), (11, 16));
        remap_runs(&mut runs, "Very plain fancy end", "Very plain fancy!! end");
        assert_eq!((runs[0].start, runs[0].end), (11, 18));
        apply_font(&mut runs, 11..13, None, Some(Some(30.0)));
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].size, Some(30.0));
        assert_eq!(runs[1].family.as_deref(), Some("X"));
    }

    #[test]
    fn base64_roundtrip_and_sniff() {
        let data: Vec<u8> = (0..=255u8).collect();
        assert_eq!(b64_decode(&b64_encode(&data)), data);
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&40u32.to_be_bytes());
        png.extend_from_slice(&30u32.to_be_bytes());
        assert_eq!(sniff_image(&png), Some(("image/png", (40, 30))));
    }
}
