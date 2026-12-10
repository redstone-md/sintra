//! Place names to coordinates and time zones through the Open-Meteo
//! geocoding API (no key). Shared by the weather and world clock tools.

use super::http::Http;
use serde::Deserialize;
use sintra_shared::{DomainError, Locale};
use std::collections::HashMap;
use std::sync::Mutex;
use url::Url;

/// The geocoding endpoint.
const ENDPOINT: &str = "https://geocoding-api.open-meteo.com/v1/search";
/// Candidates fetched, so a "city, country" hint can choose among them.
const CANDIDATES: usize = 10;
/// Places remembered; the cache is cleared when it fills up.
const CACHE_SIZE: usize = 64;

/// A geocoded place.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Place {
    /// Its name in the asked language.
    pub name: String,
    /// Region, state or province.
    #[serde(default)]
    pub admin1: Option<String>,
    /// Country name.
    #[serde(default)]
    pub country: Option<String>,
    /// ISO country code.
    #[serde(default)]
    pub country_code: Option<String>,
    /// Latitude in degrees.
    pub latitude: f64,
    /// Longitude in degrees.
    pub longitude: f64,
    /// IANA time zone.
    #[serde(default)]
    pub timezone: Option<String>,
}

impl Place {
    /// "Name, Country", for speaking.
    pub(crate) fn label(&self) -> String {
        match &self.country {
            Some(country) if *country != self.name => format!("{}, {country}", self.name),
            _ => self.name.clone(),
        }
    }

    fn matches(&self, hint: &str) -> bool {
        [&self.country, &self.admin1, &self.country_code]
            .into_iter()
            .flatten()
            .any(|field| field.to_lowercase().contains(hint))
    }
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    results: Vec<Place>,
}

/// Finds places by name, with a small cache.
pub(crate) struct Geocoder {
    http: Http,
    cache: Mutex<HashMap<(String, Locale), Place>>,
}

impl Geocoder {
    /// Creates the geocoder.
    pub(crate) fn new(http: Http) -> Self {
        Self {
            http,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// The best match for `query`, such as "Tokyo" or "Paris, Texas". Names
    /// come back in `locale`.
    pub(crate) async fn find(&self, query: &str, locale: Locale) -> Result<Place, DomainError> {
        let key = (query.trim().to_lowercase(), locale);
        if let Some(place) = self.cached(&key) {
            return Ok(place);
        }
        let (name, hint) = split(&key.0);
        let answer: Answer = self
            .http
            .get_json(url(name, locale))
            .await
            .map_err(|failure| failure.into_error("the geocoding service"))?;
        let place = choose(answer.results, hint)
            .ok_or_else(|| DomainError::invalid(format!("no place called {query} was found")))?;
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= CACHE_SIZE {
            cache.clear();
        }
        cache.insert(key, place.clone());
        Ok(place)
    }

    fn cached(&self, key: &(String, Locale)) -> Option<Place> {
        let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        cache.get(key).cloned()
    }
}

/// "paris, texas" → ("paris", Some("texas")).
fn split(query: &str) -> (&str, Option<&str>) {
    match query.split_once(',') {
        Some((name, hint)) if !hint.trim().is_empty() => (name.trim(), Some(hint.trim())),
        _ => (query.trim_end_matches(',').trim(), None),
    }
}

fn url(name: &str, locale: Locale) -> Url {
    let mut url = Url::parse(ENDPOINT).expect("the geocoding endpoint is a valid URL");
    url.query_pairs_mut()
        .append_pair("name", name)
        .append_pair("count", &CANDIDATES.to_string())
        .append_pair(
            "language",
            match locale {
                Locale::En => "en",
                Locale::Ru => "ru",
            },
        )
        .append_pair("format", "json");
    url
}

/// The first candidate matching the hint, else the first one (the API
/// ranks by population).
fn choose(places: Vec<Place>, hint: Option<&str>) -> Option<Place> {
    if let Some(hint) = hint
        && let Some(place) = places.iter().find(|place| place.matches(hint))
    {
        return Some(place.clone());
    }
    places.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::{Answer, choose, split};

    #[test]
    fn a_country_hint_picks_among_candidates() {
        let answer: Answer = serde_json::from_str(include_str!("fixtures/geocoding.json")).unwrap();
        let (name, hint) = split("paris, texas");
        assert_eq!(name, "paris");
        let texas = choose(answer.results.clone(), hint).unwrap();
        assert_eq!(texas.timezone.as_deref(), Some("America/Chicago"));
        let france = choose(answer.results, None).unwrap();
        assert_eq!(france.label(), "Paris, France");
    }
}
