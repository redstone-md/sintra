//! What a final transcript leads to: nothing, a fast command or an agent turn.

use super::Room;
use super::speakers::ARMED_FOR;
use super::watch::Outcome;
use crate::domain::event::{ConversationKind, InboundEvent, Modality, VoiceMeta};
use crate::infrastructure::discord::voice::hub::voice_handle;
use serenity::all::UserId;
use sintra_shared::{ConversationId, Locale};
use sintra_voice::domain::speech::StreamId;
use sintra_voice::{VoiceCommand, VoiceDecision};
use std::time::Instant;

impl Room {
    /// A final transcript from a speaker's stream.
    pub(super) async fn on_final(&self, stream: StreamId, text: String, locale: Locale) {
        let now = Instant::now();
        let (user, armed) = {
            let mut speakers = self.speakers();
            let Some((user, speaker)) = speakers.by_stream(stream) else {
                return;
            };
            if !speaker.allowed {
                return;
            }
            let armed = speaker.armed(now);
            speaker.armed_until = None;
            (user, armed)
        };
        let decision = self.settings.router.decide(&text, armed);
        // The transcript is the speaker's words: only at DEBUG.
        tracing::debug!(user, %text, ?decision, "voice transcript decided");
        let outcome = match &decision {
            VoiceDecision::Ignore => Outcome::Ignore,
            VoiceDecision::Listen => Outcome::Listen,
            VoiceDecision::Fast(_) => Outcome::Fast,
            VoiceDecision::Agent { .. } => Outcome::Agent,
        };
        self.watch().transcript(outcome, now);
        tracing::info!(
            account = %format!("{}:{user}", self.live.channel),
            decision = ?outcome,
            chars = text.chars().count(),
            "voice transcript"
        );
        match decision {
            VoiceDecision::Ignore => {}
            VoiceDecision::Listen => self.arm(stream),
            VoiceDecision::Fast(intent) => self.fast(user, intent.into(), locale).await,
            VoiceDecision::Agent { text, addressed } => {
                self.agent_turn(user, text, addressed, locale).await;
            }
        }
    }

    /// Makes the speaker's next phrase count as addressed.
    pub(super) fn arm(&self, stream: StreamId) {
        if let Some((_, speaker)) = self.speakers().by_stream(stream) {
            speaker.armed_until = Some(Instant::now() + ARMED_FOR);
        }
    }

    /// Runs a fast command if the ACL allows it for everyone listening.
    async fn fast(&self, user: u64, command: VoiceCommand, locale: Locale) {
        let audience = self.audience();
        if !self
            .live
            .permits(UserId::new(user), command.capability(), audience)
        {
            tracing::info!(
                capability = command.capability(),
                "voice command denied by acl.toml"
            );
            return;
        }
        let requester = super::Requester {
            user,
            locale,
            reply: super::Reply::Speak,
        };
        match self.execute(command, requester).await {
            Ok(report) if report.worth_saying() => {
                self.say(&report.text(locale), locale, Some(user)).await;
            }
            Ok(_) => {}
            Err(error) => self.say(error.message(), locale, Some(user)).await,
        }
    }

    /// Hands the phrase to the host for an agent turn; the reply comes back
    /// through the adapter's `send` with the voice handle and is spoken.
    async fn agent_turn(&self, user: u64, text: String, addressed: bool, locale: Locale) {
        let audience = self.audience();
        let event = InboundEvent {
            channel: self.live.channel.clone(),
            conversation: ConversationId::new(self.channel.get().to_string()),
            kind: ConversationKind::Group {
                members: Some(audience),
            },
            sender: user.to_string(),
            sender_name: self.live.display_name(self.guild, UserId::new(user)),
            text,
            modality: Modality::Voice,
            voice: Some(VoiceMeta {
                locale,
                addressed,
                room_size: audience,
            }),
            reply_handle: Some(voice_handle(self.guild, self.channel, user)),
        };
        self.live.sink.push(event).await;
    }
}
