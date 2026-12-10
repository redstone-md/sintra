//! Which fact a forget request names.

use crate::domain::fact::FactId;

/// A way to point at a stored fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    /// The storage id, as the dashboard knows it.
    Id(FactId),
    /// The position in the person's list, from 1, as `/memory` shows it.
    Number(usize),
    /// The key, such as `birthday`; a profile key clears that field.
    Key(String),
    /// Words of the fact; must match exactly one.
    Query(String),
}
