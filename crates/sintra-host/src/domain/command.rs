//! Slash commands the host answers before the agent sees a message.

/// A command parsed from a message. Unknown `/words` are not commands and go
/// to the agent unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// The greeting a platform sends when a chat with the bot opens.
    Start,
    /// Lists the commands.
    Help,
    /// Forgets the conversation's history.
    Clear,
    /// Cancels the turn in progress and drops the messages waiting behind it.
    Stop,
    /// Reports the history size, estimated tokens, summary and model.
    Context,
    /// Asks a question aside: answered with the history, saved to none.
    Btw(String),
    /// Shows the conversation's model, or puts the named provider first.
    Model(Option<String>),
    /// Reports version, uptime, providers and whether a turn runs here.
    Status,
    /// Lists the sender's reminders, timers and alarms, or cancels the one
    /// with the given number.
    Reminders(Option<String>),
}

impl Command {
    /// The command `text` starts with, or `None` when it is not one of ours.
    /// Accepts the Telegram group form `/help@bot` and any ASCII case.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let rest = text.strip_prefix('/')?;
        let (head, argument) = rest
            .split_once(char::is_whitespace)
            .map_or((rest, ""), |(head, tail)| (head, tail.trim()));
        let name = head.split_once('@').map_or(head, |(name, _)| name);
        let argument = (!argument.is_empty()).then(|| argument.to_owned());
        let command = match name.to_ascii_lowercase().as_str() {
            "start" => Self::Start,
            "help" => Self::Help,
            "clear" => Self::Clear,
            "stop" => Self::Stop,
            "context" => Self::Context,
            "btw" => Self::Btw(argument.unwrap_or_default()),
            "model" => Self::Model(argument),
            "status" => Self::Status,
            "reminders" => Self::Reminders(argument),
            _ => return None,
        };
        Some(command)
    }

    /// Whether the command runs as soon as it arrives instead of waiting for
    /// the conversation's running turn. `/clear` and `/btw` wait: one changes
    /// the history the running turn will save, the other reads it.
    pub fn is_immediate(&self) -> bool {
        !matches!(self, Self::Clear | Self::Btw(_))
    }
}

#[cfg(test)]
mod tests {
    use super::Command;
    use sintra_channels::COMMAND_MENU;

    #[test]
    fn parses_commands_and_lets_other_slashes_through() {
        assert_eq!(Command::parse(" /HELP@sintra_bot "), Some(Command::Help));
        assert_eq!(
            Command::parse("/btw  what is 2+2?"),
            Some(Command::Btw("what is 2+2?".into()))
        );
        assert_eq!(Command::parse("/model"), Some(Command::Model(None)));
        assert_eq!(
            Command::parse("/model groq"),
            Some(Command::Model(Some("groq".into())))
        );
        assert_eq!(Command::parse("/weather Paris"), None);
        assert_eq!(Command::parse("help"), None);
        assert_eq!(Command::parse("/"), None);
        for entry in COMMAND_MENU {
            assert!(
                Command::parse(&entry.text(Some("x"))).is_some(),
                "{}",
                entry.name
            );
        }
    }
}
