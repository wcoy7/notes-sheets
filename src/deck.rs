//! Slide deck (presentation) data model stored on `Sheet::deck`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SlideLayout {
    Title,
    #[default]
    TitleAndBullets,
    TwoColumn,
    Blank,
}

impl SlideLayout {
    pub const ALL: &'static [SlideLayout] = &[
        SlideLayout::Title,
        SlideLayout::TitleAndBullets,
        SlideLayout::TwoColumn,
        SlideLayout::Blank,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SlideLayout::Title => "Title",
            SlideLayout::TitleAndBullets => "Bullets",
            SlideLayout::TwoColumn => "Two Col",
            SlideLayout::Blank => "Blank",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DeckTheme {
    #[default]
    Obsidian,
    Emerald,
    Slate,
    Paper,
    Midnight,
}

impl DeckTheme {
    pub const ALL: &'static [DeckTheme] = &[
        DeckTheme::Obsidian,
        DeckTheme::Emerald,
        DeckTheme::Slate,
        DeckTheme::Paper,
        DeckTheme::Midnight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DeckTheme::Obsidian => "Obsidian",
            DeckTheme::Emerald => "Emerald",
            DeckTheme::Slate => "Slate",
            DeckTheme::Paper => "Paper",
            DeckTheme::Midnight => "Midnight",
        }
    }

    /// `(background, title_text, body_text, accent)` RGB hex values.
    pub fn palette(self) -> (u32, u32, u32, u32) {
        match self {
            DeckTheme::Obsidian => (0x141A1F, 0xF1F5F3, 0xCBD5D0, 0x34D399),
            DeckTheme::Emerald => (0x0E2A22, 0xECFDF5, 0xB8E6D2, 0x34D399),
            DeckTheme::Slate => (0x1E293B, 0xF8FAFC, 0xCBD5E1, 0x38BDF8),
            DeckTheme::Paper => (0xFAF9F6, 0x181C19, 0x3F4A43, 0x0F7A53),
            DeckTheme::Midnight => (0x111229, 0xF1F0FF, 0xC8C6F0, 0x818CF8),
        }
    }

    pub fn swatch(self) -> u32 {
        self.palette().0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Slide {
    pub id: u64,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub layout: SlideLayout,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_path: Option<String>,
}

impl Slide {
    pub fn new(id: u64, title: impl Into<String>, body: impl Into<String>, layout: SlideLayout) -> Self {
        Self {
            id,
            title: title.into(),
            body: body.into(),
            notes: String::new(),
            layout,
            image_path: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SlideDeck {
    pub slides: Vec<Slide>,
    #[serde(default)]
    pub active_slide: usize,
    #[serde(default)]
    pub theme: DeckTheme,
    #[serde(default = "default_next_slide_id")]
    pub next_slide_id: u64,
}

fn default_next_slide_id() -> u64 {
    2
}

impl Default for SlideDeck {
    fn default() -> Self {
        Self::new()
    }
}

impl SlideDeck {
    pub fn new() -> Self {
        Self {
            slides: vec![
                Slide::new(1, "Presentation Title", "Subtitle or presenter name", SlideLayout::Title),
                Slide::new(
                    2,
                    "Key Points",
                    "• First point\n• Second point\n• Third point",
                    SlideLayout::TitleAndBullets,
                ),
            ],
            active_slide: 0,
            theme: DeckTheme::Obsidian,
            next_slide_id: 3,
        }
    }

    pub fn active(&self) -> Option<&Slide> {
        self.slides.get(self.active_slide)
    }

    pub fn active_mut(&mut self) -> Option<&mut Slide> {
        let idx = self.active_slide.min(self.slides.len().saturating_sub(1));
        self.active_slide = idx;
        self.slides.get_mut(idx)
    }

    pub fn add_slide(&mut self, layout: SlideLayout) -> usize {
        let id = self.next_slide_id.max(1);
        self.next_slide_id = id + 1;
        let num = self.slides.len() + 1;
        let (title, body) = match layout {
            SlideLayout::Title => (format!("Section {num}"), "Subtitle".to_string()),
            SlideLayout::TitleAndBullets => (format!("Slide {num}"), "• Add your bullet point".to_string()),
            SlideLayout::TwoColumn => (format!("Slide {num}"), "Left column point\n---\nRight column point".to_string()),
            SlideLayout::Blank => (String::new(), String::new()),
        };
        let insert_at = (self.active_slide + 1).min(self.slides.len());
        self.slides.insert(insert_at, Slide::new(id, title, body, layout));
        self.active_slide = insert_at;
        insert_at
    }

    pub fn duplicate_active(&mut self) -> Option<usize> {
        let mut copy = self.active()?.clone();
        let id = self.next_slide_id.max(1);
        self.next_slide_id = id + 1;
        copy.id = id;
        let insert_at = (self.active_slide + 1).min(self.slides.len());
        self.slides.insert(insert_at, copy);
        self.active_slide = insert_at;
        Some(insert_at)
    }

    pub fn delete_active(&mut self) -> bool {
        if self.slides.len() <= 1 {
            return false;
        }
        self.slides.remove(self.active_slide);
        if self.active_slide >= self.slides.len() {
            self.active_slide = self.slides.len() - 1;
        }
        true
    }

    pub fn move_active(&mut self, delta: isize) -> bool {
        let target = self.active_slide as isize + delta;
        if target < 0 || target >= self.slides.len() as isize {
            return false;
        }
        let target = target as usize;
        self.slides.swap(self.active_slide, target);
        self.active_slide = target;
        true
    }

    pub fn preview_text(&self) -> String {
        let count = self.slides.len();
        let first = self
            .slides
            .first()
            .map(|s| s.title.trim())
            .filter(|t| !t.is_empty())
            .unwrap_or("Empty deck");
        if count == 1 {
            format!("1 slide · {first}")
        } else {
            format!("{count} slides · {first}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_duplicates_moves_and_deletes_slides() {
        let mut deck = SlideDeck::new();
        assert_eq!(deck.slides.len(), 2);

        deck.add_slide(SlideLayout::TwoColumn);
        assert_eq!(deck.slides.len(), 3);
        assert_eq!(deck.active_slide, 1);
        assert_eq!(deck.active().unwrap().layout, SlideLayout::TwoColumn);

        deck.duplicate_active();
        assert_eq!(deck.slides.len(), 4);
        assert_eq!(deck.active_slide, 2);

        assert!(deck.move_active(-1));
        assert_eq!(deck.active_slide, 1);

        assert!(deck.delete_active());
        assert_eq!(deck.slides.len(), 3);
    }

    #[test]
    fn serializes_round_trip() {
        let mut deck = SlideDeck::new();
        deck.theme = DeckTheme::Emerald;
        let json = serde_json::to_string(&deck).unwrap();
        let back: SlideDeck = serde_json::from_str(&json).unwrap();
        assert_eq!(back.theme, DeckTheme::Emerald);
        assert_eq!(back.slides.len(), deck.slides.len());
    }
}
