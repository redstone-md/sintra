//! The host's answers to commands, in the principal's language.

use crate::domain::report::{ContextReport, ModelChoice, ModelLabel, StatusReport, duration, list};
use sintra_channels::COMMAND_MENU;
use sintra_shared::Locale;

/// A command's answer before it is put into words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandReply {
    /// The greeting and the command list.
    Start,
    /// The command list.
    Help,
    /// The history is gone.
    Cleared,
    /// The history store failed.
    StorageFailed,
    /// A running turn was cancelled.
    Stopped,
    /// Nothing ran in this conversation.
    NothingToStop,
    /// The `/context` report.
    Context(ContextReport),
    /// `/btw` came without a question.
    BtwUsage,
    /// `/model` without an argument.
    Model(ModelChoice),
    /// The named provider now goes first.
    ModelSwitched(ModelLabel),
    /// No configured provider has the name.
    ModelUnknown {
        /// The name asked for.
        name: String,
        /// The names there are.
        available: Vec<ModelLabel>,
    },
    /// The ACL does not grant `command.model`.
    ModelDenied,
    /// The `/status` report.
    Status(StatusReport),
    /// `/use` came without a skill name.
    UseUsage,
}

impl CommandReply {
    /// The text in `locale`.
    pub fn text(&self, locale: Locale) -> String {
        let ru = locale == Locale::Ru;
        let pick = |en: &str, ru_text: &str| if ru { ru_text } else { en }.to_owned();
        match self {
            Self::Start => {
                let hello = pick(
                    "Hi! I'm Sintra, your assistant. Write me anything.",
                    "Привет! Я Синтра, ваш ассистент. Пишите что угодно.",
                );
                format!("{hello}\n\n{}", help(locale))
            }
            Self::Help => help(locale),
            Self::Cleared => pick(
                "Done: this conversation's history is cleared.",
                "Готово: история этого разговора удалена.",
            ),
            Self::StorageFailed => pick(
                "Couldn't reach the conversation history. Try again later.",
                "Не удалось обратиться к истории разговора. Попробуйте позже.",
            ),
            Self::Stopped => pick("Stopped.", "Остановлено."),
            Self::NothingToStop => pick(
                "Nothing is running right now.",
                "Сейчас нечего останавливать.",
            ),
            Self::Context(report) => context(report, ru),
            Self::BtwUsage => pick(
                "Put the question after the command: /btw what does “serendipity” mean?",
                "Напишите вопрос после команды: /btw что значит «серендипность»?",
            ),
            Self::Model(choice) => model(choice, ru),
            Self::ModelSwitched(label) => {
                if ru {
                    format!(
                        "Теперь этот разговор сначала идёт через {label}, остальные провайдеры остаются запасными."
                    )
                } else {
                    format!(
                        "This conversation now tries {label} first; the other providers stay as fallbacks."
                    )
                }
            }
            Self::ModelUnknown { name, available } => {
                if ru {
                    format!(
                        "Провайдера «{name}» нет в настройках. Есть: {}.",
                        list(available)
                    )
                } else {
                    format!(
                        "There is no provider called “{name}”. Configured: {}.",
                        list(available)
                    )
                }
            }
            Self::ModelDenied => pick(
                "You are not allowed to switch the model.",
                "Вам нельзя менять модель.",
            ),
            Self::Status(report) => status(report, ru),
            Self::UseUsage => pick(
                "Put a skill name and the request after the command: /use weather Paris",
                "Напишите имя навыка и запрос после команды: /use weather Москва",
            ),
        }
    }
}

fn help(locale: Locale) -> String {
    let title = match locale {
        Locale::Ru => "Команды:",
        Locale::En => "Commands:",
    };
    let lines = COMMAND_MENU
        .iter()
        .map(|c| format!("/{} — {}", c.name, c.description.get(locale)));
    std::iter::once(title.to_owned())
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n")
}

fn label(model: Option<&ModelLabel>, ru: bool) -> String {
    model.map_or_else(
        || {
            if ru {
                "провайдеры LLM не настроены"
            } else {
                "no LLM providers are configured"
            }
            .to_owned()
        },
        ModelLabel::to_string,
    )
}

fn context(report: &ContextReport, ru: bool) -> String {
    let model = label(report.model.as_ref(), ru);
    let ContextReport {
        messages,
        tokens,
        summary,
        ..
    } = report;
    if ru {
        let summary = if *summary { "есть" } else { "нет" };
        format!(
            "Контекст разговора:\n• сообщений: {messages}\n• примерно токенов: {tokens}\n• сводка ранних сообщений: {summary}\n• модель: {model}"
        )
    } else {
        let summary = if *summary { "yes" } else { "no" };
        format!(
            "Context of this conversation:\n• messages: {messages}\n• estimated tokens: {tokens}\n• summary of earlier messages: {summary}\n• model: {model}"
        )
    }
}

fn model(choice: &ModelChoice, ru: bool) -> String {
    let current = label(choice.current.as_ref(), ru);
    let available = list(&choice.available);
    if ru {
        format!("Модель разговора: {current}.\nВ настройках: {available}.\nСменить: /model <имя>.")
    } else {
        format!(
            "Model of this conversation: {current}.\nConfigured: {available}.\nSwitch with /model <name>."
        )
    }
}

fn status(report: &StatusReport, ru: bool) -> String {
    let model = label(report.model.as_ref(), ru);
    let StatusReport {
        version,
        providers,
        ready,
        busy,
        ..
    } = report;
    if ru {
        let uptime = duration(report.uptime, ["дн", "ч", "мин"]);
        let busy = if *busy {
            "Здесь сейчас готовится ответ."
        } else {
            "Здесь сейчас ничего не выполняется."
        };
        format!(
            "Синтра {version}, работает {uptime}.\nМодель: {model}.\nПровайдеры: готовы {ready} из {providers}.\n{busy}"
        )
    } else {
        let uptime = duration(report.uptime, ["d", "h", "min"]);
        let busy = if *busy {
            "An answer is in progress here."
        } else {
            "Nothing is running here."
        };
        format!(
            "Sintra {version}, up {uptime}.\nModel: {model}.\nProviders: {ready} of {providers} ready.\n{busy}"
        )
    }
}
