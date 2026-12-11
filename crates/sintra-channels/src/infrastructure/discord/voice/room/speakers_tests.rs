//! A speaker's stream: barge-in, the silence tail and stream retries.

use super::{BARGE_TICKS, RETRY_AFTER, Speaker, Speakers};
use std::time::{Duration, Instant};

const TAIL: Duration = Duration::from_millis(1_200);

#[test]
fn loud_ticks_trigger_barge_in_once_and_silence_has_a_tail() {
    let now = Instant::now();
    let mut speaker = Speaker::new(1, true, TAIL, now);
    let loud = vec![8_000i16; 1920];
    let fired: Vec<bool> = (0..BARGE_TICKS + 2)
        .map(|_| speaker.hear(&loud, now).1)
        .collect();
    assert_eq!(fired.iter().filter(|f| **f).count(), 1);
    assert_eq!(
        speaker
            .quiet(now + Duration::from_millis(100))
            .unwrap()
            .len(),
        320
    );
    assert!(speaker.quiet(now + Duration::from_secs(2)).is_none());
    assert!(speaker.quiet(now + Duration::from_secs(3)).is_none());
    let mut stranger = Speaker::new(2, false, TAIL, now);
    assert!(stranger.hear(&loud, now).0.is_empty());
}

/// The tail must outlast the configured end-of-turn silence, or the
/// engine never sees the turn end and merges it with the next phrase.
#[test]
fn the_tail_outlasts_a_long_end_of_turn() {
    let end_of_turn = Duration::from_millis(2_000);
    let now = Instant::now();
    let mut speaker = Speaker::new(1, true, end_of_turn + super::TAIL_MARGIN, now);
    speaker.hear(&[0i16; 1920], now);
    assert!(
        speaker
            .quiet(now + end_of_turn + Duration::from_millis(500))
            .is_some()
    );
    assert!(speaker.quiet(now + Duration::from_secs(4)).is_none());
}

#[test]
fn a_failed_stream_goes_quiet_and_is_retried_once() {
    let now = Instant::now();
    let mut speaker = Speaker::new(1, true, TAIL, now);
    assert!(speaker.fail(now));
    assert!(!speaker.fail(now), "logged once per stream");
    assert!(speaker.hear(&[9_000i16; 1920], now).0.is_empty());
    assert!(speaker.quiet(now).is_none());
    assert!(!speaker.wants_stream(now));
    assert!(speaker.wants_stream(now + RETRY_AFTER));
    assert_eq!(speaker.restream(5), Some(1));
    assert_eq!(speaker.stream, 5);
    assert!(!speaker.wants_stream(now + RETRY_AFTER));
}

/// A final transcript can arrive after its stream was replaced or its
/// speaker left; it must stay theirs and never land on someone else.
#[test]
fn a_late_final_keeps_its_speaker() {
    let now = Instant::now();
    let mut speakers = Speakers::default();
    speakers.insert(1, Speaker::new(10, true, TAIL, now));
    speakers.insert(2, Speaker::new(20, true, TAIL, now));
    assert_eq!(speakers.restream(1, 11, now), Some(10));
    assert_eq!(speakers.owner_of(10), Some(1));
    assert_eq!(speakers.owner_of(11), Some(1));
    assert_eq!(speakers.remove(1), Some(11));
    assert_eq!(speakers.owner_of(11), Some(1));
    assert_eq!(speakers.owner_of(20), Some(2));
    assert_eq!(speakers.owner_of(30), None);
}
