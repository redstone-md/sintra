//! The scheduler tools: names, descriptions, risk and argument schemas.

use crate::domain::tool::Risk;
use serde_json::{Value, json};
use sintra_scheduler::DeliverTo;

/// Which tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    TimerSet,
    TimerList,
    TimerCancel,
    AlarmSet,
    AlarmList,
    AlarmCancel,
    ReminderSet,
    ReminderList,
    ReminderCancel,
    Task,
    MessageSend,
}

pub(super) const ALL: [Kind; 11] = [
    Kind::TimerSet,
    Kind::TimerList,
    Kind::TimerCancel,
    Kind::AlarmSet,
    Kind::AlarmList,
    Kind::AlarmCancel,
    Kind::ReminderSet,
    Kind::ReminderList,
    Kind::ReminderCancel,
    Kind::Task,
    Kind::MessageSend,
];

/// Said in every description that takes a time: models have no clock.
const ABSOLUTE: &str = "Natural-language times are yours to resolve: call time.now first, then pass absolute ISO 8601 date-times with an offset (2026-12-11T08:00:00+03:00) or ISO 8601 durations (PT10M, PT1H30M), never words like \"tomorrow\".";

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::TimerSet => "timer.set",
            Self::TimerList => "timer.list",
            Self::TimerCancel => "timer.cancel",
            Self::AlarmSet => "alarm.set",
            Self::AlarmList => "alarm.list",
            Self::AlarmCancel => "alarm.cancel",
            Self::ReminderSet => "reminder.set",
            Self::ReminderList => "reminder.list",
            Self::ReminderCancel => "reminder.cancel",
            Self::Task => "schedule.task",
            Self::MessageSend => "message.send",
        }
    }

    /// The job kinds a list or cancel tool covers.
    pub(super) fn job_kinds(self) -> &'static [&'static str] {
        match self {
            Self::TimerList | Self::TimerCancel => &["timer"],
            Self::AlarmList | Self::AlarmCancel => &["alarm"],
            _ => &["reminder", "task"],
        }
    }

    pub(super) fn risk(self) -> Risk {
        match self {
            Self::TimerList | Self::AlarmList | Self::ReminderList => Risk::Read,
            Self::Task => Risk::Sensitive,
            Self::MessageSend => Risk::Exfil,
            _ => Risk::Act,
        }
    }

    pub(super) fn description(self) -> String {
        let text = match self {
            Self::TimerSet => {
                "Start a countdown timer (\"timer for 5 minutes\", \"pasta timer 10 min\"). When it ends the user is told where they asked: the same chat or, if they spoke, aloud in the voice room."
            }
            Self::TimerList => "List running timers with the time left.",
            Self::TimerCancel => {
                "Cancel a timer by id or name; without either, the one ending soonest."
            }
            Self::AlarmSet => {
                "Set an alarm at a time of day, once (the next time that clock time comes, or on `date`) or repeating on weekdays."
            }
            Self::AlarmList => "List alarms.",
            Self::AlarmCancel => "Cancel an alarm by id.",
            Self::ReminderSet => {
                "Remind the user (or, if allowed, another person from acl.toml) of something at a time, after a duration, or repeating (every interval or a cron pattern). The reminder is delivered where it was asked unless deliver_to says otherwise."
            }
            Self::ReminderList => {
                "List the user's reminders and scheduled tasks with their ids and next times."
            }
            Self::ReminderCancel => "Cancel a reminder or scheduled task by id.",
            Self::Task => {
                "Schedule an agent request to run later or repeatedly as the user, such as \"every morning at 8 tell me the weather\" (cron \"0 8 * * *\"). The answer is delivered like a reminder. Write `prompt` as the request to answer at that time."
            }
            Self::MessageSend => {
                "Send a message now: to here, the user's dm, voice (spoken in the voice room they are in), telegram or discord, to another person by acl.toml id, or to <channel>:<conversation>. Other people and other chats need permission."
            }
        };
        match self {
            Self::TimerSet | Self::AlarmSet | Self::ReminderSet | Self::Task => {
                format!("{text} {ABSOLUTE}")
            }
            _ => text.to_owned(),
        }
    }

    pub(super) fn parameters(self) -> Value {
        let deliver_to = json!({
            "type": "string",
            "enum": DeliverTo::NAMES,
            "description": "Where to deliver: here (default; spoken if asked by voice), dm, voice, telegram or discord"
        });
        let timezone = json!({"type": "string", "description": "IANA zone for local times and cron; omit for the user's own"});
        let id = json!({"type": "integer", "description": "Job id from the list"});
        let when = json!({
            "at": {"type": "string", "description": "First run as an ISO 8601 date-time with offset"},
            "in": {"type": "string", "description": "First run after this ISO 8601 duration, e.g. PT20M"},
            "every": {"type": "string", "description": "Repeat at this ISO 8601 interval, at least PT1M"},
            "cron": {"type": "string", "description": "Repeat on a 5-field cron pattern in the zone, e.g. \"0 8 * * 1-5\""},
        });
        let object = |properties: Value, required: &[&str]| json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false});
        let mut timed = when.clone();
        let merge = |target: &mut Value, extra: Value| {
            if let (Some(t), Some(e)) = (target.as_object_mut(), extra.as_object()) {
                t.extend(e.clone());
            }
        };
        match self {
            Self::TimerSet => object(
                json!({
                    "duration": {"type": "string", "description": "ISO 8601 duration, e.g. PT5M"},
                    "name": {"type": "string", "description": "Optional name, e.g. pasta"},
                    "deliver_to": deliver_to,
                }),
                &["duration"],
            ),
            Self::TimerCancel => object(
                json!({"id": id, "name": {"type": "string", "description": "Timer name"}}),
                &[],
            ),
            Self::AlarmSet => object(
                json!({
                    "time": {"type": "string", "description": "Local time of day, HH:MM"},
                    "days": {"type": "array", "items": {"type": "string"}, "description": "Repeat days: mon..sun, or daily, weekdays, weekends; omit for once"},
                    "date": {"type": "string", "description": "YYYY-MM-DD for a one-time alarm on that date"},
                    "label": {"type": "string"},
                    "timezone": timezone,
                    "deliver_to": deliver_to,
                }),
                &["time"],
            ),
            Self::AlarmCancel | Self::ReminderCancel => object(json!({"id": id}), &["id"]),
            Self::ReminderSet | Self::Task => {
                let (field, about) = if self == Self::Task {
                    ("prompt", "The request to answer when it runs")
                } else {
                    ("text", "What to remind of, in the user's words")
                };
                merge(
                    &mut timed,
                    json!({
                        field: {"type": "string", "description": about},
                        "timezone": timezone,
                        "deliver_to": deliver_to,
                    }),
                );
                if self == Self::ReminderSet {
                    merge(
                        &mut timed,
                        json!({"for_person": {"type": "string", "description": "acl.toml id of another person; needs permission"}}),
                    );
                }
                object(timed, &[field])
            }
            Self::MessageSend => object(
                json!({
                    "text": {"type": "string"},
                    "to": {"type": "string", "description": "here, dm, voice, telegram, discord, a person id, or <channel>:<conversation>; default here"},
                }),
                &["text"],
            ),
            Self::TimerList | Self::AlarmList | Self::ReminderList => object(json!({}), &[]),
        }
    }
}
