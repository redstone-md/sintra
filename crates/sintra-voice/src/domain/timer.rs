//! Timer requests the timer grammar recognizes.

/// A timer phrase, answered by the scheduler without the LLM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerIntent {
    /// "поставь таймер на 5 минут", "set a timer for 10 minutes".
    Set {
        /// The countdown in seconds.
        seconds: u64,
        /// "таймер паста на 10 минут" names the timer "паста".
        name: Option<String>,
    },
    /// "сколько осталось на таймере", "how much time is left on the timer".
    Remaining,
    /// "отмени таймер", "cancel the pasta timer".
    Cancel {
        /// The timer's name, if said.
        name: Option<String>,
    },
}
