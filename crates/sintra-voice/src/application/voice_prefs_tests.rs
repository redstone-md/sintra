use super::{SpeechDefaults, VoicePreferences};
use crate::application::test_store::Store;
use crate::domain::report::VoiceReport;
use crate::domain::voice_choice::{VoiceChange, VoiceWish};
use sintra_shared::Locale;
use std::collections::HashMap;
use std::sync::Arc;

fn preferences(store: Arc<Store>) -> VoicePreferences {
    let defaults = SpeechDefaults {
        voices: HashMap::from([(Locale::Ru, "piper-ru-dmitri".to_string())]),
        speed: 1.0,
        // Treat every voice as installed.
        models_dir: None,
    };
    VoicePreferences::new(Some(store), defaults)
}

#[tokio::test]
async fn a_persons_choice_is_kept_across_restarts_and_beats_the_room() {
    let store = Arc::new(Store::default());
    let prefs = preferences(store.clone());
    let alex = VoicePreferences::person_key("discord", "1");
    let room = VoicePreferences::room_key("discord", "10");
    let irina = VoiceChange::Use(VoiceWish::Named("piper-ru-irina".into()));
    assert_eq!(
        prefs.change(&alex, Locale::Ru, &irina).await.unwrap(),
        VoiceReport::Voice("Irina".into())
    );
    // "Male" moves on from the configured default, Dmitri, to Denis.
    let male = VoiceChange::Use(VoiceWish::Male);
    prefs.change(&room, Locale::Ru, &male).await.unwrap();
    assert_eq!(
        prefs
            .change(&room, Locale::Ru, &VoiceChange::Faster)
            .await
            .unwrap(),
        VoiceReport::Speed(125)
    );

    let restarted = preferences(store);
    let style = restarted.style(Locale::Ru, &alex, &room).await;
    assert_eq!(style.voice.as_deref(), Some("piper-ru-irina"));
    assert_eq!(style.speed, Some(1.25));
    let guest = restarted.style(Locale::Ru, "person:discord:2", &room).await;
    assert_eq!(guest.voice.as_deref(), Some("piper-ru-denis"));

    restarted
        .change(&alex, Locale::Ru, &VoiceChange::Reset)
        .await
        .unwrap();
    let reset = restarted.style(Locale::Ru, &alex, "room:none").await;
    assert_eq!(reset.voice, None);
}
