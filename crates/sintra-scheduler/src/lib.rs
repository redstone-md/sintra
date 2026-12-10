//! Scheduler domain.
//!
//! Timers, alarms, reminders and scheduled agent tasks, kept as [`Job`]s in a
//! [`JobStore`] (`sintra.db` in production). The [`Scheduler`] creates,
//! lists and cancels them under the ACL; the [`SchedulerRunner`] sleeps until
//! the next job is due, runs it and delivers its message through a
//! [`DeliveryPort`], trying the requested place first and falling back to a
//! direct message. Times are read in IANA zones with `jiff`; cron patterns
//! are evaluated by `croner`. [`watch`] holds the watches: hooks that poll
//! an address and start an agent turn when the part they follow changes.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod watch;

pub use application::access::{MESSAGE_OTHERS_CAPABILITY, OTHERS_CAPABILITY};
pub use application::requester::Requester;
pub use application::runner::SchedulerRunner;
pub use application::service::{Plan, Scheduler, SchedulerSettings};
pub use application::timers::TimerAction;
pub use domain::error::ScheduleError;
pub use domain::job::{Job, JobId, JobKind, JobState, Owner};
pub use domain::ports::{DeliveryPort, JobFilter, JobStore, TaskPort, TaskRun};
pub use domain::schedule::Schedule;
pub use domain::target::{DeliverTo, Route, Spot};
pub use domain::zone::Zone;
pub use infrastructure::memory::MemoryJobs;
pub use watch::application::runner::WatchRunner;
pub use watch::application::service::{WatchPlan, Watcher};
pub use watch::application::settings::WatchSettings;
pub use watch::domain::error::WatchError;
pub use watch::domain::ports::{WatchFilter, WatchRun, WatchSource, WatchStore, WatchTurns};
pub use watch::domain::source::{Extract, HeaderValue, Source};
pub use watch::domain::value::Observed;
pub use watch::domain::watch::{Watch, WatchId, WatchState};
pub use watch::infrastructure::memory::MemoryWatches;
