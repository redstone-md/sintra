//! The recorder thread's limits, retention and closing a recording a
//! crash left open.

use super::library::{LibrarySettings, RecordingLibrary};
use super::recorder::RecorderEvents;
use super::session::Session;
use super::session_tests::start;
use super::test_support::tone;
use crate::domain::layer::LayerKey;
use crate::domain::limits::RecordingLimits;
use crate::domain::manifest::{Manifest, RecordingStatus, RoomInfo, StopReason};
use crate::domain::pcm::samples;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Ended(Mutex<mpsc::Sender<(StopReason, Option<Manifest>)>>);

impl RecorderEvents for Ended {
    fn ended(&self, _id: &str, reason: StopReason, manifest: Option<Manifest>) {
        let _ = self.0.lock().unwrap().send((reason, manifest));
    }
}

fn library(dir: &std::path::Path, limits: RecordingLimits) -> RecordingLibrary {
    RecordingLibrary::new(LibrarySettings {
        dir: dir.to_path_buf(),
        limits,
    })
}

fn room() -> RoomInfo {
    start().room
}

#[test]
fn a_recording_stops_itself_at_max_minutes() {
    let dir = tempfile::tempdir().unwrap();
    let limits = RecordingLimits {
        max_duration: Duration::from_millis(600),
        ..RecordingLimits::default()
    };
    let library = library(dir.path(), limits);
    let (tx, rx) = mpsc::channel();
    let recorder = library
        .start(room(), None, Arc::new(Ended(Mutex::new(tx))))
        .unwrap();
    recorder.clip(LayerKey::Sintra, Instant::now(), tone(220.0, 0.3, 300));
    let (reason, manifest) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(reason, StopReason::TimeLimit);
    let manifest = manifest.unwrap();
    assert_eq!(manifest.status, RecordingStatus::Complete);
    assert!(
        (600..=800).contains(&manifest.duration_ms),
        "{}",
        manifest.duration_ms
    );
    assert_eq!(manifest.layers.len(), 1);
    assert!(!recorder.running() && !library.is_active(recorder.id()));
}

#[tokio::test]
async fn retention_keeps_running_recordings_and_drops_old_ones() {
    let dir = tempfile::tempdir().unwrap();
    let limits = RecordingLimits {
        keep_for: Some(Duration::ZERO),
        ..RecordingLimits::default()
    };
    let library = library(dir.path(), limits);
    let events = Arc::new(Ended(Mutex::new(mpsc::channel().0)));
    let first = library.start(room(), None, events.clone()).unwrap();
    first.stop(StopReason::Requested).await.unwrap();
    let running = library.start(room(), None, events).unwrap();
    assert_eq!(library.list().len(), 1, "starting pruned the expired one");
    assert_eq!(library.list()[0].id, running.id());
    assert!(library.delete(running.id()).is_err(), "a running one stays");
    let manifest = running.stop(StopReason::Requested).await.unwrap();
    assert_eq!(manifest.stop_reason, Some(StopReason::Requested));
    assert_eq!(library.prune(), 1);
}

#[test]
fn a_crash_leaves_a_recording_that_closes_at_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::create(dir.path(), start()).unwrap();
    let id = session.id().to_owned();
    session
        .push(LayerKey::Sintra, 0, tone(220.0, 0.3, 1_000))
        .unwrap();
    session.advance(samples(1_500)).unwrap();
    session.snapshot(0).unwrap();
    // A layer the saved manifest does not know yet.
    session
        .push(
            LayerKey::Speaker(7),
            samples(1_500),
            tone(440.0, 0.3, 2_000),
        )
        .unwrap();
    session.advance(samples(3_300)).unwrap();
    // No finish and no destructors, as when the process is killed.
    std::mem::forget(session);

    let library = library(dir.path(), RecordingLimits::default());
    assert_eq!(library.get(&id).unwrap().status, RecordingStatus::Recording);
    assert_eq!(library.recover(), 1);
    let manifest = library.get(&id).unwrap();
    assert_eq!(manifest.status, RecordingStatus::Interrupted);
    assert_eq!(manifest.stop_reason, Some(StopReason::Crashed));
    // Pages close every second: the last torn second is lost at most.
    assert!(
        (2_000..=3_300).contains(&manifest.duration_ms),
        "{}",
        manifest.duration_ms
    );
    let ids: Vec<&str> = manifest.layers.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["sintra", "speaker-7"]);
    assert!(manifest.layers.iter().all(|l| l.audio.bytes > 0));
    assert!(library.audio(&id, "speaker-7").unwrap().exists());
    assert!(library.audio(&id, "../x").is_err() && library.get("../x").is_err());
    assert_eq!(library.recover(), 0);
}

#[tokio::test]
async fn a_full_folder_makes_room_then_stops_the_running_recording() {
    let dir = tempfile::tempdir().unwrap();
    let events = Arc::new(Ended(Mutex::new(mpsc::channel().0)));
    let roomy = library(dir.path(), RecordingLimits::default());
    let old = roomy.start(room(), None, events.clone()).unwrap();
    let old = old.stop(StopReason::Requested).await.unwrap();
    let limits = RecordingLimits {
        max_total_bytes: 1,
        ..RecordingLimits::default()
    };
    let full = library(dir.path(), limits);
    let running = full.start(room(), None, events).unwrap();
    assert!(full.get(&old.id).is_err(), "the finished one made room");
    assert!(
        full.over_size(running.id()),
        "alone over the limit, it must stop"
    );
    running.stop(StopReason::SizeLimit).await.unwrap();
}
