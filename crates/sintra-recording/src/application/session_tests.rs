//! A conversation fed by hand: two people with gaps and a lost packet,
//! Sintra's speech cut off by an interruption, then the files decoded.

use super::session::{Session, SessionStart};
use super::test_support::{decode, level, stereo_ticks, tone};
use crate::domain::layer::{LayerKey, Participant};
use crate::domain::manifest::{MarkerKind, RecordingStatus, RoomInfo, StopReason};
use crate::domain::pcm::{mono_from_stereo_i16, samples};

pub(super) fn start() -> SessionStart {
    SessionStart {
        id: uuid::Uuid::now_v7().to_string(),
        room: RoomInfo {
            guild: "1".into(),
            channel: "2".into(),
            name: "General".into(),
        },
        started_by: Some("Alex".into()),
        started_at: jiff::Timestamp::now(),
    }
}

/// Speech from `user` heard from `from_ms` on in 20 ms ticks, skipping
/// the ticks in `lost`, with encoding kept 1.5 s behind as the recorder does.
fn speak(session: &mut Session, user: u64, from_ms: u64, mono: &[f32], lost: &[usize]) {
    for (i, tick) in stereo_ticks(mono).iter().enumerate() {
        if lost.contains(&i) {
            continue;
        }
        let at = samples(from_ms + 20 * i as u64);
        let pcm = mono_from_stereo_i16(tick);
        session.push(LayerKey::Speaker(user), at, pcm).unwrap();
        session.advance(at.saturating_sub(samples(1_500))).unwrap();
    }
}

#[test]
fn layers_line_up_with_the_mix_and_the_manifest_tells_who_spoke() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::create(dir.path(), start()).unwrap();
    session.describe(Participant {
        user: 1,
        name: "Alex".into(),
        person: Some("alex".into()),
    });
    speak(&mut session, 1, 500, &tone(440.0, 0.3, 1_000), &[25]);
    speak(&mut session, 2, 2_000, &tone(330.0, 0.3, 600), &[]);
    // Sintra's reply starts at 3 s; Sam talks over it at 3.5 s and the
    // reply is cut at 3.6 s, as barge-in stops it.
    let reply = tone(220.0, 0.3, 1_000);
    session
        .push(LayerKey::Sintra, samples(3_000), reply)
        .unwrap();
    speak(&mut session, 2, 3_500, &tone(330.0, 0.3, 300), &[]);
    session.cut(LayerKey::Sintra, samples(3_600));
    speak(&mut session, 1, 4_000, &tone(440.0, 0.3, 500), &[]);
    let manifest = session
        .finish(samples(5_000), StopReason::Requested, 0)
        .unwrap();

    assert_eq!(manifest.status, RecordingStatus::Complete);
    assert_eq!(manifest.duration_ms, 5_000);
    let ids: Vec<&str> = manifest.layers.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["speaker-1", "speaker-2", "sintra"]);
    assert_eq!(manifest.layers[0].label, "Alex");
    assert_eq!(manifest.layers[0].person.as_deref(), Some("alex"));
    assert_eq!(
        manifest.layers[1].label, "2",
        "undescribed speakers keep their id"
    );
    let marks: Vec<(u64, MarkerKind, &str)> = manifest
        .markers
        .iter()
        .map(|m| (m.at_ms, m.kind, m.layer.as_str()))
        .collect();
    assert_eq!(
        marks,
        [
            (500, MarkerKind::Turn, "speaker-1"),
            (2_000, MarkerKind::Turn, "speaker-2"),
            (3_000, MarkerKind::Turn, "sintra"),
            (3_500, MarkerKind::Interruption, "speaker-2"),
            (4_000, MarkerKind::Turn, "speaker-1"),
        ]
    );

    let path = |file: &str| dir.path().join(&manifest.id).join(file);
    let alex = decode(&path(&manifest.layers[0].audio.file));
    let sam = decode(&path(&manifest.layers[1].audio.file));
    let sintra = decode(&path(&manifest.layers[2].audio.file));
    let mix = decode(&path(&manifest.mix.file));
    for layer in [&alex, &sam, &sintra] {
        assert_eq!(layer.len(), mix.len(), "every file spans the same timeline");
    }
    let (on, off) = (0.1, 0.01);
    // The lost packet at 1.0 s is bridged, not turned into a shift.
    assert!(level(&alex, 550, 1_450) > on && level(&alex, 1_550, 3_950) < off);
    assert!(level(&alex, 4_050, 4_450) > on);
    assert!(level(&sam, 2_050, 2_550) > on && level(&sam, 2_650, 3_450) < off);
    assert!(level(&sintra, 3_050, 3_550) > on, "the reply until the cut");
    assert!(level(&sintra, 3_650, 4_000) < off, "nothing after the cut");
    assert!(level(&sintra, 0, 2_950) < off);
    for (from, to) in [(550, 1_450), (2_050, 2_550), (3_050, 3_450), (4_050, 4_450)] {
        assert!(level(&mix, from, to) > on, "the mix has {from}..{to}");
    }
    assert!(level(&mix, 1_550, 1_950) < off);
    let peaks = std::fs::read(path(&manifest.mix.peaks)).unwrap();
    assert_eq!(peaks.len(), 50, "one peak per 100 ms");
    assert!(peaks[7] > 50 && peaks[17] < 5);
}
