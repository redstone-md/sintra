//! Holding back streamed text that may be tool-call markup.

use sintra_shared::MarkupScanner;

/// Sits between a stream and whoever shows or speaks it. Text passes at
/// once until something that may open markup arrives; from there it waits
/// until it is known to be markup, which is dropped, or plain text, which
/// is released.
#[derive(Debug, Default)]
pub struct MarkupGuard {
    pending: String,
}

impl MarkupGuard {
    /// Adds streamed text and returns what may be shown now, possibly empty.
    pub fn push(&mut self, text: &str) -> String {
        self.pending.push_str(text);
        let settled = MarkupScanner::settled_len(&self.pending);
        let visible = MarkupScanner::strip(&self.pending[..settled]);
        self.pending.drain(..settled);
        visible
    }

    /// The rest once the stream has ended: a tag that never finished was
    /// plain text, an unclosed block is still markup.
    pub fn finish(self) -> String {
        MarkupScanner::strip(&self.pending)
    }
}
