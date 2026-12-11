//! Where the wait before the first reply audio went: each moment is given
//! to the stage that started last among those running then, so the LLM
//! stops counting once synthesis of its first clause began.

use crate::application::tracer::stage_name;
use crate::domain::trace::{Span, Stage};
use std::collections::BTreeMap;

/// Milliseconds per stage from the origin to `until`; time no stage
/// covers counts as `other`.
pub fn critical_path(spans: &[Span], until: u64) -> Vec<(&'static str, u64)> {
    let timed: Vec<&Span> = spans
        .iter()
        .filter(|s| !matches!(s.stage, Stage::Playback | Stage::Turn))
        .collect();
    let mut edges: Vec<u64> = vec![0, until];
    for span in &timed {
        edges.push(span.start_ms.min(until));
        edges.push((span.start_ms + span.ms).min(until));
    }
    edges.sort_unstable();
    edges.dedup();
    let mut totals: BTreeMap<&'static str, u64> = BTreeMap::new();
    for pair in edges.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let owner = timed
            .iter()
            .filter(|s| s.start_ms <= from && s.start_ms + s.ms >= to)
            .max_by_key(|s| s.start_ms)
            .map_or("other", |s| stage_name(s.stage));
        *totals.entry(owner).or_default() += to - from;
    }
    totals.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::critical_path;
    use crate::domain::trace::{Span, Stage};

    fn span(stage: Stage, start_ms: u64, ms: u64) -> Span {
        Span {
            stage,
            label: None,
            start_ms,
            ms,
            mark_ms: None,
        }
    }

    #[test]
    fn overlapping_stages_split_the_wait_before_the_first_audio() {
        let spans = [
            span(Stage::Endpoint, 0, 600),
            span(Stage::Stt, 600, 150),
            span(Stage::Llm, 800, 2_000),
            span(Stage::Synthesis, 1_300, 400),
            span(Stage::Playback, 1_700, 3_000),
        ];
        let path = critical_path(&spans, 1_700);
        assert_eq!(
            path,
            vec![
                ("endpoint", 600),
                ("llm", 500),
                ("other", 50),
                ("stt", 150),
                ("synthesis", 400)
            ]
        );
    }
}
