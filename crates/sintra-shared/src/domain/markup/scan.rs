//! Finding tool-call markup in model text, so it is never shown or spoken.

use crate::domain::markup::syntax::{BLOCKS, MarkupFormat, Normalized, Tag};
use std::ops::Range;

/// A block of tool-call markup found in model text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkupBlock {
    /// Which markup it is.
    pub format: MarkupFormat,
    /// The block with its tags, `｜` and `▁` normalized to `|` and `_`.
    pub body: String,
    /// The closing tag came; an open block runs to the end of the text.
    pub closed: bool,
}

/// Model text split into what a person may see and the markup taken out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Extracted {
    /// The text without markup, untrimmed.
    pub visible: String,
    /// Tool-call blocks, in order.
    pub blocks: Vec<MarkupBlock>,
    /// Some markup was removed: a block or a stray special token.
    pub changed: bool,
}

/// One part of scanned text, as normalized byte ranges.
enum Piece {
    Text(Range<usize>),
    Block {
        format: MarkupFormat,
        range: Range<usize>,
        closed: bool,
    },
    Stray,
    /// Text from here on may still turn into markup.
    Undecided(usize),
}

/// Scans model text for tool-call markup that a provider left in the
/// content.
pub struct MarkupScanner;

impl MarkupScanner {
    /// Splits a complete text into visible text and markup. A tag cut off
    /// by the end of the text stays visible: it was not markup after all.
    pub fn extract(text: &str) -> Extracted {
        let normalized = Normalized::new(text);
        let mut out = Extracted::default();
        let keep = |range: Range<usize>, out: &mut Extracted| {
            let range = normalized.original(range.start)..normalized.original(range.end);
            out.visible.push_str(&text[range]);
        };
        for piece in Self::scan(&normalized.text) {
            match piece {
                Piece::Text(range) => keep(range, &mut out),
                Piece::Undecided(at) => keep(at..normalized.text.len(), &mut out),
                Piece::Stray => out.changed = true,
                Piece::Block {
                    format,
                    range,
                    closed,
                } => {
                    out.changed = true;
                    out.blocks.push(MarkupBlock {
                        format,
                        body: normalized.text[range].to_owned(),
                        closed,
                    });
                }
            }
        }
        out
    }

    /// `text` without any tool-call markup or special tokens: the last
    /// filter before text is shown or spoken.
    pub fn strip(text: &str) -> String {
        Self::extract(text).visible
    }

    /// How many leading bytes of a text that is still being written are
    /// settled: everything after may be markup whose end has not arrived.
    pub fn settled_len(text: &str) -> usize {
        let normalized = Normalized::new(text);
        let undecided = Self::scan(&normalized.text)
            .into_iter()
            .find_map(|piece| match piece {
                Piece::Undecided(at) => Some(at),
                Piece::Block {
                    range,
                    closed: false,
                    ..
                } => Some(range.start),
                _ => None,
            });
        undecided.map_or(text.len(), |at| normalized.original(at))
    }

    fn scan(text: &str) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut start = 0;
        let mut from = 0;
        while let Some(found) = text[from..].find('<') {
            let at = from + found;
            let rest = &text[at..];
            let flush = |pieces: &mut Vec<Piece>| {
                if at > start {
                    pieces.push(Piece::Text(start..at));
                }
            };
            if let Some(block) = BLOCKS.iter().find(|b| rest.starts_with(b.open)) {
                flush(&mut pieces);
                let body = at + block.open.len();
                let Some(close) = text[body..].find(block.close) else {
                    pieces.push(Piece::Block {
                        format: block.format,
                        range: at..text.len(),
                        closed: false,
                    });
                    return pieces;
                };
                let end = body + close + block.close.len();
                pieces.push(Piece::Block {
                    format: block.format,
                    range: at..end,
                    closed: true,
                });
                (start, from) = (end, end);
                continue;
            }
            match Tag::read(rest) {
                Tag::Complete(len) => {
                    flush(&mut pieces);
                    pieces.push(Piece::Stray);
                    (start, from) = (at + len, at + len);
                }
                Tag::Incomplete => {
                    flush(&mut pieces);
                    pieces.push(Piece::Undecided(at));
                    return pieces;
                }
                Tag::Plain => from = at + 1,
            }
        }
        if start < text.len() {
            pieces.push(Piece::Text(start..text.len()));
        }
        pieces
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_text_with_angle_brackets_is_untouched() {
        for text in ["2 < 3 and 5 > 4", "<b>bold</b>", "a <| b |> c", "<html>"] {
            let out = MarkupScanner::extract(text);
            assert_eq!(out.visible, text);
            assert!(!out.changed && out.blocks.is_empty());
            assert_eq!(MarkupScanner::settled_len(text), text.len());
        }
    }

    #[test]
    fn markup_and_stray_tokens_are_removed_in_both_spellings() {
        let text = "Сейчас.\n\n<｜DSML｜function_calls>\n<｜DSML｜invoke name=\"t\">\n\
                    </｜DSML｜invoke>\n</｜DSML｜function_calls> Готово<｜end▁of▁sentence｜>";
        let out = MarkupScanner::extract(text);
        assert_eq!(out.visible, "Сейчас.\n\n Готово");
        assert_eq!(out.blocks.len(), 1);
        assert!(out.blocks[0].body.starts_with("<|DSML|function_calls>"));
        assert_eq!(MarkupScanner::strip("a</tool_call>b"), "ab");
    }

    #[test]
    fn text_that_may_still_become_markup_is_not_settled() {
        assert_eq!(MarkupScanner::settled_len("Hi <"), 3);
        assert_eq!(MarkupScanner::settled_len("Hi <｜DS"), 3);
        assert_eq!(MarkupScanner::settled_len("Hi <tool_call>{\"na"), 3);
        assert_eq!(MarkupScanner::settled_len("Hi <a"), 5);
    }
}
