//! `calc`: arithmetic and unit conversion with fend, an arbitrary-precision
//! calculator that knows hundreds of units. It parses expressions only and
//! never runs code; a deadline stops runaway calculations.

use crate::builtin::common::args;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};
use std::time::{Duration, Instant};

/// Longest accepted expression.
const MAX_INPUT_CHARS: usize = 300;
/// Longest result handed back.
const MAX_OUTPUT_CHARS: usize = 300;
/// Time one evaluation may take.
const DEADLINE: Duration = Duration::from_millis(500);

/// The `calc` tool.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Calc;

/// Stops fend once the deadline passes.
struct Deadline(Instant);

impl fend_core::Interrupt for Deadline {
    fn should_interrupt(&self) -> bool {
        Instant::now() >= self.0
    }
}

/// Evaluates `expression`; the error is fend's own message.
pub(crate) fn evaluate(expression: &str) -> Result<String, String> {
    let mut context = fend_core::Context::new();
    let deadline = Deadline(Instant::now() + DEADLINE);
    let result = fend_core::evaluate_with_interrupt(expression, &mut context, &deadline)?;
    Ok(result.get_main_result().trim().to_owned())
}

#[async_trait]
impl Tool for Calc {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "calc".into(),
            description: "Exact calculator with units. Use it for any arithmetic, percentages, \
                          powers and roots, and for unit conversion: length, weight, volume, \
                          speed, temperature, area, data, time. Write the expression in English \
                          notation, e.g. \"15% of 2400\", \"sqrt(2)*3\", \"5 miles to km\", \
                          \"100 °F to °C\", \"3 cups to ml\", \"2 GiB to MB\". Not for currencies: \
                          use currency.convert."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "expression": { "type": "string", "description": "The expression" }
                },
                "required": ["expression"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "calc"
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let expression = args::text(&args, "expression")?;
        if expression.chars().count() > MAX_INPUT_CHARS {
            return Err(DomainError::invalid("the expression is too long"));
        }
        let input = expression.to_owned();
        let result = tokio::task::spawn_blocking(move || evaluate(&input))
            .await
            .map_err(|_| DomainError::unavailable("the calculation failed"))?
            .map_err(|reason| DomainError::invalid(format!("cannot calculate: {reason}")))?;
        let result = args::shorten(&result, MAX_OUTPUT_CHARS);
        let result = match ctx.principal.locale {
            Locale::En => result,
            // A decimal comma reads correctly in Russian speech.
            Locale::Ru => result.replace('.', ","),
        };
        Ok(ToolOutput {
            content: format!("{expression} = {result}"),
            tainted: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    #[test]
    fn arithmetic_and_units_are_evaluated() {
        assert_eq!(evaluate("2^10 + 15% * 200").unwrap(), "1054");
        assert_eq!(evaluate("15% of 2400").unwrap(), "360");
        assert_eq!(evaluate("5 miles to km").unwrap(), "8.04672 km");
        assert!(evaluate("100 °F to °C").unwrap().contains("37.7"));
        assert!(evaluate("1/0").is_err());
        assert!(evaluate("rm -rf /").is_err());
    }
}
