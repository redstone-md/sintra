//! The watch tools: names, descriptions, risk and argument schemas.

use crate::domain::tool::Risk;
use serde_json::{Value, json};

/// Which tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Create,
    List,
    Cancel,
}

pub(super) const ALL: [Kind; 3] = [Kind::Create, Kind::List, Kind::Cancel];

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Create => "watch.create",
            Self::List => "watch.list",
            Self::Cancel => "watch.cancel",
        }
    }

    pub(super) fn risk(self) -> Risk {
        match self {
            Self::List => Risk::Read,
            Self::Create | Self::Cancel => Risk::Act,
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Create => {
                "Set a watch (hook) so you react on your own, without being asked: you poll a public http(s) address and, when the part you follow changes, you get a note with the old and new value and your instruction, and you answer in this same conversation (spoken in the voice room if asked by voice). Use it when the user says things like \"watch the board and tell me when I move\", \"следи за игрой, говори когда я похожу\", \"tell me when the score changes\". Follow the smallest part that changes only when it matters: a JSON API with json_pointer (e.g. /match/moves), an HTML page with a CSS selector, or a regex; without one the page's whole text is compared. For a site that loads data by script, call its JSON API (see the page's network requests) instead of the page, or, for a browser game or a page that needs a sign-in, give `tab` (an open browser tab such as t1) instead of url: the watch then reads that tab as it is now, so you react to the other players' moves. The result shows the current value: check it is what you meant. Write `instruction` as what you should do on a change, with the context you will need (e.g. \"we play chess, I am black; read the new move, answer with my move and a short comment\")."
            }
            Self::List => "List your active watches with their ids, labels and current values.",
            Self::Cancel => {
                "Stop a watch by id, e.g. when the game is over or the user says to stop watching."
            }
        }
    }

    pub(super) fn parameters(self) -> Value {
        let object = |properties: Value, required: &[&str]| json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false});
        match self {
            Self::Create => object(
                json!({
                    "url": {"type": "string", "description": "The http(s) address to poll with GET; not with tab"},
                    "tab": {"type": "string", "description": "An open browser tab to read instead of url, e.g. t1"},
                    "label": {"type": "string", "description": "A short name, e.g. chess board"},
                    "instruction": {"type": "string", "description": "What to do when the value changes, with the context you will need"},
                    "json_pointer": {"type": "string", "description": "RFC 6901 pointer into a JSON answer, e.g. /match/moves"},
                    "selector": {"type": "string", "description": "CSS selector of the HTML elements to compare"},
                    "regex": {"type": "string", "description": "Regex whose first match (or first group) is compared"},
                    "headers": {"type": "object", "additionalProperties": {"type": "string"}, "description": "Extra request headers, e.g. {\"Authorization\": \"Bearer …\"}"},
                    "interval": {"type": "string", "description": "Time between checks as an ISO 8601 duration, e.g. PT15S; raised to the configured minimum"},
                    "lifetime": {"type": "string", "description": "How long to watch, ISO 8601, e.g. PT2H; cut to the configured maximum"},
                }),
                &["label", "instruction"],
            ),
            Self::List => object(json!({}), &[]),
            Self::Cancel => object(
                json!({"id": {"type": "integer", "description": "Watch id from watch.list"}}),
                &["id"],
            ),
        }
    }
}
