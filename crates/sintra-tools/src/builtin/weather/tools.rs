//! `weather.now` and `weather.forecast`.

use super::forecast::fetch;
use super::summary;
use crate::builtin::common::args;
use crate::builtin::common::geo::{Geocoder, Place};
use crate::builtin::common::http::Http;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_config::ConfigStore;
use sintra_llm::ToolSpec;
use sintra_memory::MemoryService;
use sintra_shared::DomainError;
use std::sync::Arc;

/// Days Open-Meteo forecasts ahead.
const MAX_DAYS: i64 = 16;

/// Which of the two tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WeatherKind {
    /// `weather.now`.
    Now,
    /// `weather.forecast`.
    Forecast,
}

/// One weather tool; both share the geocoder.
pub(crate) struct WeatherTool {
    kind: WeatherKind,
    http: Http,
    geocoder: Arc<Geocoder>,
    config: Arc<ConfigStore>,
    memory: Option<Arc<MemoryService>>,
}

impl WeatherTool {
    /// Creates the tool.
    pub(crate) fn new(
        kind: WeatherKind,
        http: Http,
        geocoder: Arc<Geocoder>,
        config: Arc<ConfigStore>,
        memory: Option<Arc<MemoryService>>,
    ) -> Self {
        Self {
            kind,
            http,
            geocoder,
            config,
            memory,
        }
    }

    async fn place(&self, ctx: &ToolContext, args: &Value) -> Result<Place, DomainError> {
        let query = self.location(ctx, args).await.ok_or_else(|| {
            DomainError::invalid(
                "no location given and no default location is set: ask the user for a city",
            )
        })?;
        self.geocoder.find(&query, ctx.principal.locale).await
    }

    /// The place asked about, else the caller's home city from their
    /// profile, else `[tools.weather] default_location`.
    pub(crate) async fn location(&self, ctx: &ToolContext, args: &Value) -> Option<String> {
        if let Some(asked) = args::optional_text(args, "location") {
            return Some(asked.to_owned());
        }
        if let Some(memory) = &self.memory
            && let Some(city) = memory.effective_profile(&ctx.principal.id).await.home_city
        {
            return Some(city);
        }
        self.config.get().tools.weather.default_location.clone()
    }
}

#[async_trait]
impl Tool for WeatherTool {
    fn spec(&self) -> ToolSpec {
        let location = json!({
            "type": "string",
            "description": "City or place, optionally with the country (\"Paris, France\"); \
                            omit for the user's home location"
        });
        match self.kind {
            WeatherKind::Now => ToolSpec {
                name: "weather.now".into(),
                description: "Current weather in a place: temperature, feels-like, sky, wind, \
                              humidity and today's range. Use for \"what's the weather\", \
                              \"is it cold outside\"."
                    .into(),
                parameters: json!({
                    "type": "object",
                    "properties": { "location": location },
                    "additionalProperties": false
                }),
            },
            WeatherKind::Forecast => ToolSpec {
                name: "weather.forecast".into(),
                description: "Daily weather forecast for up to 16 days: range, sky, chance of \
                              precipitation and wind. For \"tomorrow\" use from_day 1 and days 1; \
                              for \"the weekend\" count the days from today."
                    .into(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "location": location,
                        "from_day": {
                            "type": "integer", "minimum": 0, "maximum": 15,
                            "description": "0 today, 1 tomorrow, ..."
                        },
                        "days": { "type": "integer", "minimum": 1, "maximum": 16 }
                    },
                    "additionalProperties": false
                }),
            },
        }
    }

    fn capability(&self) -> &str {
        match self.kind {
            WeatherKind::Now => "weather.now",
            WeatherKind::Forecast => "weather.forecast",
        }
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let locale = ctx.principal.locale;
        let place = self.place(ctx, &args).await?;
        let content = match self.kind {
            WeatherKind::Now => {
                let forecast = fetch(&self.http, &place, 1).await?;
                summary::now(&place.label(), &forecast, locale)
            }
            WeatherKind::Forecast => {
                let from = args::clamped(&args, "from_day", 0, MAX_DAYS - 1).unwrap_or(0);
                let days = args::clamped(&args, "days", 1, MAX_DAYS - from)
                    .unwrap_or(3.min(MAX_DAYS - from));
                let forecast = fetch(&self.http, &place, (from + days) as u8).await?;
                summary::days(
                    &place.label(),
                    &forecast.daily,
                    from as usize,
                    days as usize,
                    locale,
                )
            }
        };
        Ok(ToolOutput {
            content,
            tainted: false,
        })
    }
}
