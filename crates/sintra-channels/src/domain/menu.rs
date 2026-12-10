//! The commands chat platforms list in their native menus.
//!
//! The channel host handles these commands before the agent; adapters only
//! register them (Telegram `setMyCommands`, Discord application commands)
//! and turn a picked command into the text `/<name> <argument>`.

use sintra_shared::Locale;

/// A text in each reply language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Localized {
    /// English.
    pub en: &'static str,
    /// Russian.
    pub ru: &'static str,
}

impl Localized {
    /// The text in `locale`.
    pub fn get(self, locale: Locale) -> &'static str {
        match locale {
            Locale::Ru => self.ru,
            Locale::En => self.en,
        }
    }
}

/// The one argument a command may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MenuArgument {
    /// Lowercase name, as Discord shows the option.
    pub name: &'static str,
    /// Whether the command needs it.
    pub required: bool,
    /// What to put there.
    pub description: Localized,
}

/// One command of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MenuCommand {
    /// Lowercase name without the slash; both platforms accept `[a-z]{1,32}`.
    pub name: &'static str,
    /// One line for the menu, at most 100 characters (the Discord limit).
    pub description: Localized,
    /// The argument, if the command takes one.
    pub argument: Option<MenuArgument>,
}

impl MenuCommand {
    /// The message text the command stands for: `/<name>` and the argument.
    pub fn text(&self, argument: Option<&str>) -> String {
        match argument.map(str::trim).filter(|a| !a.is_empty()) {
            Some(argument) => format!("/{} {argument}", self.name),
            None => format!("/{}", self.name),
        }
    }
}

const fn text(en: &'static str, ru: &'static str) -> Localized {
    Localized { en, ru }
}

/// Every command the host answers itself, in menu order.
pub const COMMAND_MENU: &[MenuCommand] = &[
    MenuCommand {
        name: "start",
        description: text(
            "Start talking to the assistant",
            "Начать разговор с ассистентом",
        ),
        argument: None,
    },
    MenuCommand {
        name: "help",
        description: text("List the commands", "Список команд"),
        argument: None,
    },
    MenuCommand {
        name: "clear",
        description: text("Forget this conversation", "Забыть этот разговор"),
        argument: None,
    },
    MenuCommand {
        name: "stop",
        description: text("Stop the answer in progress", "Остановить текущий ответ"),
        argument: None,
    },
    MenuCommand {
        name: "context",
        description: text(
            "Show how much of the context this conversation uses",
            "Показать, сколько контекста занимает разговор",
        ),
        argument: None,
    },
    MenuCommand {
        name: "btw",
        description: text(
            "Ask aside, without saving it to the conversation",
            "Спросить между делом, не сохраняя в разговор",
        ),
        argument: Some(MenuArgument {
            name: "question",
            required: true,
            description: text("The question", "Вопрос"),
        }),
    },
    MenuCommand {
        name: "model",
        description: text(
            "Show or switch the model of this conversation",
            "Показать или сменить модель разговора",
        ),
        argument: Some(MenuArgument {
            name: "name",
            required: false,
            description: text(
                "Provider name from the configuration",
                "Имя провайдера из настроек",
            ),
        }),
    },
    MenuCommand {
        name: "reminders",
        description: text(
            "List reminders, timers and alarms, or cancel one",
            "Напоминания, таймеры и будильники; отмена",
        ),
        argument: Some(MenuArgument {
            name: "cancel",
            required: false,
            description: text("Number to cancel", "Номер, который отменить"),
        }),
    },
    MenuCommand {
        name: "memory",
        description: text(
            "What I remember about you; forget an item",
            "Что я о вас помню; забыть пункт",
        ),
        argument: Some(MenuArgument {
            name: "forget",
            required: false,
            description: text("Number to forget", "Номер, который забыть"),
        }),
    },
    MenuCommand {
        name: "profile",
        description: text(
            "Your profile: city, time zone, tone",
            "Ваш профиль: город, часовой пояс, тон",
        ),
        argument: None,
    },
    MenuCommand {
        name: "status",
        description: text(
            "Show the assistant's status",
            "Показать состояние ассистента",
        ),
        argument: None,
    },
    MenuCommand {
        name: "use",
        description: text("Answer with a skill", "Ответить с помощью навыка"),
        argument: Some(MenuArgument {
            name: "skill",
            required: true,
            description: text("Skill name, then the request", "Имя навыка, затем запрос"),
        }),
    },
];

#[cfg(test)]
mod tests {
    use super::COMMAND_MENU;

    #[test]
    fn the_menu_fits_both_platforms() {
        for command in COMMAND_MENU {
            assert!(command.name.bytes().all(|b| b.is_ascii_lowercase()));
            for description in [command.description.en, command.description.ru] {
                assert!((1..=100).contains(&description.chars().count()));
            }
        }
        assert_eq!(COMMAND_MENU[5].text(Some(" why? ")), "/btw why?");
        assert_eq!(COMMAND_MENU[1].text(None), "/help");
    }
}
