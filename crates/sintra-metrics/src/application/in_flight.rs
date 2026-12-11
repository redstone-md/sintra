//! A gauge raised while something runs and lowered when it ends, however
//! it ends: returned, failed or dropped by a cancelled task.

/// Holds one unit of the gauge `name` until dropped.
pub struct InFlight(&'static str);

impl InFlight {
    /// Raises `name` by one.
    pub fn enter(name: &'static str) -> Self {
        metrics::gauge!(name).increment(1.0);
        Self(name)
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        metrics::gauge!(self.0).decrement(1.0);
    }
}
