//! The Open-Meteo forecast API (no key), in metric units.

use crate::builtin::common::geo::Place;
use crate::builtin::common::http::Http;
use serde::Deserialize;
use sintra_shared::DomainError;
use url::Url;

/// The forecast endpoint.
const ENDPOINT: &str = "https://api.open-meteo.com/v1/forecast";

/// Conditions now.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Current {
    /// Air temperature at 2 m, °C.
    pub temperature_2m: f64,
    /// Felt temperature, °C.
    pub apparent_temperature: f64,
    /// Relative humidity, %.
    pub relative_humidity_2m: f64,
    /// WMO weather code.
    pub weather_code: u8,
    /// Wind speed at 10 m, m/s.
    pub wind_speed_10m: f64,
}

/// Daily values, one entry per day starting today.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Daily {
    /// Dates as `YYYY-MM-DD` in the place's zone.
    pub time: Vec<String>,
    /// WMO weather codes.
    pub weather_code: Vec<Option<u8>>,
    /// Highest temperature, °C.
    pub temperature_2m_max: Vec<Option<f64>>,
    /// Lowest temperature, °C.
    pub temperature_2m_min: Vec<Option<f64>>,
    /// Chance of precipitation, %.
    pub precipitation_probability_max: Vec<Option<f64>>,
    /// Strongest wind, m/s.
    pub wind_speed_10m_max: Vec<Option<f64>>,
}

/// A forecast answer.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Forecast {
    /// Conditions now.
    pub current: Current,
    /// The coming days.
    pub daily: Daily,
}

/// Reads the forecast for `place` covering `days` days.
pub(crate) async fn fetch(http: &Http, place: &Place, days: u8) -> Result<Forecast, DomainError> {
    http.get_json(url(place, days))
        .await
        .map_err(|failure| failure.into_error("the weather service"))
}

fn url(place: &Place, days: u8) -> Url {
    let mut url = Url::parse(ENDPOINT).expect("the forecast endpoint is a valid URL");
    url.query_pairs_mut()
        .append_pair("latitude", &format!("{:.4}", place.latitude))
        .append_pair("longitude", &format!("{:.4}", place.longitude))
        .append_pair(
            "current",
            "temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m",
        )
        .append_pair(
            "daily",
            "weather_code,temperature_2m_max,temperature_2m_min,\
             precipitation_probability_max,wind_speed_10m_max",
        )
        .append_pair("wind_speed_unit", "ms")
        .append_pair("timezone", "auto")
        .append_pair("forecast_days", &days.to_string());
    url
}
