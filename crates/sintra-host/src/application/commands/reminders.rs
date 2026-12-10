//! `/reminders`: the sender's timers, alarms, reminders and tasks, and
//! cancelling one by its number.

use super::CommandService;
use jiff::Timestamp;
use sintra_scheduler::domain::text;
use sintra_scheduler::{JobId, ScheduleError};
use sintra_shared::Locale;
use sintra_tools::ToolContext;

impl CommandService {
    /// The list, or the result of cancelling job `argument`.
    pub(super) async fn reminders(&self, ctx: &ToolContext, argument: Option<&str>) -> String {
        let locale = ctx.principal.locale;
        let Some(scheduler) = &self.scheduler else {
            return text::refusal(&ScheduleError::Disabled, locale);
        };
        let who = ctx.requester();
        let result = match argument {
            None => scheduler.list(&who, &[]).await.map(|jobs| {
                let list = text::list(&jobs, Timestamp::now(), locale);
                if jobs.is_empty() {
                    list
                } else {
                    format!("{list}\n\n{}", hint(locale))
                }
            }),
            Some(argument) => match argument.trim().trim_start_matches('#').parse::<i64>() {
                Ok(id) => scheduler
                    .cancel(&who, JobId(id))
                    .await
                    .map(|job| text::cancelled(&job)),
                Err(_) => Ok(hint(locale).to_owned()),
            },
        };
        result.unwrap_or_else(|error| text::refusal(&error, locale))
    }
}

fn hint(locale: Locale) -> &'static str {
    match locale {
        Locale::Ru => "Отменить: /reminders <номер>",
        Locale::En => "To cancel: /reminders <number>",
    }
}
