//! Voice and music commands typed in a Discord chat or picked from the menu:
//! run at once in the sender's voice channel, without an agent turn.

use super::commands;
use super::error::domain_error;
use super::handler::Handler;
use crate::domain::event::InboundEvent;
use crate::domain::voice_menu::VOICE_MENU;
use serenity::all::{
    CommandInteraction, CreateAllowedMentions, CreateMessage, EditInteractionResponse, Message,
    UserId,
};
use sintra_shared::{ConversationId, Locale, Origin};
use sintra_voice::{VoiceCommand, VoiceControl};

/// The voice command a typed message stands for: `/play jazz`, `/skip`.
fn typed(text: &str) -> Option<VoiceCommand> {
    let rest = text.trim().strip_prefix('/')?;
    let (name, argument) = match rest.split_once(char::is_whitespace) {
        Some((name, argument)) => (name, Some(argument)),
        None => (rest, None),
    };
    // A bot-suffixed name such as `/play@sintra` is a Telegram habit; drop it.
    let name = name.split('@').next().unwrap_or(name).to_ascii_lowercase();
    VoiceCommand::from_typed(&name, argument)
}

impl Handler {
    /// Runs a typed voice command; true when the message was one.
    pub(super) async fn voice_text(&self, message: &Message) -> bool {
        let Some(hub) = &self.voice else {
            return false;
        };
        if message.author.bot {
            return false;
        }
        let Some(command) = typed(&message.content) else {
            return false;
        };
        let locale = self.locale_of(message.author.id, &message.content);
        let reply = self
            .run_voice(
                hub,
                message.author.id,
                message.channel_id.get(),
                command,
                locale,
            )
            .await;
        if let Some(reply) = reply {
            self.answer(message, reply).await;
        }
        true
    }

    /// Runs a play request typed in plain words ("Синтра, включи джаз") at
    /// once, as speech would, so it never depends on the LLM, and leaves it
    /// in the conversation's history. `event` holds the message already
    /// addressed to the assistant. False, and the message goes to the
    /// agent, when it is no play request or the ACL refuses it.
    pub(super) async fn voice_phrase(&self, message: &Message, event: &InboundEvent) -> bool {
        let Some(hub) = &self.voice else {
            return false;
        };
        let text = event.text.as_str();
        let Some(query) = hub.typed_play(text) else {
            return false;
        };
        let locale = self.locale_of(message.author.id, text);
        let command = VoiceCommand::Play(query);
        let Some(reply) = self
            .run_voice(
                hub,
                message.author.id,
                message.channel_id.get(),
                command,
                locale,
            )
            .await
        else {
            return false;
        };
        self.sink.answered(event.clone(), &reply).await;
        self.answer(message, reply).await;
        true
    }

    async fn answer(&self, message: &Message, reply: String) {
        let sent = message
            .channel_id
            .send_message(
                &self.http,
                CreateMessage::new()
                    .content(reply)
                    .allowed_mentions(CreateAllowedMentions::new()),
            )
            .await;
        if let Err(error) = sent {
            tracing::warn!(channel = %self.channel, error = %domain_error(&error), "cannot answer a voice command");
        }
    }

    /// Runs a voice command picked from the menu; true when it was one.
    pub(super) async fn voice_interaction(&self, interaction: &CommandInteraction) -> bool {
        let Some(hub) = &self.voice else {
            return false;
        };
        let name = interaction.data.name.as_str();
        if !VOICE_MENU.iter().any(|c| c.name == name) {
            return false;
        }
        let argument = commands::argument(&interaction.data.options);
        let user = interaction.user.id;
        let Some(command) = VoiceCommand::from_typed(name, argument) else {
            return true;
        };
        // Joining can take longer than Discord's three seconds.
        if let Err(error) = interaction.defer(&self.http).await {
            tracing::warn!(channel = %self.channel, error = %domain_error(&error), "cannot defer a command");
            return true;
        }
        let locale = self.locale_of(user, argument.unwrap_or(""));
        let reply = self
            .run_voice(hub, user, interaction.channel_id.get(), command, locale)
            .await
            .unwrap_or_else(|| denied(locale));
        let edit = EditInteractionResponse::new()
            .content(reply)
            .allowed_mentions(CreateAllowedMentions::new());
        if let Err(error) = interaction.edit_response(&self.http, edit).await {
            tracing::warn!(channel = %self.channel, error = %domain_error(&error), "cannot answer a command");
        }
        true
    }

    /// The reply text, or `None` for a sender the ACL does not allow: like
    /// messages, strangers get no answer.
    async fn run_voice(
        &self,
        hub: &super::voice::VoiceHub,
        user: UserId,
        conversation: u64,
        command: VoiceCommand,
        locale: Locale,
    ) -> Option<String> {
        let sender = user.get().to_string();
        let audience = hub.audience(user);
        if !hub.permits(user, &command, audience) {
            tracing::info!(
                capability = command.capability(),
                "voice command denied by acl.toml"
            );
            return None;
        }
        let origin = Origin {
            channel: self.channel.clone(),
            conversation: ConversationId::new(conversation.to_string()),
            sender,
            voice: None,
        };
        Some(match hub.execute(&origin, command).await {
            Ok(report) => report.text(locale),
            Err(error) => error.message().to_owned(),
        })
    }

    fn locale_of(&self, user: UserId, text: &str) -> Locale {
        self.sink
            .locale(&self.channel, &user.get().to_string())
            .unwrap_or_else(|| Locale::detect(text))
    }
}

fn denied(locale: Locale) -> String {
    match locale {
        Locale::Ru => "Нет доступа.".to_owned(),
        Locale::En => "Not allowed.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::typed;
    use sintra_media::MusicQuery;
    use sintra_voice::VoiceCommand;

    #[test]
    fn typed_voice_commands_are_recognized() {
        assert_eq!(
            typed("/play джаз"),
            Some(VoiceCommand::Play(MusicQuery::new("джаз")))
        );
        assert_eq!(typed("/Skip@sintra"), Some(VoiceCommand::Skip));
        assert_eq!(typed("/stop"), None);
        assert_eq!(typed("play jazz"), None);
    }
}
