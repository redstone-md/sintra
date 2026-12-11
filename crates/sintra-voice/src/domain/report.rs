//! What a voice command did, said back in the requester's language.

use crate::domain::recording::RecordingReport;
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
    /// Accepted a request whose search runs in the background; a notice
    /// follows when it plays or fails.
    Searching {
        /// What was asked.
        query: String,
        /// Place in the queue, 1 when it plays as soon as it is found.
        position: usize,
    },
    /// The same request from the same person moments ago is still on its way.
    AlreadyRequested(String),
    /// A background search found nothing playable.
    NotFound {
        /// What was asked.
        query: String,
        /// Why, as the source said it.
        reason: String,
    },
    /// The request named nothing to play and there was nothing to repeat.
    NothingToPlay,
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
    /// The queue: titles found, the current one first, then requests still
    /// being searched.
    Queue {
        /// Titles found, the current one first.
        titles: Vec<String>,
        /// Requests still being searched, oldest first.
        searching: Vec<String>,
    },
    /// The volume now, in percent.
    Volume(u8),
    /// The volume asked for was above `[voice] volume_ceiling`; this is the
    /// ceiling it was held at.
    VolumeCapped(u8),
    /// Muted.
    Muted,
    /// Unmuted, at this level.
    Unmuted(u8),
    /// Replies now use this speaker's voice.
    Voice(String),
    /// Replies are now spoken at this rate, in percent of normal.
    Speed(u16),
    /// Back to the configured voice and rate.
    VoiceReset,
    /// The voices to choose from, one line each.
    Voices(Vec<String>),
    /// A sound is playing.
    SoundPlayed(String),
    /// No sound has a name like this.
    NoSound(String),
    /// The soundpad's sound names.
    Sounds(Vec<String>),
    /// A recording command's result.
    Recording(RecordingReport),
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
            Self::Searching { query, position: 1 } => {
                if ru {
                    format!("Ищу «{query}», сейчас включу.")
                } else {
                    format!("Searching for \"{query}\"; it starts as soon as it is found.")
                }
            }
            Self::Searching { query, position } => {
                if ru {
                    format!("Ищу «{query}», в очереди: {position}.")
                } else {
                    format!("Searching for \"{query}\"; it will be number {position} in the queue.")
                }
            }
            Self::AlreadyRequested(query) => {
                if ru {
                    format!("«{query}» уже ищу.")
                } else {
                    format!("Already searching for \"{query}\".")
                }
            }
            Self::NotFound { query, reason } => {
                if ru {
                    format!("Не получилось включить «{query}»: {reason}")
                } else {
                    format!("Could not play \"{query}\": {reason}")
                }
            }
            Self::NothingToPlay => pick(
                "What should I play? Name an artist, a song or a genre.",
                "Что включить? Назовите исполнителя, песню или жанр.",
            ),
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
            Self::Queue { titles, searching } if titles.is_empty() && searching.is_empty() => {
                pick("The queue is empty.", "Очередь пуста.")
            }
            Self::Queue { titles, searching } => {
                let mark = if ru { "ищу" } else { "searching" };
                titles
                    .iter()
                    .cloned()
                    .chain(searching.iter().map(|q| format!("{q} ({mark})")))
                    .enumerate()
                    .map(|(i, t)| format!("{}. {t}", i + 1))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            Self::Volume(level) => {
                if ru {
                    format!("Громкость {level}%.")
                } else {
                    format!("Volume {level}%.")
                }
            }
            Self::VolumeCapped(level) => {
                if ru {
                    format!(
                        "Громкость {level}%: выше нельзя, это предел в настройках (volume_ceiling)."
                    )
                } else {
                    format!(
                        "Volume {level}%: that is the limit set in the settings (volume_ceiling)."
                    )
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
            Self::Voice(speaker) => {
                if ru {
                    format!("Теперь я говорю голосом: {speaker}.")
                } else {
                    format!("Now speaking as {speaker}.")
                }
            }
            Self::Speed(percent) => {
                if ru {
                    format!("Скорость речи {percent}%.")
                } else {
                    format!("Speaking rate {percent}%.")
                }
            }
            Self::VoiceReset => pick("Back to my usual voice.", "Вернула обычный голос."),
            Self::Voices(lines) => lines.join("\n"),
            Self::SoundPlayed(name) => {
                if ru {
                    format!("Звук: {name}")
                } else {
                    format!("Sound: {name}")
                }
            }
            Self::NoSound(name) => {
                if ru {
                    format!("Не нашла звук «{name}». Список: /sounds")
                } else {
                    format!("No sound called \"{name}\". See /sounds")
                }
            }
            Self::Sounds(names) if names.is_empty() => pick(
                "The soundpad is empty; add sounds in the dashboard or with `sintra sounds seed`.",
                "Саундпад пуст: добавьте звуки в панели или командой `sintra sounds seed`.",
            ),
            Self::Sounds(names) => names.join(", "),
            Self::Recording(report) => report.text(locale),
        }
    }

    /// Whether a spoken request should hear this report. Transport changes
    /// are audible by themselves, so speaking them would only interrupt; a
    /// search is announced once, when it plays or fails.
    pub fn worth_saying(&self) -> bool {
        if let Self::Recording(report) = self {
            return report.worth_saying();
        }
        matches!(
            self,
            Self::Playing(_)
                | Self::Queued(_)
                | Self::NowPlaying(_)
                | Self::Queue { .. }
                | Self::NotFound { .. }
                | Self::NothingToPlay
                | Self::VolumeCapped(_)
                | Self::Voice(_)
                | Self::Speed(_)
                | Self::VoiceReset
                | Self::Voices(_)
                | Self::NoSound(_)
                | Self::Sounds(_)
        )
    }
}
