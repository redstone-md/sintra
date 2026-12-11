//! What a phrase means for the conversation in a voice room: a request,
//! one of the cues that steer the conversation, or chatter to ignore.

use crate::application::router::{VoiceDecision, VoiceRouter};
use crate::domain::conversation::{Conversation, ConversationNotice, Cue, is_filler, is_hush};
use sintra_shared::Locale;
use std::time::Instant;

/// One final transcript and what the room knew when it arrived.
#[derive(Debug, Clone, Copy)]
pub struct Phrase<'a> {
    /// Who said it.
    pub user: u64,
    /// The transcript.
    pub text: &'a str,
    /// The recognizer's language.
    pub locale: Locale,
    /// When the speaker started saying it.
    pub started: Instant,
    /// The speaker said the wake word or the bare name just before.
    pub armed: bool,
    /// The person Sintra is answering, while a reply is thought out or spoken.
    pub answering: Option<u64>,
}

/// What the room does with a phrase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reaction {
    /// Route it as a request (or ignore it), as the router decided.
    Route(VoiceDecision),
    /// Stop speaking and cancel the reply; start nothing new.
    Hush,
    /// Say this line about the conversation.
    Notice(ConversationNotice),
    /// The conversation ended; say nothing.
    Goodbye,
}

impl VoiceRouter {
    /// Whether words over a reply from someone other than the person being
    /// answered are for Sintra: they call it by name or say stop. In a
    /// group anything else is likely said to someone else.
    pub fn stops_reply(&self, text: &str) -> bool {
        let addressed = self.addressing.resolve_spoken(text);
        (self.modes.addressed && addressed.by_name) || is_hush(&addressed.text)
    }

    /// Decides on a phrase within `conversation` and updates it: a request
    /// engages its speaker, cues open or close chat mode, and filler in a
    /// follow-up window is dropped.
    pub fn react(
        &self,
        phrase: &Phrase<'_>,
        now: Instant,
        conversation: &mut Conversation,
    ) -> Reaction {
        let addressed = self.addressing.resolve_spoken(phrase.text);
        let named = self.modes.addressed && addressed.by_name;
        let in_talk = conversation.admits(phrase.user, phrase.started, now);
        let heard = named || phrase.armed || in_talk || self.modes.open;
        if is_hush(&addressed.text) {
            let over_reply =
                phrase.answering.is_some() && conversation.may_barge(phrase.user, phrase.answering);
            if over_reply || (heard && conversation.recently_interrupted(now)) {
                conversation.interrupt(phrase.user, now);
                return Reaction::Hush;
            }
        }
        if heard {
            match Cue::of(&addressed.text) {
                Some(Cue::ChatOn) => {
                    conversation.start_chat(now, phrase.locale);
                    conversation.engage(phrase.user, now);
                    return Reaction::Notice(ConversationNotice::ChatOn);
                }
                Some(Cue::ChatOff | Cue::Goodbye) if conversation.stop_chat() => {
                    conversation.close();
                    return Reaction::Notice(ConversationNotice::ChatOff);
                }
                Some(Cue::ChatOff | Cue::Goodbye) if named || in_talk => {
                    conversation.close();
                    return Reaction::Goodbye;
                }
                _ => {}
            }
        }
        if !(named || phrase.armed || self.modes.open) && is_filler(&addressed.text) {
            return Reaction::Route(VoiceDecision::Ignore);
        }
        let decision = self.decide_addressed(addressed, phrase.armed || in_talk);
        if matches!(
            decision,
            VoiceDecision::Fast(_) | VoiceDecision::Agent { .. }
        ) {
            conversation.engage(phrase.user, now);
        }
        Reaction::Route(decision)
    }
}

#[cfg(test)]
#[path = "dialogue_tests.rs"]
mod tests;
