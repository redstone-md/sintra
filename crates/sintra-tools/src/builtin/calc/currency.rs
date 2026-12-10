//! `currency.convert`: an amount from one currency to another at the
//! latest daily rates.

use super::rates::{RateCache, Source};
use crate::builtin::common::args;
use crate::builtin::common::spoken::number;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};

/// The `currency.convert` tool.
pub(crate) struct CurrencyConvert {
    rates: RateCache,
}

impl CurrencyConvert {
    /// Creates the tool over a rate cache.
    pub(crate) fn new(rates: RateCache) -> Self {
        Self { rates }
    }
}

/// An ISO 4217 code from what the model passed: a code in any case or a
/// common sign.
fn code(raw: &str) -> String {
    match raw.trim() {
        "$" => "USD".into(),
        "€" => "EUR".into(),
        "₽" | "RUR" | "rur" => "RUB".into(),
        "£" => "GBP".into(),
        "¥" => "JPY".into(),
        other => other.to_ascii_uppercase(),
    }
}

#[async_trait]
impl Tool for CurrencyConvert {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "currency.convert".into(),
            description: "Convert money between currencies at today's rates (ECB reference \
                          rates, market rates for others such as RUB). Use ISO codes: USD, EUR, \
                          RUB, GBP, CNY, JPY, KZT, TRY, ... Also answers \"what is the dollar \
                          rate\" with amount 1."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "amount": { "type": "number", "description": "Amount to convert; 1 for a rate" },
                    "from": { "type": "string", "description": "ISO code of the source currency" },
                    "to": { "type": "string", "description": "ISO code of the target currency" }
                },
                "required": ["amount", "from", "to"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "currency.convert"
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let amount = args
            .get("amount")
            .and_then(Value::as_f64)
            .filter(|amount| amount.is_finite())
            .ok_or_else(|| DomainError::invalid("amount must be a number"))?;
        let (from, to) = (
            code(args::text(&args, "from")?),
            code(args::text(&args, "to")?),
        );
        let rates = self.rates.rates().await?;
        let (result, sources) = rates
            .convert(amount, &from, &to)
            .ok_or_else(|| DomainError::invalid(format!("no exchange rate for {from} or {to}")))?;
        let locale = ctx.principal.locale;
        let decimals = if result.abs() >= 100.0 { 2 } else { 4 };
        let source = match (
            sources.contains(&Source::OpenErApi),
            &rates.ecb_date,
            locale,
        ) {
            (false, Some(date), Locale::En) => format!("ECB rate of {date}"),
            (false, Some(date), Locale::Ru) => format!("курс ЕЦБ на {date}"),
            (_, _, Locale::En) => "market rate, open.er-api.com".to_owned(),
            (_, _, Locale::Ru) => "рыночный курс, open.er-api.com".to_owned(),
        };
        Ok(ToolOutput {
            content: format!(
                "{} {from} = {} {to} ({source})",
                number(amount, 4, locale),
                number(result, decimals, locale)
            ),
            tainted: false,
        })
    }
}
