//! Discord application commands: the menu registered at start and the text a
//! picked command stands for.

use crate::domain::menu::{COMMAND_MENU, MenuCommand};
use serenity::all::{
    CommandDataOption, CommandDataOptionValue, CommandOptionType, CreateCommand,
    CreateCommandOption,
};

/// Discord locale of the Russian descriptions.
const RUSSIAN: &str = "ru";

/// The global commands to register. `/start` is a Telegram convention that
/// Discord users do not expect, so it is left out.
pub(crate) fn definitions() -> Vec<CreateCommand> {
    COMMAND_MENU
        .iter()
        .filter(|c| c.name != "start")
        .map(definition)
        .collect()
}

fn definition(command: &MenuCommand) -> CreateCommand {
    let mut built = CreateCommand::new(command.name)
        .description(command.description.en)
        .description_localized(RUSSIAN, command.description.ru);
    if let Some(argument) = command.argument {
        built = built.add_option(
            CreateCommandOption::new(
                CommandOptionType::String,
                argument.name,
                argument.description.en,
            )
            .description_localized(RUSSIAN, argument.description.ru)
            .required(argument.required),
        );
    }
    built
}

/// The message text of command `name` with its options, or `None` for a
/// command this bot does not define.
pub(crate) fn text(name: &str, options: &[CommandDataOption]) -> Option<String> {
    let command = COMMAND_MENU.iter().find(|c| c.name == name)?;
    let argument = options.iter().find_map(|option| match &option.value {
        CommandDataOptionValue::String(value) => Some(value.as_str()),
        _ => None,
    });
    Some(command.text(argument))
}

#[cfg(test)]
mod tests {
    use super::{definitions, text};

    #[test]
    fn commands_carry_russian_descriptions_and_their_argument() {
        let commands = serde_json::to_value(definitions()).unwrap();
        let btw = commands
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "btw")
            .expect("btw is registered");
        assert_eq!(
            btw["description_localizations"]["ru"],
            "Спросить между делом, не сохраняя в разговор"
        );
        assert_eq!(btw["options"][0]["required"], true);
        assert!(
            commands
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["name"] != "start")
        );
        assert_eq!(text("status", &[]).as_deref(), Some("/status"));
        assert_eq!(text("ban", &[]), None);
    }
}
