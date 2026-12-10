//! The part of a page a watch compares: a JSON pointer, a CSS selector, a
//! regex or the readable text. A part that is absent reads as empty, so a
//! watch can wait for something to appear.

use crate::builtin::web::{Kind, Page, readable_html, squeeze};
use dom_query::{Document, Matcher};
use regex::RegexBuilder;
use serde_json::Value;
use sintra_scheduler::Extract;
use sintra_shared::DomainError;

/// Compiled size limit of a pattern, so a crafted one cannot eat the Pi's memory.
const REGEX_SIZE_LIMIT: usize = 1 << 20;

/// The extracted part of `page` as text.
pub(crate) fn extract(page: &Page, how: &Extract) -> Result<String, DomainError> {
    match how {
        Extract::Text => Ok(match page.kind {
            Kind::Html => readable_html(&page.body, page.url.as_str()).text,
            Kind::Text => squeeze(&page.body),
        }),
        Extract::Json(pointer) => {
            let json: Value = serde_json::from_str(&page.body)
                .map_err(|_| DomainError::invalid("the answer is not JSON; drop json_pointer"))?;
            Ok(match json.pointer(pointer) {
                None => String::new(),
                Some(Value::String(text)) => text.clone(),
                Some(other) => other.to_string(),
            })
        }
        Extract::Css(selector) => {
            let matcher = Matcher::new(selector)
                .map_err(|_| DomainError::invalid(format!("{selector:?} is not a CSS selector")))?;
            let document = Document::from(page.body.as_str());
            let texts: Vec<String> = document
                .select_matcher(&matcher)
                .iter()
                .map(|node| squeeze(&node.text()))
                .filter(|text| !text.is_empty())
                .collect();
            Ok(texts.join("\n"))
        }
        Extract::Regex(pattern) => {
            let regex = RegexBuilder::new(pattern)
                .size_limit(REGEX_SIZE_LIMIT)
                .build()
                .map_err(|_| DomainError::invalid(format!("{pattern:?} is not a valid regex")))?;
            Ok(regex
                .captures(&page.body)
                .and_then(|found| found.get(1).or_else(|| found.get(0)))
                .map(|part| part.as_str().to_owned())
                .unwrap_or_default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::extract;
    use crate::builtin::web::{Kind, Page};
    use sintra_scheduler::Extract;
    use url::Url;

    fn page(kind: Kind, body: &str) -> Page {
        Page {
            url: Url::parse("https://chess.example/state").unwrap(),
            status: 200,
            kind,
            body: body.to_owned(),
            cut: false,
        }
    }

    #[test]
    fn each_extraction_keeps_only_its_part() {
        // The chess room state: server_now changes every poll, moves only on a move.
        let state = page(
            Kind::Text,
            r#"{"ok":true,"match":{"revision":7,"server_now":"12:00:01","moves":[{"from":[6,4],"to":[4,4]}]}}"#,
        );
        let moves = extract(&state, &Extract::Json("/match/moves".into())).unwrap();
        assert_eq!(moves, r#"[{"from":[6,4],"to":[4,4]}]"#);
        assert_eq!(
            extract(&state, &Extract::Json("/missing".into())).unwrap(),
            ""
        );
        let html = page(
            Kind::Html,
            "<html><body><div id=score> 2 : 1 </div><p>Updated 12:00</p></body></html>",
        );
        assert_eq!(
            extract(&html, &Extract::Css("#score".into())).unwrap(),
            "2 : 1"
        );
        assert!(extract(&html, &Extract::Css("##".into())).is_err());
        let updated = extract(&html, &Extract::Regex(r"Updated (\d+:\d+)".into())).unwrap();
        assert_eq!(updated, "12:00");
        assert!(
            extract(&html, &Extract::Json("/a".into())).is_err(),
            "not JSON"
        );
    }
}
