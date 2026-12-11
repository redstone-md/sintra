//! The tool-call markups models write in their own tokens, and the
//! normalization that lets one table match every spelling of them.

/// A family of tool-call markup that some OpenAI-compatible servers fail to
/// parse and return as plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupFormat {
    /// DeepSeek V3.2 "DSML": `<｜DSML｜function_calls>` with `invoke` and
    /// typed `parameter` tags.
    Dsml,
    /// Special-token calls of DeepSeek V3/V3.1 (`<｜tool▁calls▁begin｜>`) and
    /// Kimi K2 (`<|tool_calls_section_begin|>`).
    SpecialTokens,
    /// Hermes and Qwen: `<tool_call>{"name": …, "arguments": …}</tool_call>`.
    Hermes,
}

/// Where a block of markup starts and ends, in normalized spelling.
pub(crate) struct BlockSyntax {
    pub(crate) format: MarkupFormat,
    pub(crate) open: &'static str,
    pub(crate) close: &'static str,
}

/// Every block opener, wrappers before the bare forms they contain.
pub(crate) const BLOCKS: &[BlockSyntax] = &[
    BlockSyntax {
        format: MarkupFormat::Dsml,
        open: "<|DSML|function_calls",
        close: "</|DSML|function_calls>",
    },
    // Models copying their own garbled history also write these openers.
    BlockSyntax {
        format: MarkupFormat::Dsml,
        open: "<|DSML|tool_calls",
        close: "</|DSML|tool_calls>",
    },
    BlockSyntax {
        format: MarkupFormat::Dsml,
        open: "<|DSML|calls",
        close: "</|DSML|calls>",
    },
    BlockSyntax {
        format: MarkupFormat::Dsml,
        open: "<|DSML|invoke",
        close: "</|DSML|invoke>",
    },
    BlockSyntax {
        format: MarkupFormat::SpecialTokens,
        open: "<|tool_calls_section_begin|>",
        close: "<|tool_calls_section_end|>",
    },
    BlockSyntax {
        format: MarkupFormat::SpecialTokens,
        open: "<|tool_calls_begin|>",
        close: "<|tool_calls_end|>",
    },
    BlockSyntax {
        format: MarkupFormat::SpecialTokens,
        open: "<|tool_call_begin|>",
        close: "<|tool_call_end|>",
    },
    BlockSyntax {
        format: MarkupFormat::Hermes,
        open: "<tool_call>",
        close: "</tool_call>",
    },
];

/// A closing tag that may be left over on its own after a model cut its
/// markup short.
pub(crate) const STRAY_CLOSE: &str = "</tool_call>";

/// Longest special tag, such as `<｜DSML｜parameter name="…" string="…">`, that
/// is held back while it is still being written.
pub(crate) const MAX_TAG: usize = 200;

/// Longest name between the bars of a special token.
const MAX_TOKEN_NAME: usize = 40;

/// Text with DeepSeek's full-width bar `｜` and word separator `▁` replaced
/// by `|` and `_`, and runs of bars written as one, so every spelling
/// (`<｜｜DSML｜｜calls>` included) matches one table. Keeps a map back to the
/// original byte offsets.
pub(crate) struct Normalized {
    pub(crate) text: String,
    offsets: Vec<usize>,
}

impl Normalized {
    pub(crate) fn new(original: &str) -> Self {
        let mut text = String::with_capacity(original.len());
        let mut offsets = Vec::with_capacity(original.len() + 1);
        for (at, c) in original.char_indices() {
            let start = text.len();
            let c = match c {
                '｜' => '|',
                '▁' => '_',
                other => other,
            };
            if c == '|' && text.ends_with('|') {
                continue;
            }
            text.push(c);
            offsets.resize(offsets.len() + (text.len() - start), at);
        }
        offsets.push(original.len());
        Self { text, offsets }
    }

    /// The original byte offset of normalized offset `at`, a char boundary.
    pub(crate) fn original(&self, at: usize) -> usize {
        self.offsets[at]
    }
}

/// What starts at a `<` that is not a block opener.
pub(crate) enum Tag {
    /// A complete special tag such as `<|end_of_sentence|>`, this many bytes long.
    Complete(usize),
    /// Possibly the start of a tag, cut off by the end of the text.
    Incomplete,
    /// Ordinary text.
    Plain,
}

impl Tag {
    /// Reads `<|name|…>` or `</|name|…>` at the start of `text`.
    pub(crate) fn read(text: &str) -> Self {
        if text.starts_with(STRAY_CLOSE) {
            return Self::Complete(STRAY_CLOSE.len());
        }
        let opened = ["</|", "<|"]
            .iter()
            .find_map(|p| text.strip_prefix(p).map(|rest| (p.len(), rest)));
        let Some((prefix, body)) = opened else {
            let partial = ["</|", STRAY_CLOSE]
                .iter()
                .chain(BLOCKS.iter().map(|b| &b.open))
                .any(|candidate| candidate.len() > text.len() && candidate.starts_with(text));
            return if partial {
                Self::Incomplete
            } else {
                Self::Plain
            };
        };
        let name = body
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(body.len());
        if name > MAX_TOKEN_NAME {
            return Self::Plain;
        }
        if name == body.len() {
            return Self::Incomplete;
        }
        if name == 0 || !body[name..].starts_with('|') {
            return Self::Plain;
        }
        let after = prefix + name + 1;
        match text[after..].find('>') {
            Some(end) if after + end < MAX_TAG => Self::Complete(after + end + 1),
            None if text.len() < MAX_TAG => Self::Incomplete,
            _ => Self::Plain,
        }
    }
}
