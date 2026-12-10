//! `time.now`: the current date and time.

use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use jiff::tz::TimeZone;
use jiff::{Unit, ZonedDateTime};
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;

/// Reports the current time, in the host's zone or a named IANA zone. Models
/// have no clock, so without it "what time is it" gets invented answers.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeNow;

#[async_trait]
impl Tool for TimeNow {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "time.now".into(),
            description: "Current date, time and weekday. Optionally in an IANA time zone \
                          such as Europe/Moscow or America/New_York."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "timezone": {
                        "type": "string",
                        "description": "IANA time zone; omit for the local zone"
                    }
                },
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "time.now"
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, _ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let zone = match args.get("timezone").and_then(Value::as_str) {
            Some(name) if !name.trim().is_empty() => TimeZone::get(name.trim())
                .map_err(|_| DomainError::invalid(format!("unknown time zone {name}")))?,
            _ => TimeZone::system(),
        };
        let now = ZonedDateTime::now().with_time_zone(zone);
        let now = now.round(Unit::Second).unwrap_or(now);
        Ok(ToolOutput {
            content: format!("{now} ({:?})", now.weekday()),
            tainted: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::TimeNow;
    use crate::domain::tool::{Tool, ToolContext};
    use serde_json::json;
    use sintra_identity::{Assurance, Principal};
    use sintra_shared::{Locale, PrincipalId};

    fn ctx() -> ToolContext {
        ToolContext {
            principal: Principal {
                id: PrincipalId::new("owner"),
                roles: Vec::new(),
                locale: Locale::En,
            },
            assurance: Assurance::Account,
            audience: 1,
            origin: None,
        }
    }

    #[tokio::test]
    async fn a_named_zone_is_used_and_an_unknown_one_is_refused() {
        let out = TimeNow
            .call(&ctx(), json!({"timezone": "Asia/Tokyo"}))
            .await
            .unwrap();
        assert!(
            out.content.contains("+09:00[Asia/Tokyo]"),
            "{}",
            out.content
        );
        assert!(
            TimeNow
                .call(&ctx(), json!({"timezone": "Mars/Base"}))
                .await
                .is_err()
        );
    }
}
