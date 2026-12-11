//! Recording commands and what they report, in the requester's language.

use serde::{Deserialize, Serialize};
use sintra_shared::Locale;

/// What to do with recordings of the requester's voice room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecordAction {
    /// Start recording the room; everyone in it is told.
    Start,
    /// Stop the room's recording.
    Stop,
    /// List recent recordings.
    List,
    /// Play a recording into the room.
    Play {
        /// A recording id, a number from the list (1 is the newest), or
        /// `None` for the newest.
        recording: Option<String>,
        /// A layer id or a speaker's name; `None` plays the mix.
        layer: Option<String>,
    },
}

impl RecordAction {
    /// ACL capability, the same name as the agent tool.
    pub fn capability(&self) -> &'static str {
        match self {
            Self::Start => "recording.start",
            Self::Stop => "recording.stop",
            Self::List => "recording.list",
            Self::Play { .. } => "recording.play",
        }
    }

    /// `/record start|stop|list|play [n] [layer]`.
    pub fn from_typed(argument: &str) -> Option<Self> {
        let mut words = argument.split_whitespace();
        let action = words.next()?.to_lowercase();
        Some(match action.as_str() {
            "start" | "on" => Self::Start,
            "stop" | "off" => Self::Stop,
            "list" => Self::List,
            "play" => Self::Play {
                recording: words.next().map(str::to_owned),
                layer: Some(words.collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()),
            },
            _ => return None,
        })
    }
}

/// What a recording command did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordingReport {
    /// Recording started; the room was told.
    Started,
    /// The room was already being recorded.
    AlreadyRecording,
    /// Recording stopped after this many seconds, with this many layers.
    Stopped {
        /// Length.
        seconds: u64,
        /// Layers written besides the mix.
        layers: usize,
    },
    /// Nothing was being recorded.
    NotRecording,
    /// Recent recordings, one line each.
    List(Vec<String>),
    /// A recording plays under this title.
    Playing(String),
    /// No recording or layer matches.
    NoRecording,
    /// `[recording] enabled = false`.
    Disabled,
}

impl RecordingReport {
    /// A short sentence for chat or speech.
    pub fn text(&self, locale: Locale) -> String {
        let ru = locale == Locale::Ru;
        let pick = |en: &str, ru_text: &str| if ru { ru_text } else { en }.to_owned();
        match self {
            Self::Started => pick("Recording started.", "Запись началась."),
            Self::AlreadyRecording => pick("Already recording.", "Запись уже идёт."),
            Self::Stopped { seconds, layers } => {
                let (m, s) = (seconds / 60, seconds % 60);
                if ru {
                    format!("Запись остановлена: {m} мин {s} с, дорожек: {layers}.")
                } else {
                    format!("Recording stopped: {m} min {s} s, {layers} layers.")
                }
            }
            Self::NotRecording => pick(
                "Nothing is being recorded.",
                "Сейчас ничего не записывается.",
            ),
            Self::List(lines) if lines.is_empty() => {
                pick("No recordings yet.", "Записей пока нет.")
            }
            Self::List(lines) => lines.join("\n"),
            Self::Playing(title) => {
                if ru {
                    format!("Включаю запись: {title}")
                } else {
                    format!("Playing the recording: {title}")
                }
            }
            Self::NoRecording => pick("No such recording.", "Такой записи нет."),
            Self::Disabled => pick(
                "Recording is turned off in the settings.",
                "Запись выключена в настройках.",
            ),
        }
    }

    /// Whether a spoken request should hear it. A start and a stop are
    /// announced to the whole room, so saying them again would repeat.
    pub fn worth_saying(&self) -> bool {
        !matches!(
            self,
            Self::Started | Self::Stopped { .. } | Self::Playing(_)
        )
    }
}

/// What everyone in a recorded room is told. Recording people needs their
/// notice, so these are spoken in the room and posted in its chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingNotice {
    /// Recording started; `anyone_can_stop` adds how to stop it.
    Started {
        /// Whether everyone may stop it.
        anyone_can_stop: bool,
    },
    /// Told to someone who joins while it runs.
    Ongoing,
    /// It stopped because someone asked, or the room closed.
    Stopped,
    /// It stopped by itself at the length or space limit, or on an error.
    Limit,
}

impl RecordingNotice {
    /// The sentence, spoken and posted.
    pub fn text(self, locale: Locale) -> &'static str {
        let ru = locale == Locale::Ru;
        match (self, ru) {
            (
                Self::Started {
                    anyone_can_stop: true,
                },
                true,
            ) => {
                "Внимание: этот разговор записывается. Чтобы остановить, скажите «Синтра, стоп запись»."
            }
            (
                Self::Started {
                    anyone_can_stop: true,
                },
                false,
            ) => {
                "Heads up: this conversation is being recorded. To stop it, say \"Sintra, stop recording\"."
            }
            (
                Self::Started {
                    anyone_can_stop: false,
                },
                true,
            ) => "Внимание: этот разговор записывается. Остановить запись может владелец.",
            (
                Self::Started {
                    anyone_can_stop: false,
                },
                false,
            ) => "Heads up: this conversation is being recorded. The owner can stop it.",
            (Self::Ongoing, true) => "Внимание: в этом канале идёт запись разговора.",
            (Self::Ongoing, false) => "Heads up: this channel is being recorded.",
            (Self::Stopped, true) => "Запись разговора остановлена.",
            (Self::Stopped, false) => "Recording stopped.",
            (Self::Limit, true) => "Запись остановлена: достигнут предел длины или места.",
            (Self::Limit, false) => "Recording stopped: the length or space limit was reached.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RecordAction;

    #[test]
    fn typed_record_commands() {
        assert_eq!(RecordAction::from_typed("start"), Some(RecordAction::Start));
        assert_eq!(RecordAction::from_typed("STOP"), Some(RecordAction::Stop));
        assert_eq!(
            RecordAction::from_typed("play 2 Alex B"),
            Some(RecordAction::Play {
                recording: Some("2".into()),
                layer: Some("Alex B".into())
            })
        );
        assert_eq!(RecordAction::from_typed("pause"), None);
    }
}
