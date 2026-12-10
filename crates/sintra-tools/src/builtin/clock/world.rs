//! `time.world`: the local time in a city or country, found by name.

use crate::builtin::common::args;
use crate::builtin::common::geo::Geocoder;
use crate::builtin::common::spoken::{date, number};
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};
use std::cmp::Ordering;
use std::sync::Arc;

/// The `time.world` tool.
pub(crate) struct WorldClock {
    geocoder: Arc<Geocoder>,
}

impl WorldClock {
    /// Creates the tool over the shared geocoder.
    pub(crate) fn new(geocoder: Arc<Geocoder>) -> Self {
        Self { geocoder }
    }

    /// The place's label and zone: an IANA name is taken as it is, anything
    /// else is geocoded.
    async fn zone(&self, place: &str, locale: Locale) -> Result<(String, TimeZone), DomainError> {
        if place.contains('/')
            && let Ok(zone) = TimeZone::get(place)
        {
            return Ok((place.to_owned(), zone));
        }
        let found = self.geocoder.find(place, locale).await?;
        let name = found
            .timezone
            .as_deref()
            .ok_or_else(|| DomainError::unavailable("the place has no known time zone"))?;
        let zone = TimeZone::get(name)
            .map_err(|_| DomainError::unavailable(format!("unknown time zone {name}")))?;
        Ok((found.label(), zone))
    }
}

#[async_trait]
impl Tool for WorldClock {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "time.world".into(),
            description: "Current local time in a city or country by name (\"Tokyo\", \
                          \"Нью-Йорк\") and how far ahead or behind of here it is. Use it for \
                          \"what time is it in ...\"; time.now covers the local time."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "place": {
                        "type": "string",
                        "description": "City, country or IANA zone, in any language"
                    }
                },
                "required": ["place"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "time.world"
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let locale = ctx.principal.locale;
        let (label, zone) = self.zone(args::text(&args, "place")?, locale).await?;
        let now = Timestamp::now();
        Ok(ToolOutput {
            content: describe(
                &label,
                &now.to_zoned_datetime(zone),
                &now.to_zoned_datetime(TimeZone::system()),
                locale,
            ),
            tainted: false,
        })
    }
}

/// "Tokyo, Japan: 23:05, Thursday, 10 December (Asia/Tokyo, UTC+09:00);
/// 6 hours ahead of here."
fn describe(label: &str, there: &ZonedDateTime, here: &ZonedDateTime, locale: Locale) -> String {
    let zone = there.time_zone().iana_name().unwrap_or("UTC");
    let offset = there.offset();
    let hours = f64::from(offset.seconds() - here.offset().seconds()) / 3600.0;
    let gap = number(hours.abs(), 2, locale);
    let relation = match (locale, hours.partial_cmp(&0.0)) {
        (Locale::En, Some(Ordering::Greater)) => format!("{gap} h ahead of here"),
        (Locale::En, Some(Ordering::Less)) => format!("{gap} h behind here"),
        (Locale::En, _) => "same time as here".to_owned(),
        (Locale::Ru, Some(Ordering::Greater)) => format!("на {gap} ч впереди"),
        (Locale::Ru, Some(Ordering::Less)) => format!("на {gap} ч позади"),
        (Locale::Ru, _) => "как здесь".to_owned(),
    };
    format!(
        "{label}: {}, {} ({zone}, UTC{offset}); {relation}.",
        there.strftime("%H:%M"),
        date(there.date(), locale),
    )
}

#[cfg(test)]
mod tests {
    use super::describe;
    use jiff::Timestamp;
    use jiff::tz::TimeZone;
    use sintra_shared::Locale;

    #[test]
    fn the_time_and_the_gap_are_spoken() {
        let at: Timestamp = "2026-12-10T14:05:00Z".parse().unwrap();
        let tokyo = at.to_zoned_datetime(TimeZone::get("Asia/Tokyo").unwrap());
        let moscow = at.to_zoned_datetime(TimeZone::get("Europe/Moscow").unwrap());
        assert_eq!(
            describe("Токио, Япония", &tokyo, &moscow, Locale::Ru),
            "Токио, Япония: 23:05, четверг, 10 декабря (Asia/Tokyo, UTC+09); на 6 ч впереди."
        );
        let delhi = at.to_zoned_datetime(TimeZone::get("Asia/Kolkata").unwrap());
        assert!(describe("Delhi", &delhi, &tokyo, Locale::En).ends_with("3.5 h behind here."));
    }
}
