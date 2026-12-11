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
    // The example's `auto` would make the defaults depend on the test host.
    let fixture =
        Fixture::with_config(&super::EXAMPLE.replace("profile = \"auto\"", "profile = \"pi4\""));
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

#[tokio::test]
async fn cloud_finals_are_opt_in_and_keep_the_endpoint_out_of_reach() {
    let fixture = Fixture::new();
    let (status, view) = fixture
        .call(Method::GET, "/api/v1/speech/recognition", None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(view["final_recognizer"], "local");
    assert_eq!(view["key_name"], "NVIDIA_API_KEY");

    let on = json!({ "final_recognizer": "nvidia", "language": "multi", "timeout_ms": 4000 });
    let (status, saved) = fixture
        .call(Method::PUT, "/api/v1/speech/recognition", Some(on))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved["final_recognizer"], "nvidia");
    let file = std::fs::read_to_string(fixture.dir.path().join("sintra.toml")).unwrap();
    assert!(file.contains("final_recognizer = \"nvidia\"") && file.contains("timeout_ms = 4000"));

    let redirect = json!({
        "final_recognizer": "nvidia", "language": "ru", "timeout_ms": 2500,
        "endpoint": "https://elsewhere.example"
    });
    let (status, _) = fixture
        .call(Method::PUT, "/api/v1/speech/recognition", Some(redirect))
        .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "the key's destination is file-only"
    );
}
