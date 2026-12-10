//! Why a scheduling request was refused.

use sintra_shared::{DomainError, ErrorKind};

/// A scheduler failure. Messages are English, for logs and the model; the
/// channels word them for people through [`crate::domain::text`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    /// `[scheduler] enabled = false`.
    #[error("the scheduler is turned off")]
    Disabled,
    /// A time, duration, zone or argument could not be used.
    #[error("{0}")]
    Invalid(String),
    /// The requested time has passed.
    #[error("that time is in the past")]
    InThePast,
    /// The person has as many active jobs as `max_jobs_per_person`.
    #[error("too many active jobs: at most {0} per person")]
    TooMany(usize),
    /// The ACL does not allow it.
    #[error("not allowed: {0}")]
    Forbidden(String),
    /// No job with that id belongs to the caller.
    #[error("no such job")]
    NotFound,
    /// The job store failed.
    #[error("storage failed: {0}")]
    Storage(String),
}

impl From<DomainError> for ScheduleError {
    fn from(error: DomainError) -> Self {
        Self::Storage(error.message().to_owned())
    }
}

impl From<ScheduleError> for DomainError {
    fn from(error: ScheduleError) -> Self {
        let kind = match &error {
            ScheduleError::Disabled | ScheduleError::Storage(_) => ErrorKind::Unavailable,
            ScheduleError::Invalid(_) | ScheduleError::InThePast | ScheduleError::TooMany(_) => {
                ErrorKind::Invalid
            }
            ScheduleError::Forbidden(_) => ErrorKind::Forbidden,
            ScheduleError::NotFound => ErrorKind::NotFound,
        };
        DomainError::new(kind, error.to_string())
    }
}
