//! Exchange rates without a key: the European Central Bank's reference
//! rates through Frankfurter, completed with open.er-api.com for the
//! currencies the ECB does not publish (the rouble among them). Rates are
//! cached for hours; they change once a day.

use crate::builtin::common::http::Http;
use serde::Deserialize;
use sintra_shared::DomainError;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// ECB reference rates, base EUR.
const FRANKFURTER: &str = "https://api.frankfurter.dev/v1/latest";
/// Daily market rates, base EUR.
const OPEN_ER_API: &str = "https://open.er-api.com/v6/latest/EUR";
/// How long fetched rates are used.
const FRESH: Duration = Duration::from_secs(6 * 3600);
/// How long old rates stand in when both services are down.
const STALE_LIMIT: Duration = Duration::from_secs(3 * 24 * 3600);

/// Where a rate came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    /// The ECB reference rate of the given day.
    Ecb,
    /// open.er-api.com.
    OpenErApi,
}

/// Units of each currency per euro.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Rates {
    per_euro: HashMap<String, (f64, Source)>,
    /// Day of the ECB rates, if they were fetched.
    pub ecb_date: Option<String>,
}

#[derive(Deserialize)]
struct EcbAnswer {
    date: String,
    rates: HashMap<String, f64>,
}

#[derive(Deserialize)]
struct ErAnswer {
    result: String,
    #[serde(default)]
    rates: HashMap<String, f64>,
}

impl Rates {
    /// Combines both answers; the ECB rate wins where both have one.
    pub(crate) fn merge(
        ecb: Option<(String, HashMap<String, f64>)>,
        er: HashMap<String, f64>,
    ) -> Self {
        let mut per_euro: HashMap<String, (f64, Source)> = er
            .into_iter()
            .map(|(code, rate)| (code, (rate, Source::OpenErApi)))
            .collect();
        let ecb_date = ecb.map(|(date, rates)| {
            per_euro.insert("EUR".into(), (1.0, Source::Ecb));
            for (code, rate) in rates {
                per_euro.insert(code, (rate, Source::Ecb));
            }
            date
        });
        per_euro.retain(|_, (rate, _)| rate.is_finite() && *rate > 0.0);
        Self { per_euro, ecb_date }
    }

    /// `amount` of `from` in `to`, with the sources of both rates.
    pub(crate) fn convert(&self, amount: f64, from: &str, to: &str) -> Option<(f64, [Source; 2])> {
        let (from_rate, from_source) = *self.per_euro.get(from)?;
        let (to_rate, to_source) = *self.per_euro.get(to)?;
        Some((amount / from_rate * to_rate, [from_source, to_source]))
    }

    fn is_empty(&self) -> bool {
        self.per_euro.is_empty()
    }
}

/// The cached rates.
pub(crate) struct RateCache {
    http: Http,
    cached: Mutex<Option<(Instant, Arc<Rates>)>>,
}

impl RateCache {
    /// Creates an empty cache.
    pub(crate) fn new(http: Http) -> Self {
        Self {
            http,
            cached: Mutex::new(None),
        }
    }

    /// Current rates, fetched when the cached ones are older than six hours.
    pub(crate) async fn rates(&self) -> Result<Arc<Rates>, DomainError> {
        let mut cached = self.cached.lock().await;
        if let Some((at, rates)) = cached.as_ref()
            && at.elapsed() < FRESH
        {
            return Ok(rates.clone());
        }
        let fetched = self.fetch().await;
        if !fetched.is_empty() {
            let fetched = Arc::new(fetched);
            *cached = Some((Instant::now(), fetched.clone()));
            return Ok(fetched);
        }
        match cached.as_ref() {
            Some((at, rates)) if at.elapsed() < STALE_LIMIT => Ok(rates.clone()),
            _ => Err(DomainError::unavailable(
                "the exchange rate services did not answer",
            )),
        }
    }

    async fn fetch(&self) -> Rates {
        let ecb = url::Url::parse(FRANKFURTER).expect("the Frankfurter endpoint is a valid URL");
        let er = url::Url::parse(OPEN_ER_API).expect("the open.er-api endpoint is a valid URL");
        let (ecb, er) = tokio::join!(
            self.http.get_json::<EcbAnswer>(ecb),
            self.http.get_json::<ErAnswer>(er)
        );
        let ecb = ecb.ok().map(|answer| (answer.date, answer.rates));
        let er = er
            .ok()
            .filter(|answer| answer.result == "success")
            .map(|answer| answer.rates)
            .unwrap_or_default();
        Rates::merge(ecb, er)
    }
}

#[cfg(test)]
mod tests {
    use super::{Rates, Source};
    use std::collections::HashMap;

    #[test]
    fn ecb_rates_win_and_others_fill_the_gaps() {
        let ecb = HashMap::from([("USD".to_owned(), 1.10)]);
        let er = HashMap::from([
            ("USD".to_owned(), 1.12),
            ("RUB".to_owned(), 99.0),
            ("EUR".to_owned(), 1.0),
            ("BAD".to_owned(), 0.0),
        ]);
        let rates = Rates::merge(Some(("2026-12-09".into(), ecb)), er);
        let (usd, sources) = rates.convert(110.0, "USD", "EUR").unwrap();
        assert!((usd - 100.0).abs() < 1e-9);
        assert_eq!(sources, [Source::Ecb, Source::Ecb]);
        let (rub, sources) = rates.convert(1.0, "EUR", "RUB").unwrap();
        assert!((rub - 99.0).abs() < 1e-9);
        assert_eq!(sources[1], Source::OpenErApi);
        assert!(rates.convert(1.0, "BAD", "EUR").is_none());
    }
}
