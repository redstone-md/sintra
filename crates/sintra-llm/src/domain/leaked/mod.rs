//! Tool calls that a provider returned as text.
//!
//! Some OpenAI-compatible servers do not parse a model's native tool-call
//! markup (DeepSeek V3.2 DSML, DeepSeek V3 and Kimi special tokens, Hermes
//! `<tool_call>`) and pass it on as content. Read as text, the tool never
//! runs, the markup is shown or spoken, and the model later apologizes for
//! the "error" it sees in its own history. These types turn the markup back
//! into calls and keep it out of what people see.

pub mod formats;
pub mod guard;

#[cfg(test)]
mod tests;

use crate::domain::leaked::formats::{
    CallReader, DsmlReader, HermesReader, LeakedCall, SpecialTokenReader,
};
use sintra_shared::{MarkupBlock, MarkupFormat, MarkupScanner};

/// Model text with leaked tool-call markup taken out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recovered {
    /// What the person may see, trimmed at the end where markup was cut.
    pub text: String,
    /// Calls read from the markup, in order.
    pub calls: Vec<LeakedCall>,
    /// Some markup could not be read as a call.
    pub malformed: bool,
}

impl Recovered {
    /// Reads `text`; `None` when it holds no markup at all.
    pub fn from_text(text: &str) -> Option<Self> {
        let extracted = MarkupScanner::extract(text);
        if !extracted.changed {
            return None;
        }
        let mut recovered = Self {
            text: extracted.visible.trim_end().to_owned(),
            ..Self::default()
        };
        for block in &extracted.blocks {
            match Self::read(block) {
                Some(calls) if !calls.is_empty() => recovered.calls.extend(calls),
                _ => recovered.malformed = true,
            }
        }
        Some(recovered)
    }

    fn read(block: &MarkupBlock) -> Option<Vec<LeakedCall>> {
        let reader: &dyn CallReader = match block.format {
            MarkupFormat::Dsml => &DsmlReader,
            MarkupFormat::SpecialTokens => &SpecialTokenReader,
            MarkupFormat::Hermes => &HermesReader,
        };
        reader.read(&block.body)
    }
}
