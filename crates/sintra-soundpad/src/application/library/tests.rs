use crate::application::test_support::pad;
use crate::domain::audio::CEILING;
use crate::domain::entry::NewSound;
use std::time::Duration;

fn named(name: &str, aliases: &[&str]) -> NewSound {
    NewSound {
        name: name.into(),
        aliases: aliases.iter().map(|a| a.to_string()).collect(),
        ..NewSound::default()
    }
}

/// A sound added once is found by its Russian alias after a restart,
/// plays loudness-matched and cut to the cap; a web page saved as a sound
/// is refused and leaves no file behind.
#[tokio::test]
async fn added_sounds_persist_play_capped_and_junk_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let added = pad(dir.path())
        .add(&[0; 30], "mp3", named("ba dum tss", &["бадум-тсс"]))
        .await
        .unwrap();
    assert_eq!(added.id, "ba-dum-tss");
    assert!(added.trimmed);
    let reopened = pad(dir.path());
    let (entry, pcm) = reopened.play("Бадум тсс").await.unwrap();
    assert_eq!(entry.file, "ba-dum-tss.mp3");
    assert_eq!(pcm.duration(), Duration::from_secs(10));
    assert!(pcm.peak() <= CEILING + 1e-4);
    let junk = reopened.add(b"<html>", "mp3", named("page", &[])).await;
    assert!(junk.is_err());
    assert!(!dir.path().join("page.mp3").exists());
}

/// Files dropped into the directory by hand become sounds named after
/// the file; deleting a sound deletes its file.
#[tokio::test]
async fn hand_placed_files_are_listed_and_deleted_with_their_sound() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("sad_trombone.ogg"), [0; 2]).unwrap();
    std::fs::write(dir.path().join("notes.txt"), b"x").unwrap();
    let pad = pad(dir.path());
    let names = pad.names();
    assert_eq!(names, ["sad trombone"]);
    let id = pad.resolve("sad trombone").unwrap().id;
    pad.remove(&id).unwrap();
    assert!(!dir.path().join("sad_trombone.ogg").exists());
    assert!(pad.list().is_empty());
}

/// An index that no longer parses is kept beside the new one rather than
/// overwritten, so hand-written aliases survive.
#[test]
fn an_unreadable_index_is_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("soundpad.toml"), "[[sound]\nname = 1").unwrap();
    let _pad = pad(dir.path());
    let kept = std::fs::read_to_string(dir.path().join("soundpad.toml.broken")).unwrap();
    assert!(kept.contains("name = 1"));
}
