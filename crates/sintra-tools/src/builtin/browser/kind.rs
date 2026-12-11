//! The browser tools: names, descriptions, risk and argument schemas.

use crate::domain::tool::Risk;
use serde_json::{Value, json};

/// Which tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Open,
    Snapshot,
    Click,
    Drag,
    Inspect,
    Type,
    Press,
    Scroll,
    Wait,
    Eval,
    Tabs,
    Close,
}

/// Every tool but `browser.eval`, which `allow_eval` adds.
pub(super) const ALWAYS: [Kind; 11] = [
    Kind::Open,
    Kind::Snapshot,
    Kind::Click,
    Kind::Drag,
    Kind::Inspect,
    Kind::Type,
    Kind::Press,
    Kind::Scroll,
    Kind::Wait,
    Kind::Tabs,
    Kind::Close,
];

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Open => "browser.open",
            Self::Snapshot => "browser.snapshot",
            Self::Click => "browser.click",
            Self::Drag => "browser.drag",
            Self::Inspect => "browser.inspect",
            Self::Type => "browser.type",
            Self::Press => "browser.press",
            Self::Scroll => "browser.scroll",
            Self::Wait => "browser.wait",
            Self::Eval => "browser.eval",
            Self::Tabs => "browser.tabs",
            Self::Close => "browser.close",
        }
    }

    /// Reads run side by side; anything that changes a tab runs alone.
    pub(super) fn risk(self) -> Risk {
        match self {
            Self::Snapshot | Self::Inspect | Self::Wait | Self::Tabs => Risk::Read,
            Self::Eval => Risk::Sensitive,
            _ => Risk::Act,
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Open => {
                "Open a web page in your own real browser (Chrome or Firefox) and get a text snapshot of it. Use it for sites that need scripts, a sign-in or play: browser games with friends (Monopoly-like boards, private rooms), web apps, pages web.fetch cannot read. Cookies and sign-ins persist. The snapshot lists text and interactive elements as [n] kind \"name\"; act on them with browser.click / browser.type by ref n. Opens in this conversation's current tab unless new_tab is set. If the snapshot says the page shows a human check (CAPTCHA, Cloudflare), do not try to pass it: ask the owner to pass it in the dashboard's Browser page. To react when other players move, set watch.create with this tab."
            }
            Self::Snapshot => {
                "Read the current page of your tab again: text with numbered interactive elements [n]. Refs change after every snapshot."
            }
            Self::Click => {
                "Click an element by ref from the last snapshot, by CSS selector, or at x,y viewport pixels. With ref or selector, x,y are pixels from the element's top-left corner, or fx,fy are fractions of its box (0.5,0.5 is the centre), e.g. a square of a board or canvas. Sends real pointer down and up, so boards that move on pointer events (chessground on lichess) react: click the piece, then the destination square. Returns the new snapshot."
            }
            Self::Drag => {
                "Drag with the left button from one point to another with intermediate moves, for pieces, sliders and canvas games that need a real drag. from and to each take ref or selector (optionally with x,y or fx,fy inside it) or x,y viewport pixels. Find the points with browser.inspect first. Returns the new snapshot."
            }
            Self::Inspect => {
                "Read the boxes of the elements a CSS selector matches and of their visible children: tag, classes, label, text, box x,y WxH and centre in viewport pixels. Use it for boards and canvas apps whose squares are not elements, e.g. a snapshot line {layer cg-board ...}: inspect cg-board, compute square centres from the board box (on lichess the board is 8x8; orientation from a class such as orient-white or the coordinates), then browser.click or browser.drag."
            }
            Self::Type => {
                "Type text into an element (by ref or selector; its content is replaced) or into the focused field, optionally pressing Enter. Returns the new snapshot."
            }
            Self::Press => {
                "Press one key, such as Enter, Escape, Tab, ArrowUp, Backspace, Space or a single character. Returns the new snapshot."
            }
            Self::Scroll => {
                "Scroll the page by a number of pixels (positive is down), or scroll an element into view by ref or selector. Returns the new snapshot."
            }
            Self::Wait => {
                "Wait until text appears on the page, an element matching a selector appears, or for ms milliseconds (at most 30 s). Returns the new snapshot."
            }
            Self::Eval => {
                "Run a JavaScript expression in the page and get its JSON value. Only when snapshots and clicks cannot do it."
            }
            Self::Tabs => "List your open browser tabs with their ids, titles and addresses.",
            Self::Close => "Close one of your browser tabs by id, e.g. when the game is over.",
        }
    }

    pub(super) fn parameters(self) -> Value {
        let object = |properties: Value, required: &[&str]| json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false});
        let tab = json!({"type": "string", "description": "Tab id from browser.tabs, e.g. t2; your latest tab when omitted"});
        let r#ref = json!({"type": "integer", "minimum": 1, "description": "Element number [n] from the last snapshot"});
        let selector =
            json!({"type": "string", "description": "CSS selector, when there is no ref"});
        match self {
            Self::Open => object(
                json!({
                    "url": {"type": "string", "description": "The page address; https:// is added when missing"},
                    "new_tab": {"type": "boolean", "description": "Open a new tab instead of reusing the current one"},
                }),
                &["url"],
            ),
            Self::Snapshot | Self::Tabs => object(json!({"tab": tab}), &[]),
            Self::Click => object(point(&tab, &r#ref, &selector), &[]),
            Self::Drag => {
                let end = object(point(&json!(null), &r#ref, &selector), &[]);
                object(
                    json!({
                        "tab": tab, "from": end, "to": end,
                        "steps": {"type": "integer", "minimum": 1, "maximum": 50, "description": "Intermediate moves; default 10"},
                    }),
                    &["from", "to"],
                )
            }
            Self::Inspect => object(
                json!({"tab": tab, "selector": {"type": "string", "description": "CSS selector, e.g. cg-board or canvas"}}),
                &["selector"],
            ),
            Self::Type => object(
                json!({
                    "tab": tab, "ref": r#ref, "selector": selector,
                    "text": {"type": "string", "description": "What to type"},
                    "submit": {"type": "boolean", "description": "Press Enter afterwards"},
                }),
                &["text"],
            ),
            Self::Press => object(json!({"tab": tab, "key": {"type": "string"}}), &["key"]),
            Self::Scroll => object(
                json!({"tab": tab, "ref": r#ref, "selector": selector, "pixels": {"type": "number", "description": "Positive scrolls down; default one screen"}}),
                &[],
            ),
            Self::Wait => object(
                json!({
                    "tab": tab,
                    "text": {"type": "string", "description": "Text to wait for"},
                    "selector": selector,
                    "ms": {"type": "integer", "minimum": 0, "maximum": 30000},
                    "timeout_ms": {"type": "integer", "minimum": 100, "maximum": 30000, "description": "Longest wait for text or selector; default 10000"},
                }),
                &[],
            ),
            Self::Eval => object(
                json!({"tab": tab, "expression": {"type": "string"}}),
                &["expression"],
            ),
            Self::Close => object(
                json!({"tab": {"type": "string", "description": "Tab id"}}),
                &["tab"],
            ),
        }
    }
}

/// The properties of a point: an element by ref or selector with an
/// optional point inside it, or a viewport point; `tab` when not null.
fn point(tab: &Value, r#ref: &Value, selector: &Value) -> Value {
    let mut properties = json!({
        "ref": r#ref, "selector": selector,
        "x": {"type": "number", "description": "Viewport pixels, or pixels inside the element"},
        "y": {"type": "number"},
        "fx": {"type": "number", "minimum": 0, "maximum": 1, "description": "Fraction of the element's width"},
        "fy": {"type": "number", "minimum": 0, "maximum": 1, "description": "Fraction of the element's height"},
    });
    if !tab.is_null() {
        properties["tab"] = tab.clone();
    }
    properties
}
