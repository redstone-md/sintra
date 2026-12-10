//! Tool arguments read into scheduler requests.

use super::kind::Kind;
use jiff::Timestamp;
use jiff::civil::{Date, Weekday};
use serde_json::{Value, json};
use sintra_scheduler::domain::when::{duration_seconds, instant, time_of_day, weekday};
use sintra_scheduler::{DeliverTo, Job, JobKind, Schedule, ScheduleError, Zone};

/// A trimmed, non-empty string argument.
pub(super) fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

/// A required string argument.
pub(super) fn required<'a>(args: &'a Value, key: &str) -> Result<&'a str, ScheduleError> {
    text(args, key).ok_or_else(|| ScheduleError::Invalid(format!("{key} is required")))
}

pub(super) fn deliver_to(args: &Value) -> Result<DeliverTo, ScheduleError> {
    text(args, "deliver_to").unwrap_or("here").parse()
}

/// The schedule from `at`, `in`, `every` and `cron`: one first-run field,
/// optionally with `every`, or `cron` alone.
pub(super) fn schedule(
    args: &Value,
    zone: &Zone,
    now: Timestamp,
) -> Result<Schedule, ScheduleError> {
    let first = match (text(args, "at"), text(args, "in")) {
        (Some(_), Some(_)) => {
            return Err(ScheduleError::Invalid(
                "give either at or in, not both".into(),
            ));
        }
        (Some(at), None) => Some(instant(at, zone)?),
        (None, Some(after)) => {
            let seconds = i64::try_from(duration_seconds(after)?).unwrap_or(i64::MAX);
            Some(now + jiff::SignedDuration::from_secs(seconds))
        }
        (None, None) => None,
    };
    match (first, text(args, "every"), text(args, "cron")) {
        (_, Some(_), Some(_)) => Err(ScheduleError::Invalid("give either every or cron".into())),
        (None, None, Some(pattern)) => Schedule::cron(pattern),
        (Some(_), None, Some(_)) => Err(ScheduleError::Invalid(
            "cron sets its own times; leave out at and in".into(),
        )),
        (first, Some(every), None) => {
            Schedule::every(duration_seconds(every)?, first.unwrap_or(now))
        }
        (Some(at), None, None) => Ok(Schedule::Once { at }),
        (None, None, None) => Err(ScheduleError::Invalid(
            "say when: at, in, every or cron".into(),
        )),
    }
}

/// The alarm's schedule: repeating on `days`, once on `date`, or once at the
/// next time the clock shows `time`.
pub(super) fn alarm(args: &Value, zone: &Zone, now: Timestamp) -> Result<Schedule, ScheduleError> {
    let time = time_of_day(required(args, "time")?)?;
    let days = days(args)?;
    if !days.is_empty() {
        return Ok(Schedule::at_time(time, &days));
    }
    if let Some(date) = text(args, "date") {
        let date: Date = date
            .parse()
            .map_err(|_| ScheduleError::Invalid(format!("cannot read the date {date:?}")))?;
        let at = instant(&date.to_datetime(time).to_string(), zone)?;
        return Ok(Schedule::Once { at });
    }
    let at = Schedule::at_time(time, &[])
        .first(now, zone)
        .ok_or_else(|| ScheduleError::Invalid("no such time".into()))?;
    Ok(Schedule::Once { at })
}

fn days(args: &Value) -> Result<Vec<Weekday>, ScheduleError> {
    use Weekday::{Friday, Monday, Saturday, Sunday, Thursday, Tuesday, Wednesday};
    let mut days = Vec::new();
    for name in args
        .get("days")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        match name.trim().to_lowercase().as_str() {
            "daily" | "every day" => days.extend([
                Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday,
            ]),
            "weekdays" => days.extend([Monday, Tuesday, Wednesday, Thursday, Friday]),
            "weekends" => days.extend([Saturday, Sunday]),
            other => days.push(weekday(other)?),
        }
    }
    Ok(days)
}

/// A job as the model sees it.
pub(super) fn job_json(job: &Job) -> Value {
    let next = job
        .next_run
        .map(|t| t.to_zoned_datetime(job.zone.tz()).to_string());
    let what = match &job.kind {
        JobKind::Timer { name, seconds } => json!({"name": name, "seconds": seconds}),
        JobKind::Alarm { label } => json!({"label": label}),
        JobKind::Reminder { text } => json!({"text": text}),
        JobKind::Task { prompt } => json!({"prompt": prompt}),
    };
    json!({
        "id": job.id.0,
        "kind": job.kind.name(),
        "what": what,
        "next_run": next,
        "repeats": job.schedule.repeats(),
        "deliver_to": job.deliver_to,
        "for": job.recipient.as_str(),
    })
}

/// The id argument.
pub(super) fn id(args: &Value) -> Option<i64> {
    args.get("id").and_then(Value::as_i64)
}

/// Whether a list or cancel tool covers `job`.
pub(super) fn covers(kind: Kind, job: &Job) -> bool {
    kind.job_kinds().contains(&job.kind.name())
}
