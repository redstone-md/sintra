//! `/api/v1/metrics`: load and latency series, their summary, the live feed
//! as server-sent events, and `/metrics` for Prometheus.

use crate::domain::metrics::MetricsQuery;
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::{Query, State};
use axum::http::header;
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use sintra_metrics::{Feed, LiveSnapshot, Window, prometheus};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/metrics/series?names=..&window=15m`.
pub async fn series(
    State(services): Services,
    Query(query): Query<MetricsQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let (names, window) = query.parse()?;
    Ok(Json(services.metrics.series(&names, window)?))
}

/// `GET /api/v1/metrics/summary?names=..&window=15m`.
pub async fn summary(
    State(services): Services,
    Query(query): Query<MetricsQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let (names, window) = query.parse()?;
    Ok(Json(services.metrics.summary(&names, window)?))
}

/// `GET /api/v1/metrics/live`.
pub async fn live(State(services): Services) -> Result<Json<LiveSnapshot>, ApiError> {
    Ok(Json(services.metrics.snapshot()?))
}

/// `GET /api/v1/metrics/stream?names=..&window=15m`: a `snapshot` event,
/// then `activity` events as they happen and a `tick` every second.
pub async fn stream(
    State(services): Services,
    Query(query): Query<MetricsQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let (names, window) = query.parse()?;
    let (snapshot, feed) = services.metrics.subscribe()?;
    let first = json_event("snapshot", &snapshot);
    let state = (services, feed, names, window, Some(first));
    let events = futures_util::stream::unfold(state, next_event);
    Ok(Sse::new(events).keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

type StreamState = (
    Arc<GatewayServices>,
    tokio::sync::broadcast::Receiver<Feed>,
    Vec<String>,
    Window,
    Option<Event>,
);

/// The next event of one client's stream; `None` ends it.
async fn next_event(
    (services, mut feed, names, window, first): StreamState,
) -> Option<(Result<Event, Infallible>, StreamState)> {
    if let Some(event) = first {
        return Some((Ok(event), (services, feed, names, window, None)));
    }
    loop {
        let event = match feed.recv().await {
            Ok(Feed::Activity(activity)) => json_event("activity", activity.as_ref()),
            Ok(Feed::Tick(t)) => match services.metrics.tick(t, &names, window) {
                Ok(tick) => json_event("tick", &tick),
                Err(_) => return None,
            },
            // A slow client skips what it missed; the next tick catches up.
            Err(RecvError::Lagged(_)) => continue,
            Err(RecvError::Closed) => return None,
        };
        return Some((Ok(event), (services, feed, names, window, None)));
    }
}

fn json_event<T: serde::Serialize>(name: &str, data: &T) -> Event {
    Event::default()
        .event(name)
        .json_data(data)
        .unwrap_or_else(|_| Event::default().event(name).data("null"))
}

/// `GET /metrics`, when `[metrics] prometheus = true`.
pub async fn prometheus(State(services): Services) -> Result<impl IntoResponse, ApiError> {
    let text = services.metrics.prometheus()?;
    Ok(([(header::CONTENT_TYPE, prometheus::CONTENT_TYPE)], text))
}
