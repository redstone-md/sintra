//! `/memory` and `/profile`: what the assistant remembers about the sender,
//! under the same ACL capabilities as the memory tools.

use super::CommandService;
use sintra_identity::{AccessRequest, Decision};
use sintra_memory::{Selector, render};
use sintra_shared::{DomainError, Locale};
use sintra_tools::ToolContext;

/// Capability that `/memory` and `/profile` need, as `memory.list` does.
const READ: &str = "memory.list";
/// Capability that `/memory forget N` needs, as `memory.forget` does.
const FORGET: &str = "memory.forget";

impl CommandService {
    /// The sender's facts, or the result of forgetting one by number.
    pub(super) async fn memory(&self, ctx: &ToolContext, argument: Option<&str>) -> String {
        let locale = ctx.principal.locale;
        let Some(memory) = &self.memory else {
            return off(locale).into();
        };
        let person = &ctx.principal.id;
        let result = match argument.map(forget_number) {
            None => {
                if let Some(denied) = self.denied(ctx, READ) {
                    return denied;
                }
                memory.list(person).await.map(|facts| {
                    let list = render::facts(&facts, locale);
                    if facts.is_empty() {
                        list
                    } else {
                        format!("{list}\n\n{}", hint(locale))
                    }
                })
            }
            Some(None) => Ok(hint(locale).into()),
            Some(Some(number)) => {
                if let Some(denied) = self.denied(ctx, FORGET) {
                    return denied;
                }
                memory
                    .forget(person, &Selector::Number(number))
                    .await
                    .map(|text| render::forgotten(&text, locale))
            }
        };
        result.unwrap_or_else(|error| refusal(&error, locale))
    }

    /// The sender's profile.
    pub(super) async fn profile(&self, ctx: &ToolContext) -> String {
        let locale = ctx.principal.locale;
        let Some(memory) = &self.memory else {
            return off(locale).into();
        };
        if let Some(denied) = self.denied(ctx, READ) {
            return denied;
        }
        match memory.profile(&ctx.principal.id).await {
            Ok(profile) => render::profile(&profile, locale),
            Err(error) => refusal(&error, locale),
        }
    }

    /// The refusal when the ACL does not plainly allow `capability`; commands
    /// have no confirmation flow, so a rule asking for one refuses.
    fn denied(&self, ctx: &ToolContext, capability: &str) -> Option<String> {
        let decision = self.gate().check(&AccessRequest {
            principal: &ctx.principal,
            assurance: ctx.assurance,
            capability,
            audience: ctx.audience,
        });
        (decision != Decision::Allow).then(|| {
            match ctx.principal.locale {
                Locale::Ru => "Вам недоступна память ассистента.",
                Locale::En => "You are not allowed to use the assistant's memory.",
            }
            .to_owned()
        })
    }
}

/// The number in `forget 3`, `забудь 3` or `3`; `None` for anything else.
fn forget_number(argument: &str) -> Option<usize> {
    let words: Vec<&str> = argument.split_whitespace().collect();
    let number = match words.as_slice() {
        [number] => number,
        [verb, number]
            if ["forget", "delete", "забудь", "забыть", "удали", "удалить"]
                .contains(&verb.to_lowercase().as_str()) =>
        {
            number
        }
        _ => return None,
    };
    number.trim_start_matches('#').parse().ok()
}

fn hint(locale: Locale) -> &'static str {
    match locale {
        Locale::Ru => "Забыть пункт: /memory forget <номер>",
        Locale::En => "To forget an item: /memory forget <number>",
    }
}

fn off(locale: Locale) -> &'static str {
    match locale {
        Locale::Ru => "Долговременная память выключена.",
        Locale::En => "Long-term memory is switched off.",
    }
}

fn refusal(error: &DomainError, locale: Locale) -> String {
    let prefix = match locale {
        Locale::Ru => "Не получилось:",
        Locale::En => "Couldn't do that:",
    };
    format!("{prefix} {}", error.message())
}
