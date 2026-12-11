//! `/metrics`: the series endpoint's shape and the Prometheus text.

use super::{Fixture, TOKEN};
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use sintra_metrics::SeriesKey;
use tower::ServiceExt;

/// A recorded latency reads back as 15-minute percentile buckets, filtered
/// by family, and a bad window is refused.
#[tokio::test]
async fn series_come_back_as_buckets_of_the_window() {
    let fixture = Fixture::new();
    let key = SeriesKey::new("llm.first_token_ms").with("provider", "nim");
    for ms in [400.0, 500.0, 600.0] {
        fixture.metrics.observe(&key, ms);
    }
    fixture.metrics.add(&SeriesKey::new("tool.errors"), 1.0);
    let uri = "/api/v1/metrics/series?names=llm.&window=15m";
    let (status, body) = fixture.call(Method::GET, uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["window"], "15m");
    let series = body["series"].as_array().unwrap();
    assert_eq!(series.len(), 1, "only the llm family");
    assert_eq!(series[0]["name"], "llm.first_token_ms");
    assert_eq!(series[0]["labels"]["provider"], "nim");
    assert_eq!(series[0]["kind"], "histogram");
    assert_eq!(series[0]["step"], 10);
    let points = series[0]["points"].as_array().unwrap();
    assert_eq!(points.len(), 90);
    let last = points.iter().rev().find(|p| p["n"] != 0).unwrap();
    assert_eq!(last["n"], 3);
    assert!(last["p50"].as_f64().unwrap() >= 480.0);

    let (status, _) = fixture
        .call(Method::GET, "/api/v1/metrics/series?window=7d", None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

/// `/metrics` needs the token and speaks the Prometheus text format.
#[tokio::test]
async fn prometheus_text_is_behind_the_token() {
    let fixture = Fixture::new();
    fixture.metrics.add(&SeriesKey::new("llm.requests"), 2.0);
    let get = |token: Option<&str>| {
        let mut request = Request::builder().method(Method::GET).uri("/metrics");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        request.body(Body::empty()).unwrap()
    };
    let refused = fixture.router().oneshot(get(None)).await.unwrap();
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    let response = fixture.router().oneshot(get(Some(TOKEN))).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let text = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(text.to_vec()).unwrap();
    assert!(
        text.contains("# TYPE sintra_llm_requests_total counter"),
        "{text}"
    );
    assert!(text.contains("sintra_llm_requests_total 2"), "{text}");
}
