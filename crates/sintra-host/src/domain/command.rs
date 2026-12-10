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
    /// Answers with a skill: `/use <skill> [request]`. With a skill name it
    /// becomes an ordinary turn (see [`Command::skill_turn`]); without one it
    /// explains the usage.
    Use(String),
    /// Lists what the assistant remembers about the sender, or forgets fact
    /// N: `/memory forget 3`.
    Memory(Option<String>),
    /// Shows the sender's profile: city, time zone, tone and the rest.
    Profile,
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
            "use" => Self::Use(argument.unwrap_or_default()),
            "memory" => Self::Memory(argument),
            "profile" => Self::Profile,
            _ => return None,
        };
        Some(command)
    }

    /// The agent turn `/use <skill> [request]` stands for: the request with
    /// an instruction to load and follow the skill. `None` for any other
    /// text and for `/use` without a skill name.
    pub fn skill_turn(text: &str) -> Option<String> {
        let Some(Self::Use(argument)) = Self::parse(text) else {
            return None;
        };
        let (skill, request) = argument
            .split_once(char::is_whitespace)
            .map_or((argument.as_str(), ""), |(skill, rest)| {
                (skill, rest.trim())
            });
        if skill.is_empty() {
            return None;
        }
        let request = if request.is_empty() {
            "Start it."
        } else {
            request
        };
        Some(format!(
            "Use the skill \"{skill}\" for this request: call skills.read with the name \
             \"{skill}\" first and follow it.\n\n{request}"
        ))
    }

    /// Whether the command runs as soon as it arrives instead of waiting for
    /// the conversation's running turn. `/clear` and `/btw` wait: one changes
    /// the history the running turn will save, the other reads it.
    pub fn is_immediate(&self) -> bool {
        !matches!(self, Self::Clear | Self::Btw(_) | Self::Use(_))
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
        let turn = Command::skill_turn("/use weather Paris tomorrow").unwrap();
        assert!(
            turn.contains("skills.read") && turn.ends_with("Paris tomorrow"),
            "{turn}"
        );
        assert_eq!(Command::skill_turn("/use"), None);
        assert_eq!(Command::skill_turn("hello"), None);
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
