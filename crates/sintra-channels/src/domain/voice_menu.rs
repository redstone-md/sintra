//! Voice and music commands in the Discord menu. The Discord adapter runs
//! them itself, without an agent turn; Telegram has no voice rooms.

use crate::domain::menu::{Localized, MenuArgument, MenuCommand};

const fn text(en: &'static str, ru: &'static str) -> Localized {
    Localized { en, ru }
}

const fn none(name: &'static str, en: &'static str, ru: &'static str) -> MenuCommand {
    MenuCommand {
        name,
        description: text(en, ru),
        argument: None,
    }
}

/// Voice commands, in menu order. `stopmusic` is not `stop`, which cancels
/// the answer in progress.
pub const VOICE_MENU: &[MenuCommand] = &[
    none(
        "join",
        "Join your voice channel",
        "Зайти в ваш голосовой канал",
    ),
    none(
        "leave",
        "Leave the voice channel",
        "Выйти из голосового канала",
    ),
    MenuCommand {
        name: "play",
        description: text(
            "Play a genre, artist, track or link in your voice channel",
            "Включить жанр, исполнителя, трек или ссылку в голосовом канале",
        ),
        argument: Some(MenuArgument {
            name: "query",
            required: true,
            description: text("What to play", "Что включить"),
        }),
    },
    none("pause", "Pause the music", "Поставить музыку на паузу"),
    none("resume", "Resume the music", "Продолжить музыку"),
    none("skip", "Next track", "Следующий трек"),
    none(
        "stopmusic",
        "Stop the music and clear the queue",
        "Остановить музыку и очистить очередь",
    ),
    none("np", "What is playing", "Что сейчас играет"),
    none("queue", "Show the queue", "Показать очередь"),
    MenuCommand {
        name: "volume",
        description: text("Set the volume", "Изменить громкость"),
        argument: Some(MenuArgument {
            name: "level",
            required: true,
            description: text(
                "40, +10, -10, mute or unmute",
                "40, +10, -10, mute или unmute",
            ),
        }),
    },
    MenuCommand {
        name: "sound",
        description: text(
            "Play a soundpad sound in your voice channel",
            "Сыграть звук из саундпада в голосовом канале",
        ),
        argument: Some(MenuArgument {
            name: "name",
            required: true,
            description: text("The sound's name", "Название звука"),
        }),
    },
    none("sounds", "List the soundpad", "Список звуков саундпада"),
    MenuCommand {
        name: "record",
        description: text(
            "Record the voice channel, or play a recording back",
            "Записать голосовой канал или включить запись",
        ),
        argument: Some(MenuArgument {
            name: "action",
            required: true,
            description: text(
                "start, stop, list, or play [number] [speaker]",
                "start, stop, list или play [номер] [участник]",
            ),
        }),
    },
];

#[cfg(test)]
mod tests {
    use super::VOICE_MENU;
    use crate::domain::menu::COMMAND_MENU;

    #[test]
    fn voice_commands_fit_discord_and_do_not_shadow_chat_commands() {
        for command in VOICE_MENU {
            assert!(command.name.bytes().all(|b| b.is_ascii_lowercase()));
            assert!(COMMAND_MENU.iter().all(|c| c.name != command.name));
            for description in [command.description.en, command.description.ru] {
                assert!((1..=100).contains(&description.chars().count()));
            }
        }
    }
}
