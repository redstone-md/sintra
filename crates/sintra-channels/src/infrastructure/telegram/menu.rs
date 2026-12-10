//! Registers the command menu Telegram shows next to the input field.

use super::error::domain_error;
use crate::domain::menu::COMMAND_MENU;
use sintra_shared::{ChannelId, Locale};
use teloxide::Bot;
use teloxide::payloads::SetMyCommandsSetters;
use teloxide::prelude::Requester;
use teloxide::types::BotCommand;

/// The menu in `locale`.
pub(crate) fn commands(locale: Locale) -> Vec<BotCommand> {
    COMMAND_MENU
        .iter()
        .map(|c| BotCommand::new(c.name, c.description.get(locale)))
        .collect()
}

/// Sets the menu for every language (English) and for Russian and English
/// clients. A failure only costs the menu, so it is logged, not returned:
/// typed commands still work.
pub(crate) async fn register(bot: &Bot, channel: &ChannelId) {
    let languages = [
        (None, Locale::En),
        (Some("en"), Locale::En),
        (Some("ru"), Locale::Ru),
    ];
    for (language, locale) in languages {
        let mut request = bot.set_my_commands(commands(locale));
        if let Some(code) = language {
            request = request.language_code(code);
        }
        if let Err(error) = request.await {
            tracing::warn!(channel = %channel, error = %domain_error(&error), "cannot set the telegram command menu");
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::commands;
    use sintra_shared::Locale;

    #[test]
    fn the_russian_menu_keeps_the_command_names() {
        let ru = commands(Locale::Ru);
        let en = commands(Locale::En);
        assert_eq!(ru.len(), en.len());
        assert_eq!(ru[1].command, "help");
        assert_eq!(ru[1].description, "Список команд");
    }
}
