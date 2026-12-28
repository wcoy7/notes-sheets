//! Freeform Canvas / Whiteboard document model stored on `Sheet::canvas`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CanvasColor {
    #[default]
    Sun,
    Mint,
    Sky,
    Rose,
    Slate,
}

impl CanvasColor {
    pub const ALL: &'static [CanvasColor] = &[
        CanvasColor::Sun,
        CanvasColor::Mint,
        CanvasColor::Sky,
        CanvasColor::Rose,
        CanvasColor::Slate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CanvasColor::Sun => "Yellow",
            CanvasColor::Mint => "Mint",
            CanvasColor::Sky => "Sky",
            CanvasColor::Rose => "Rose",
            CanvasColor::Slate => "Slate",
        }
    }

    pub fn hex(self) -> &'static str {
        match self {
            CanvasColor::Sun => "#FEF08A",
            CanvasColor::Mint => "#BBF7D0",
            CanvasColor::Sky => "#BAE6FD",
            CanvasColor::Rose => "#FECDD3",
            CanvasColor::Slate => "#E2E8F0",
        }
    }

    pub fn rgb(self) -> u32 {
        match self {
            CanvasColor::Sun => 0xFEF08A,
            CanvasColor::Mint => 0xBBF7D0,
            CanvasColor::Sky => 0xBAE6FD,
            CanvasColor::Rose => 0xFECDD3,
            CanvasColor::Slate => 0xE2E8F0,
        }
    }

    pub fn next(self) -> Self {
        match self {
            CanvasColor::Sun => CanvasColor::Mint,
            CanvasColor::Mint => CanvasColor::Sky,
            CanvasColor::Sky => CanvasColor::Rose,
            CanvasColor::Rose => CanvasColor::Slate,
            CanvasColor::Slate => CanvasColor::Sun,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CanvasNode {
    pub id: u64,
    pub text: String,
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub color: CanvasColor,
    #[serde(default)]
    pub connected_to: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CanvasBoard {
    pub nodes: Vec<CanvasNode>,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

fn default_next_id() -> u64 {
    1
}

impl Default for CanvasBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl CanvasBoard {
    pub fn new() -> Self {
        Self {
            nodes: vec![
                CanvasNode {
                    id: 1,
                    text: "Core Idea".into(),
                    x: 40.0,
                    y: 40.0,
                    color: CanvasColor::Sun,
                    connected_to: Some(2),
                },
                CanvasNode {
                    id: 2,
                    text: "Research & Notes".into(),
                    x: 260.0,
                    y: 40.0,
                    color: CanvasColor::Mint,
                    connected_to: Some(3),
                },
                CanvasNode {
                    id: 3,
                    text: "Action Plan".into(),
                    x: 480.0,
                    y: 120.0,
                    color: CanvasColor::Sky,
                    connected_to: None,
                },
            ],
            next_id: 4,
        }
    }

    pub fn add_node(&mut self, text: impl Into<String>, color: CanvasColor) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        let offset = (self.nodes.len() % 6) as f32;
        self.nodes.push(CanvasNode {
            id,
            text: text.into(),
            x: 40.0 + offset * 42.0,
            y: 40.0 + offset * 34.0,
            color,
            connected_to: None,
        });
        id
    }

    pub fn move_node(&mut self, id: u64, dx: f32, dy: f32) {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.x = (n.x + dx).max(0.0);
            n.y = (n.y + dy).max(0.0);
        }
    }

    pub fn cycle_color(&mut self, id: u64) {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.color = n.color.next();
        }
    }

    pub fn delete_node(&mut self, id: u64) {
        self.nodes.retain(|n| n.id != id);
        for n in &mut self.nodes {
            if n.connected_to == Some(id) {
                n.connected_to = None;
            }
        }
    }

    pub fn preview_text(&self) -> String {
        format!("{} cards on canvas", self.nodes.len())
    }

    pub fn matches_search(&self, q: &str) -> bool {
        self.nodes.iter().any(|n| n.text.to_lowercase().contains(q))
    }

    pub fn to_svg(&self) -> String {
        let mut svg = String::from(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="540" viewBox="0 0 900 540">"##,
        );
        svg.push_str(r##"<rect width="900" height="540" fill="#f8fafc"/>"##);
        for n in &self.nodes {
            if let Some(tid) = n.connected_to {
                if let Some(t) = self.nodes.iter().find(|x| x.id == tid) {
                    svg.push_str(&format!(
                        r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#64748b" stroke-width="2" stroke-dasharray="5,4"/>"##,
                        n.x + 85.0,
                        n.y + 42.0,
                        t.x + 85.0,
                        t.y + 42.0
                    ));
                }
            }
        }
        for n in &self.nodes {
            let escaped = n
                .text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            svg.push_str(&format!(
                r##"<rect x="{}" y="{}" width="170" height="84" rx="10" fill="{}" stroke="#94a3b8" stroke-width="1.2"/><text x="{}" y="{}" font-family="sans-serif" font-size="13" fill="#0f172a">{}</text>"##,
                n.x,
                n.y,
                n.color.hex(),
                n.x + 14.0,
                n.y + 30.0,
                escaped
            ));
        }
        svg.push_str("</svg>");
        svg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_moves_recolors_and_exports_svg() {
        let mut c = CanvasBoard::new();
        let id = c.add_node("New sticky", CanvasColor::Rose);
        c.move_node(id, 50.0, 20.0);
        c.cycle_color(id);
        let node = c.nodes.iter().find(|n| n.id == id).unwrap();
        assert_eq!(node.color, CanvasColor::Slate);
        assert!(c.to_svg().contains("New sticky"));
        c.delete_node(id);
        assert!(c.nodes.iter().all(|n| n.id != id));
    }
}
