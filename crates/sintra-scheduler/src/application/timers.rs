//! Timers by voice or a typed phrase, without the LLM: set, ask what is
//! left, cancel. The ACL is checked here, as the tool registry would.

use crate::application::access::require;
use crate::application::requester::Requester;
use crate::application::service::{Plan, Scheduler};
use crate::domain::error::ScheduleError;
use crate::domain::job::{Job, JobKind};
use crate::domain::schedule::Schedule;
use crate::domain::target::DeliverTo;
use crate::domain::text::{self, duration, pick};
use jiff::{SignedDuration, Timestamp};

/// Longest timer.
const MAX_TIMER_SECONDS: u64 = 24 * 3600;

/// A timer request recognized in a phrase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerAction {
    /// "поставь таймер на 5 минут", "set a timer for 10 minutes".
    Set {
        /// The countdown.
        seconds: u64,
        /// "таймер паста на 10 минут".
        name: Option<String>,
    },
    /// "сколько осталось на таймере".
    Remaining,
    /// "отмени таймер"; with a name, that timer.
    Cancel {
        /// The timer's name, if said.
        name: Option<String>,
    },
}

impl TimerAction {
    /// The tool capability the action needs.
    pub fn capability(&self) -> &'static str {
        match self {
            Self::Set { .. } => "timer.set",
            Self::Remaining => "timer.list",
            Self::Cancel { .. } => "timer.cancel",
        }
    }
}

impl Scheduler {
    /// Runs a timer phrase and returns the reply in the caller's language.
    pub async fn timer(&self, requester: &Requester, action: TimerAction) -> String {
        let locale = requester.principal.locale;
        match self.run_timer(requester, action).await {
            Ok(reply) => reply,
            Err(error) => text::refusal(&error, locale),
        }
    }

    /// Starts a countdown delivered as asked.
    pub async fn set_timer(
        &self,
        requester: &Requester,
        seconds: u64,
        name: Option<String>,
        deliver_to: DeliverTo,
    ) -> Result<Job, ScheduleError> {
        if !(1..=MAX_TIMER_SECONDS).contains(&seconds) {
            return Err(ScheduleError::Invalid(
                "a timer runs from 1 second to 24 hours".into(),
            ));
        }
        let at = Timestamp::now() + SignedDuration::from_secs(i64::try_from(seconds).unwrap_or(0));
        let plan = Plan {
            kind: JobKind::Timer { name, seconds },
            schedule: Schedule::Once { at },
            zone: self.zone_for(requester, None)?,
            deliver_to,
            recipient: None,
        };
        self.create(requester, plan).await
    }

    async fn run_timer(
        &self,
        requester: &Requester,
        action: TimerAction,
    ) -> Result<String, ScheduleError> {
        self.ensure_enabled()?;
        require(&self.gate, requester, action.capability())?;
        let locale = requester.principal.locale;
        let now = Timestamp::now();
        match action {
            TimerAction::Set { seconds, name } => {
                let job = self
                    .set_timer(requester, seconds, name, DeliverTo::Here)
                    .await?;
                Ok(text::created(&job, now))
            }
            TimerAction::Remaining => {
                let timers = self.list(requester, &["timer"]).await?;
                if timers.is_empty() {
                    return Ok(pick(locale, "No timers are running.", "Таймеров нет.").to_owned());
                }
                Ok(timers
                    .iter()
                    .map(|job| remaining(job, now))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            TimerAction::Cancel { name } => {
                let timers = self.list(requester, &["timer"]).await?;
                let wanted = name.as_deref().map(str::to_lowercase);
                let found = timers.into_iter().find(|job| match (&job.kind, &wanted) {
                    (JobKind::Timer { name: Some(n), .. }, Some(w)) => &n.to_lowercase() == w,
                    (_, Some(_)) => false,
                    (_, None) => true,
                });
                let job = found.ok_or(ScheduleError::NotFound)?;
                let job = self.cancel(requester, job.id).await?;
                Ok(text::cancelled(&job))
            }
        }
    }
}

/// "Таймер «паста»: осталось 4 минуты 10 секунд."
fn remaining(job: &Job, now: Timestamp) -> String {
    let locale = job.locale;
    let left = job
        .next_run
        .map_or(0, |next| u64::try_from((next - now).as_secs()).unwrap_or(0));
    let what = text::summary(job);
    let mut chars = what.chars();
    let what = chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect::<String>())
        .unwrap_or_default();
    let left = duration(left, locale);
    match locale {
        sintra_shared::Locale::Ru => format!("{what}: осталось {left}."),
        sintra_shared::Locale::En => format!("{what}: {left} left."),
    }
}
