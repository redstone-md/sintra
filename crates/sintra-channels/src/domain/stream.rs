//! Replies delivered while the model writes them, for channels that speak.

/// A reply under way. The host passes it the text as the model writes it;
/// a voice channel speaks each sentence as soon as it is complete.
pub trait ReplyStream: Send + Sync {
    /// Text the model just wrote. Called from inside the turn: must not block.
    fn delta(&self, text: &str);

    /// The turn ended with `reply`. Text already received is finished; a
    /// stream that received none speaks `reply` whole, which covers notices
    /// and providers that answer in one piece.
    fn finish(&self, reply: &str);

    /// What the listeners heard before someone cut the reply off, possibly
    /// nothing, when the stream cancelled the turn because someone talked
    /// over it. `None` when it was not cut off, or when the asker cut it off
    /// before it began and the channel joins the request to their next
    /// phrase instead, so it is not kept twice.
    fn heard(&self) -> Option<String>;
}
