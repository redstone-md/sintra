//! Key rotation for the search APIs: each search starts at the next key, so
//! the free quotas of several keys are spent evenly, and a key that is
//! refused or rate-limited hands over to the following one.

use std::sync::atomic::{AtomicUsize, Ordering};

/// The rotation cursor of one provider.
#[derive(Debug, Default)]
pub(crate) struct KeyRing {
    next: AtomicUsize,
}

impl KeyRing {
    /// The values of the keys that are set, in this search's order. `lookup`
    /// reads a key by name; names without a value are skipped.
    pub(crate) fn turn(
        &self,
        names: &[String],
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Vec<String> {
        let values: Vec<String> = names.iter().filter_map(|name| lookup(name)).collect();
        if values.is_empty() {
            return values;
        }
        let start = self.next.fetch_add(1, Ordering::Relaxed) % values.len();
        values[start..]
            .iter()
            .chain(&values[..start])
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::KeyRing;

    #[test]
    fn searches_start_at_the_next_set_key() {
        let ring = KeyRing::default();
        let names = ["BRAVE_API_KEY", "BRAVE_API_KEY_2", "BRAVE_API_KEY_3"].map(String::from);
        let lookup = |name: &str| (name != "BRAVE_API_KEY_2").then(|| format!("v-{name}"));
        assert_eq!(
            ring.turn(&names, lookup),
            ["v-BRAVE_API_KEY", "v-BRAVE_API_KEY_3"]
        );
        assert_eq!(
            ring.turn(&names, lookup),
            ["v-BRAVE_API_KEY_3", "v-BRAVE_API_KEY"]
        );
        assert!(ring.turn(&names, |_| None).is_empty());
    }
}
