//! What a final transcript leads to: nothing, a fast command, an agent
//! turn, or a step in the conversation (chat mode, stopping a reply).

use super::Room;
use super::latency::Heard;
use super::speakers::{ARMED_FOR, TAIL_MARGIN};
use super::watch::Outcome;
use crate::domain::event::{ConversationKind, InboundEvent, Modality, RoomMember, VoiceMeta};
use crate::infrastructure::discord::voice::hub::voice_handle;
use serenity::all::UserId;
use sintra_shared::{ConversationId, Locale};
use sintra_voice::domain::speech::{StreamId, TranscriptInfo};
use sintra_voice::{ConversationNotice, Phrase, Reaction, VoiceCommand, VoiceDecision};
use std::time::{Duration, Instant};

impl Room {
    /// A final transcript from a speaker's stream.
    pub(super) async fn on_final(
        &self,
        stream: StreamId,
        text: String,
        locale: Locale,
        info: TranscriptInfo,
    ) {
        let now = Instant::now();
        let (user, armed) = {
            let mut speakers = self.speakers();
            // Only streams of listed speakers are opened, so a stream whose
            // speaker left still had one.
            let Some(user) = speakers.owner_of(stream) else {
                return;
            };
            match speakers.get_mut(user) {
                Some(speaker) if !speaker.allowed => return,
                Some(speaker) => {
                    let armed = speaker.armed(now);
                    speaker.armed_until = None;
                    (user, armed)
                }
                None => (user, false),
            }
        };
        // The engine reports the turn after its end-of-turn silence.
        let spoken = Duration::from_millis(info.end_ms.saturating_sub(info.start_ms));
        let end_of_turn = self.settings.silence_tail.saturating_sub(TAIL_MARGIN);
        let phrase = Phrase {
            user,
            text: &text,
            locale,
            started: now.checked_sub(spoken + end_of_turn).unwrap_or(now),
            armed,
            answering: self.answering(),
        };
        let reaction = {
            let mut talk = self.talk();
            self.settings
                .router
                .react(&phrase, now, &mut talk.conversation)
        };
        // The transcript is the speaker's words: only at DEBUG.
        tracing::debug!(user, %text, ?reaction, "voice transcript decided");
        let outcome = match &reaction {
            Reaction::Route(VoiceDecision::Ignore) => Outcome::Ignore,
            Reaction::Route(VoiceDecision::Listen) => Outcome::Listen,
            Reaction::Route(VoiceDecision::Agent { .. }) => Outcome::Agent,
            // Handled in the room without the LLM, like a fast command.
            Reaction::Route(VoiceDecision::Fast(_))
            | Reaction::Hush
            | Reaction::Notice(_)
            | Reaction::Goodbye => Outcome::Fast,
        };
        self.watch().transcript(outcome, now);
        tracing::info!(
            account = %format!("{}:{user}", self.live.channel),
            decision = ?outcome,
            chars = text.chars().count(),
            "voice transcript"
        );
        match reaction {
            Reaction::Route(VoiceDecision::Ignore) | Reaction::Goodbye => {}
            Reaction::Route(VoiceDecision::Listen) => {
                self.arm(stream);
                self.notice(ConversationNotice::Listening, locale, user)
                    .await;
            }
            Reaction::Route(VoiceDecision::Fast(intent)) => {
                self.fast(user, text, intent.into(), locale).await;
            }
            Reaction::Route(VoiceDecision::Agent { text, addressed }) => {
                let heard = Heard::new(now, &info, end_of_turn);
                let text = self.ask(user, text, heard);
                self.agent_turn(user, text, addressed, locale).await;
            }
            Reaction::Hush => self.interrupt(user).await,
            Reaction::Notice(notice) => self.notice(notice, locale, user).await,
        }
    }

    async fn notice(&self, notice: ConversationNotice, locale: Locale, user: u64) {
        self.say(notice.text(locale), locale, Some(user)).await;
    }

    /// Makes the speaker's next phrase count as addressed.
    pub(super) fn arm(&self, stream: StreamId) {
        if let Some((_, speaker)) = self.speakers().by_stream(stream) {
            speaker.armed_until = Some(Instant::now() + ARMED_FOR);
        }
    }

    /// Runs a fast command if the ACL allows it for everyone listening, and
    /// leaves the phrase and the report in the room's history.
    async fn fast(&self, user: u64, text: String, command: VoiceCommand, locale: Locale) {
        let audience = self.audience();
        if !self
            .settings
            .permits(&self.live, UserId::new(user), &command, audience)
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
        let report = self.execute(command, requester).await;
        let said = match &report {
            Ok(report) => report.text(locale),
            Err(error) => error.message().to_owned(),
        };
        let event = self.event(user, text, true, locale);
        self.live.sink.answered(event, &said).await;
        match report {
            Ok(report) if report.worth_saying() => self.say(&said, locale, Some(user)).await,
            // Nothing to say: the follow-up window starts now.
            Ok(_) => self.speech_ended(),
            Err(_) => self.say(&said, locale, Some(user)).await,
        }
    }

    /// Hands the phrase to the host for an agent turn; the reply streams
    /// back through the adapter's `reply_stream` with the voice handle.
    async fn agent_turn(&self, user: u64, text: String, addressed: bool, locale: Locale) {
        let event = self.event(user, text, addressed, locale);
        self.live.sink.push(event).await;
    }

    /// `user`'s phrase as an event of the room's conversation.
    fn event(&self, user: u64, text: String, addressed: bool, locale: Locale) -> InboundEvent {
        let present = self.present();
        let audience = present.len().max(1);
        InboundEvent {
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
                present,
                earlier: Vec::new(),
            }),
            reply_handle: Some(voice_handle(self.guild, self.channel, user)),
        }
    }

    /// The people in the channel besides bots, for the model to know who
    /// hears the reply and whom the other names in the history belong to.
    fn present(&self) -> Vec<RoomMember> {
        self.live
            .humans_in(self.guild, self.channel)
            .into_iter()
            .map(|user| RoomMember {
                sender: user.get().to_string(),
                name: self.live.display_name(self.guild, user),
            })
            .collect()
    }
}
