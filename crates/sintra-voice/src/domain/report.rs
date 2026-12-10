//! What a voice command did, said back in the requester's language.

use sintra_shared::Locale;

/// The result of a [`VoiceCommand`](crate::VoiceCommand).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceReport {
    /// Joined a voice channel.
    Joined,
    /// Left the voice channel.
    Left,
    /// Started playing a title.
    Playing(String),
    /// Queued a title behind others.
    Queued(String),
    /// Paused.
    Paused,
    /// Resumed.
    Resumed,
    /// Stopped and cleared the queue.
    Stopped,
    /// Skipped; the next title, if any.
    Skipped(Option<String>),
    /// The current title, if anything plays.
    NowPlaying(Option<String>),
    /// Titles in the queue, the current one first.
    Queue(Vec<String>),
    /// The volume now, in percent.
    Volume(u8),
    /// Muted.
    Muted,
    /// Unmuted, at this level.
    Unmuted(u8),
}

impl VoiceReport {
    /// A short sentence for chat or speech.
    pub fn text(&self, locale: Locale) -> String {
        let ru = locale == Locale::Ru;
        let pick = |en: &str, ru_text: &str| {
            if ru {
                ru_text.to_owned()
            } else {
                en.to_owned()
            }
        };
        match self {
            Self::Joined => pick("I'm here.", "Я здесь."),
            Self::Left => pick("Bye.", "Пока."),
            Self::Playing(title) => {
                if ru {
                    format!("Включаю: {title}")
                } else {
                    format!("Playing: {title}")
                }
            }
            Self::Queued(title) => {
                if ru {
                    format!("В очереди: {title}")
                } else {
                    format!("Queued: {title}")
                }
            }
            Self::Paused => pick("Paused.", "Пауза."),
            Self::Resumed => pick("Resumed.", "Продолжаю."),
            Self::Stopped => pick("Stopped.", "Остановила."),
            Self::Skipped(Some(title)) => {
                if ru {
                    format!("Дальше: {title}")
                } else {
                    format!("Next: {title}")
                }
            }
            Self::Skipped(None) => {
                pick("Skipped; the queue is empty.", "Пропустила, очередь пуста.")
            }
            Self::NowPlaying(Some(title)) => {
                if ru {
                    format!("Сейчас играет: {title}")
                } else {
                    format!("Now playing: {title}")
                }
            }
            Self::NowPlaying(None) => pick("Nothing is playing.", "Сейчас ничего не играет."),
            Self::Queue(titles) if titles.is_empty() => {
                pick("The queue is empty.", "Очередь пуста.")
            }
            Self::Queue(titles) => titles
                .iter()
                .enumerate()
                .map(|(i, t)| format!("{}. {t}", i + 1))
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Volume(level) => {
                if ru {
                    format!("Громкость {level}%.")
                } else {
                    format!("Volume {level}%.")
                }
            }
            Self::Muted => pick("Muted.", "Звук выключен."),
            Self::Unmuted(level) => {
                if ru {
                    format!("Звук включён, {level}%.")
                } else {
                    format!("Unmuted, {level}%.")
                }
            }
        }
    }

    /// Whether a spoken request should hear this report. Transport changes
    /// are audible by themselves, so speaking them would only interrupt.
    pub fn worth_saying(&self) -> bool {
        matches!(
            self,
            Self::Playing(_) | Self::Queued(_) | Self::NowPlaying(_) | Self::Queue(_)
        )
    }
}
