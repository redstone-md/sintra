//! What the scheduler says to people, in Russian and English.

mod words;

pub(crate) use words::pick;
pub use words::{clock, duration, local_time};

use crate::domain::error::ScheduleError;
use crate::domain::job::{Job, JobKind};
use crate::domain::schedule::Schedule;
use jiff::Timestamp;
use sintra_shared::Locale;

/// The message a job delivers when it runs. Tasks deliver the agent's answer
/// instead.
pub fn announcement(job: &Job, now: Timestamp) -> String {
    let locale = job.locale;
    match &job.kind {
        JobKind::Timer {
            name: Some(name), ..
        } => match locale {
            Locale::Ru => format!("Таймер «{name}» закончился."),
            Locale::En => format!("Timer “{name}” is done."),
        },
        JobKind::Timer { seconds, .. } => match locale {
            Locale::Ru => format!("Таймер на {} закончился.", duration(*seconds, locale)),
            Locale::En => format!("Your {} timer is done.", duration(*seconds, locale)),
        },
        JobKind::Alarm { label } => {
            let time = clock(now, &job.zone);
            match (locale, label) {
                (Locale::Ru, Some(label)) => format!("Будильник, {time}: {label}."),
                (Locale::Ru, None) => format!("Будильник! Сейчас {time}."),
                (Locale::En, Some(label)) => format!("Alarm, {time}: {label}."),
                (Locale::En, None) => format!("Alarm! It's {time}."),
            }
        }
        JobKind::Reminder { text } => format!("{} {text}", pick(locale, "Reminder:", "Напоминаю:")),
        JobKind::Task { prompt } => prompt.clone(),
    }
}

/// The note for a one-shot job that was due while Sintra was down.
pub fn missed(job: &Job, due: Timestamp) -> String {
    let when = local_time(due, &job.zone);
    let what = summary(job);
    match job.locale {
        Locale::Ru => format!("Пропущено, пока я была выключена ({when}): {what}"),
        Locale::En => format!("Missed while I was offline ({when}): {what}"),
    }
}

/// A short description of what a job does.
pub fn summary(job: &Job) -> String {
    let locale = job.locale;
    match &job.kind {
        JobKind::Timer { name, seconds } => match (locale, name) {
            (Locale::Ru, Some(name)) => format!("таймер «{name}»"),
            (Locale::En, Some(name)) => format!("timer “{name}”"),
            (_, None) => format!(
                "{} {}",
                pick(locale, "timer", "таймер на"),
                duration(*seconds, locale)
            ),
        },
        JobKind::Alarm { label } => match label {
            Some(label) => format!("{} «{label}»", pick(locale, "alarm", "будильник")),
            None => pick(locale, "alarm", "будильник").to_owned(),
        },
        JobKind::Reminder { text } => {
            format!("{} «{text}»", pick(locale, "reminder", "напоминание"))
        }
        JobKind::Task { prompt } => format!("{} «{prompt}»", pick(locale, "task", "задача")),
    }
}

/// How a job repeats, or an empty string for a one-shot job.
pub fn repetition(schedule: &Schedule, locale: Locale) -> String {
    match schedule {
        Schedule::Once { .. } => String::new(),
        Schedule::Every { seconds, .. } => {
            format!(
                "{} {}",
                pick(locale, "every", "каждые"),
                duration(*seconds, locale)
            )
        }
        Schedule::Cron { pattern } => format!("cron {pattern}"),
    }
}

/// One line of a job list: "#12 таймер «паста» — 4 минуты 10 секунд left".
pub fn line(job: &Job, now: Timestamp) -> String {
    let locale = job.locale;
    let mut text = format!("#{} {}", job.id, summary(job));
    if let Some(next) = job.next_run {
        if matches!(job.kind, JobKind::Timer { .. }) {
            let left = u64::try_from((next - now).as_secs()).unwrap_or(0);
            let left = duration(left, locale);
            text.push_str(&match locale {
                Locale::Ru => format!(" — осталось {left}"),
                Locale::En => format!(" — {left} left"),
            });
        } else {
            text.push_str(&format!(" — {}", local_time(next, &job.zone)));
        }
    }
    let repeats = repetition(&job.schedule, locale);
    if !repeats.is_empty() {
        text.push_str(&format!(", {repeats}"));
    }
    text
}

/// A whole list, or a note that nothing is scheduled.
pub fn list(jobs: &[Job], now: Timestamp, locale: Locale) -> String {
    if jobs.is_empty() {
        return pick(locale, "Nothing is scheduled.", "Ничего не запланировано.").to_owned();
    }
    jobs.iter()
        .map(|job| line(job, now))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The confirmation for a new job.
pub fn created(job: &Job, now: Timestamp) -> String {
    let locale = job.locale;
    let what = summary(job);
    let mut text = match (locale, job.next_run) {
        (Locale::Ru, Some(next)) => format!(
            "Готово: {what}, #{}, {}",
            job.id,
            local_time(next, &job.zone)
        ),
        (Locale::En, Some(next)) => format!(
            "Done: {what}, #{}, at {}",
            job.id,
            local_time(next, &job.zone)
        ),
        (_, None) => format!("#{} {what}", job.id),
    };
    if let (JobKind::Timer { .. }, Some(next)) = (&job.kind, job.next_run) {
        let left = u64::try_from((next - now).as_secs()).unwrap_or(0);
        text = match locale {
            Locale::Ru => format!(
                "Готово: {what}, сработает через {}.",
                duration(left, locale)
            ),
            Locale::En => format!("Done: {what}, rings in {}.", duration(left, locale)),
        };
    }
    text
}

/// The confirmation for a cancelled job.
pub fn cancelled(job: &Job) -> String {
    format!(
        "{} {}",
        pick(job.locale, "Cancelled:", "Отменено:"),
        summary(job)
    )
}

/// A refusal in the person's language.
pub fn refusal(error: &ScheduleError, locale: Locale) -> String {
    match error {
        ScheduleError::Disabled => pick(
            locale,
            "Reminders are turned off.",
            "Напоминания выключены.",
        )
        .to_owned(),
        ScheduleError::InThePast => pick(
            locale,
            "That time has already passed.",
            "Это время уже прошло.",
        )
        .to_owned(),
        ScheduleError::TooMany(max) => match locale {
            Locale::Ru => format!("Слишком много активных напоминаний: не больше {max}."),
            Locale::En => format!("Too many active reminders: at most {max}."),
        },
        ScheduleError::Forbidden(_) => pick(
            locale,
            "You are not allowed to do that.",
            "Вам это не разрешено.",
        )
        .to_owned(),
        ScheduleError::NotFound => {
            pick(locale, "No such reminder.", "Такого напоминания нет.").to_owned()
        }
        ScheduleError::Invalid(reason) => reason.clone(),
        ScheduleError::Storage(_) => pick(
            locale,
            "Reminders are unavailable right now.",
            "Напоминания сейчас недоступны.",
        )
        .to_owned(),
    }
}
