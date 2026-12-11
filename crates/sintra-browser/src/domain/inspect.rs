//! Element boxes as `browser.inspect` reports them: the elements a selector
//! matches and their visible descendants, each with its tag, classes, label,
//! own text and box in viewport pixels. With these the model finds points
//! on boards whose squares are not elements, such as chessground's pieces
//! placed by CSS transforms.

use crate::domain::tab::TabId;
use serde::Deserialize;
use std::fmt::Write;

/// Room kept at the end of a cut report for the note that says so.
const NOTE_ROOM: usize = 64;

/// One element as the inspect script reads it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct InspectedNode {
    /// Nesting below the matched element, 0 for the match itself.
    pub depth: u32,
    /// Lowercase tag name.
    pub tag: String,
    /// `id`, empty when none.
    #[serde(default)]
    pub id: String,
    /// Class names.
    #[serde(default)]
    pub classes: Vec<String>,
    /// `aria-label`, `title` or `alt`.
    #[serde(default)]
    pub label: String,
    /// Text of its own text nodes, not of its children.
    #[serde(default)]
    pub text: String,
    /// Left edge in viewport pixels.
    pub x: f64,
    /// Top edge in viewport pixels.
    pub y: f64,
    /// Width in CSS pixels.
    pub width: f64,
    /// Height in CSS pixels.
    pub height: f64,
}

/// What the inspect script returns.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Inspection {
    /// The selector it ran.
    pub selector: String,
    /// Elements the selector matched.
    pub matched: usize,
    /// The matches and their descendants, in document order.
    pub nodes: Vec<InspectedNode>,
    /// Descendants left out because the script's limit was reached.
    #[serde(default)]
    pub omitted: usize,
    /// Viewport width in CSS pixels.
    pub viewport_width: f64,
    /// Viewport height in CSS pixels.
    pub viewport_height: f64,
}

impl InspectedNode {
    /// `tag#id.class.class`.
    fn name(&self) -> String {
        let mut name = self.tag.clone();
        if !self.id.is_empty() {
            name.push('#');
            name.push_str(&self.id);
        }
        for class in &self.classes {
            name.push('.');
            name.push_str(class);
        }
        name
    }

    /// One line: name, label, text and the box with its centre.
    fn line(&self) -> String {
        let mut line = "  ".repeat(self.depth as usize);
        line.push_str(&self.name());
        if !self.label.is_empty() {
            let _ = write!(line, " label=\"{}\"", self.label);
        }
        if !self.text.is_empty() {
            let _ = write!(line, " \"{}\"", self.text);
        }
        let _ = write!(
            line,
            " box={:.0},{:.0} {:.0}x{:.0} centre={:.0},{:.0}",
            self.x,
            self.y,
            self.width,
            self.height,
            self.x + self.width / 2.0,
            self.y + self.height / 2.0
        );
        line
    }
}

impl Inspection {
    /// The report for the model, cut at `max_chars` on a whole line.
    pub fn render(&self, tab: &TabId, max_chars: usize) -> String {
        let mut out = format!(
            "Tab {tab} · {} matched {} · viewport {:.0}x{:.0} · boxes are x,y WxH in viewport pixels\n",
            self.selector, self.matched, self.viewport_width, self.viewport_height
        );
        if self.matched == 0 {
            out.push_str("Nothing matches; take a snapshot or try another selector.");
            return out;
        }
        let budget = max_chars.saturating_sub(NOTE_ROOM);
        let mut shown = 0;
        for node in &self.nodes {
            let line = node.line();
            if out.chars().count() + line.chars().count() + 1 > budget {
                break;
            }
            out.push_str(&line);
            out.push('\n');
            shown += 1;
        }
        let left = self.nodes.len() - shown + self.omitted;
        if left > 0 {
            let _ = write!(
                out,
                "…({left} more elements cut; inspect a narrower selector)"
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{InspectedNode, Inspection};
    use crate::domain::tab::TabId;

    fn piece(x: f64) -> InspectedNode {
        InspectedNode {
            depth: 1,
            tag: "piece".into(),
            classes: vec!["white".into(), "pawn".into()],
            x,
            y: 360.0,
            width: 60.0,
            height: 60.0,
            ..InspectedNode::default()
        }
    }

    #[test]
    fn boxes_show_centres_and_the_report_keeps_to_its_budget() {
        let board = InspectedNode {
            tag: "cg-board".into(),
            width: 480.0,
            height: 480.0,
            ..InspectedNode::default()
        };
        let inspection = Inspection {
            selector: "cg-board".into(),
            matched: 1,
            nodes: [board]
                .into_iter()
                .chain((0..8).map(|i| piece(f64::from(i) * 60.0)))
                .collect(),
            viewport_width: 1280.0,
            viewport_height: 800.0,
            ..Inspection::default()
        };
        let full = inspection.render(&TabId::numbered(1), 10_000);
        assert!(
            full.contains("  piece.white.pawn box=60,360 60x60 centre=90,390"),
            "{full}"
        );
        let cut = inspection.render(&TabId::numbered(1), 300);
        assert!(cut.chars().count() <= 300, "{cut}");
        assert!(cut.ends_with("inspect a narrower selector)"), "{cut}");
    }
}
