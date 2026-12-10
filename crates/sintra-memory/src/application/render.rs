//! Memory and profiles in words, for tool results and chat commands.

use crate::application::service::Remembered;
use crate::domain::fact::Fact;
use crate::domain::profile::{Profile, ProfileField};
use sintra_shared::Locale;

/// The label of a profile field in `locale`.
pub fn field_label(field: ProfileField, locale: Locale) -> &'static str {
    let (en, ru) = match field {
        ProfileField::HomeCity => ("Home city", "Город"),
        ProfileField::Timezone => ("Time zone", "Часовой пояс"),
        ProfileField::CallMe => ("Name to use", "Как обращаться"),
        ProfileField::Address => ("Address", "Обращение"),
        ProfileField::Language => ("Language", "Язык"),
        ProfileField::Tone => ("Tone", "Тон"),
        ProfileField::Length => ("Reply length", "Длина ответов"),
    };
    pick(locale, en, ru)
}

/// One fact as a line, with its key and pin.
pub fn fact_line(fact: &Fact, locale: Locale) -> String {
    let mut line = match &fact.key {
        Some(key) => format!("[{key}] {}", fact.text),
        None => fact.text.clone(),
    };
    if fact.pinned {
        line.push_str(pick(locale, " (pinned)", " (закреплено)"));
    }
    line
}

/// The facts numbered from 1, as `/memory forget N` takes them.
pub fn facts(facts: &[Fact], locale: Locale) -> String {
    if facts.is_empty() {
        return pick(
            locale,
            "I don't remember anything about you yet.",
            "Я пока ничего о вас не помню.",
        )
        .into();
    }
    let heading = pick(locale, "What I remember", "Что я помню");
    let mut text = format!("{heading} ({}):", facts.len());
    for (i, fact) in facts.iter().enumerate() {
        text.push_str(&format!("\n{}. {}", i + 1, fact_line(fact, locale)));
    }
    text
}

/// The profile fields that are set, one per line.
pub fn profile(profile: &Profile, locale: Locale) -> String {
    let lines: Vec<String> = ProfileField::ALL
        .iter()
        .filter_map(|&field| {
            let value = profile.get(field)?;
            Some(format!("{}: {value}", field_label(field, locale)))
        })
        .collect();
    if lines.is_empty() {
        return pick(
            locale,
            "Your profile is empty. Tell me your city, how to address you or how to talk to you.",
            "Профиль пуст. Скажите мне свой город, как к вам обращаться или как с вами говорить.",
        )
        .into();
    }
    let heading = pick(locale, "Your profile", "Ваш профиль");
    format!("{heading}:\n{}", lines.join("\n"))
}

/// The result of a remember request.
pub fn remembered(result: &Remembered, locale: Locale) -> String {
    match result {
        Remembered::Added(fact) => format!(
            "{} {}",
            pick(locale, "Remembered:", "Запомнено:"),
            fact.text
        ),
        Remembered::Updated(fact) => {
            format!("{} {}", pick(locale, "Updated:", "Обновлено:"), fact.text)
        }
        Remembered::Profile(field, value) => format!(
            "{} {}: {value}",
            pick(locale, "Saved to the profile.", "Сохранено в профиль."),
            field_label(*field, locale)
        ),
    }
}

/// The confirmation of a forget request.
pub fn forgotten(text: &str, locale: Locale) -> String {
    format!("{} {text}", pick(locale, "Forgotten:", "Забыто:"))
}

fn pick(locale: Locale, en: &'static str, ru: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::Ru => ru,
    }
}
