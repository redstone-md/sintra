//! `/speech/voices`: the catalog and the default voice per language.

use super::Fixture;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

fn voice<'a>(list: &'a Value, name: &str) -> &'a Value {
    list["voices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == name)
        .unwrap()
}

#[tokio::test]
async fn defaults_are_listed_saved_and_checked_against_the_language() {
    let fixture = Fixture::new();
    let (status, list) = fixture
        .call(Method::GET, "/api/v1/speech/voices", None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(voice(&list, "piper-ru-dmitri")["default"], true);
    assert_eq!(voice(&list, "piper-ru-irina")["gender"], "female");
    assert_eq!(voice(&list, "piper-ru-irina")["download"]["state"], "idle");

    let settings = json!({ "defaults": { "ru": "piper-ru-irina" }, "rate": 120 });
    let (status, saved) = fixture
        .call(
            Method::PUT,
            "/api/v1/speech/voices/settings",
            Some(settings),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(voice(&saved, "piper-ru-irina")["default"], true);
    assert_eq!(saved["rate"], 120);
    let file = std::fs::read_to_string(fixture.dir.path().join("sintra.toml")).unwrap();
    assert!(file.contains("piper-ru-irina") && file.contains("tts_rate = 120"));

    let english_irina = json!({ "defaults": { "en": "piper-ru-irina" }, "rate": 100 });
    let (status, _) = fixture
        .call(
            Method::PUT,
            "/api/v1/speech/voices/settings",
            Some(english_irina),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/speech/voices/nobody/download", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
