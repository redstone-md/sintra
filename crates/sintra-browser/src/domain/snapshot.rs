//! A page as the model reads it: title, address, text with numbered
//! interactive elements, and a flag when the page shows a human check.

use crate::domain::tab::TabId;
use serde::Deserialize;

/// Titles of interstitial check pages, lowercased.
const CHECK_TITLES: [&str; 5] = [
    "just a moment",
    "attention required",
    "один момент",
    "access denied",
    "verify you are human",
];
/// Frame hosts of human checks.
const CHECK_FRAMES: [&str; 4] = [
    "challenges.cloudflare.com",
    "hcaptcha.com",
    "google.com/recaptcha",
    "recaptcha.net",
];
/// Page phrases of human checks, lowercased.
const CHECK_PHRASES: [&str; 4] = [
    "verify you are human",
    "checking your browser",
    "подтвердите, что вы человек",
    "checking if the site connection is secure",
];

/// What the snapshot script reads from a page.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct PageSnapshot {
    /// `document.title`.
    pub title: String,
    /// The address now.
    pub url: String,
    /// Text in reading order, with `[n] kind "name"` for each interactive
    /// element; one line per block.
    pub text: String,
    /// Addresses of the frames on the page, which the text leaves out.
    #[serde(default)]
    pub frames: Vec<String>,
    /// Pixels scrolled from the top.
    #[serde(default)]
    pub scroll_y: f64,
    /// Height of the whole page.
    #[serde(default)]
    pub scroll_height: f64,
    /// Height of the viewport.
    #[serde(default)]
    pub viewport_height: f64,
}

impl PageSnapshot {
    /// Whether the page looks like a CAPTCHA, Cloudflare or similar check
    /// that a person has to pass.
    pub fn shows_human_check(&self) -> bool {
        let title = self.title.to_lowercase();
        let text = self.text.to_lowercase();
        CHECK_TITLES.iter().any(|t| title.starts_with(t))
            || self
                .frames
                .iter()
                .any(|frame| CHECK_FRAMES.iter().any(|host| frame.contains(host)))
            || CHECK_PHRASES.iter().any(|p| text.contains(p))
    }

    /// The snapshot as text for the model, cut at `max_chars`.
    pub fn render(&self, tab: &TabId, max_chars: usize) -> String {
        let mut out = format!("Tab {tab} · {} · {}\n", self.title.trim(), self.url);
        if self.scroll_height > self.viewport_height + 1.0 {
            out.push_str(&format!(
                "Scrolled {:.0} of {:.0} px, {:.0} px visible\n",
                self.scroll_y, self.scroll_height, self.viewport_height
            ));
        }
        if self.shows_human_check() {
            out.push_str(
                "NOTE: this page shows a human check (CAPTCHA, Cloudflare or similar). Do not try to pass it yourself. Tell the user that the owner should open Browser in the Sintra dashboard and pass it in the live view; then take a new snapshot.\n",
            );
        }
        if !self.frames.is_empty() {
            out.push_str(&format!("Frames (not read): {}\n", self.frames.join(", ")));
        }
        out.push_str("---\n");
        let budget = max_chars.saturating_sub(out.chars().count());
        let text = self.text.trim();
        if text.chars().count() <= budget {
            out.push_str(text);
        } else {
            out.extend(text.chars().take(budget));
            out.push_str("\n…(cut; scroll or wait and take a new snapshot)");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::PageSnapshot;
    use crate::domain::tab::TabId;

    #[test]
    fn a_check_page_tells_the_model_to_ask_the_owner() {
        let game = PageSnapshot {
            title: "Board".into(),
            url: "http://127.0.0.1/".into(),
            text: "Your turn [1] button \"Roll\"".repeat(10),
            ..PageSnapshot::default()
        };
        assert!(!game.shows_human_check());
        let shown = game.render(&TabId::numbered(1), 120);
        assert!(shown.starts_with("Tab t1 · Board · http://127.0.0.1/"));
        assert!(shown.ends_with("take a new snapshot)"));
        let check = PageSnapshot {
            title: "Just a moment...".into(),
            ..PageSnapshot::default()
        };
        assert!(
            check
                .render(&TabId::numbered(2), 6000)
                .contains("live view")
        );
        let framed = PageSnapshot {
            frames: vec!["https://challenges.cloudflare.com/cdn-cgi/x".into()],
            ..PageSnapshot::default()
        };
        assert!(framed.shows_human_check());
    }
}
