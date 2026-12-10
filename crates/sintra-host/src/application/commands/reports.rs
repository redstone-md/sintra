//! `/context`, `/model` and `/status`.

use super::{CommandService, MODEL_CAPABILITY};
use crate::domain::command_reply::CommandReply;
use crate::domain::report::{ContextReport, ModelChoice, ModelLabel, StatusReport};
use sintra_identity::{AccessRequest, Decision};
use sintra_llm::{Cooldowns, Provider, ProviderChain, Role, estimate_messages};
use sintra_tools::ToolContext;
use std::sync::Arc;

impl CommandService {
    /// The history's size and the model, or `None` when it cannot be read.
    pub(super) async fn context(&self, key: &str) -> Option<ContextReport> {
        let history = match self.history.history(key).await {
            Ok(history) => history,
            Err(error) => {
                tracing::warn!(%key, %error, "cannot read the history for /context");
                return None;
            }
        };
        Some(ContextReport {
            messages: history.len(),
            tokens: estimate_messages(&history),
            summary: history.first().is_some_and(|m| m.role == Role::System),
            model: first(&self.chain(key)),
        })
    }

    pub(super) fn model_choice(&self, key: &str) -> ModelChoice {
        ModelChoice {
            current: first(&self.chain(key)),
            available: labels(&self.chains.current()),
        }
    }

    /// Puts provider `name` first for `key` when the ACL allows it.
    pub(super) fn switch_model(&self, key: &str, ctx: &ToolContext, name: &str) -> CommandReply {
        let decision = self.gate.check(&AccessRequest {
            principal: &ctx.principal,
            assurance: ctx.assurance,
            capability: MODEL_CAPABILITY,
            audience: ctx.audience,
        });
        // There is no confirmation flow for commands yet, so a rule that asks
        // for one refuses.
        if decision != Decision::Allow {
            return CommandReply::ModelDenied;
        }
        let base = self.chains.current();
        let Some(preferred) = base.preferring(name) else {
            return CommandReply::ModelUnknown {
                name: name.to_owned(),
                available: labels(&base),
            };
        };
        // `preferring` found the provider, so the chain is not empty.
        let chosen = label(&preferred.providers()[0]);
        // Choosing the configured first provider is the same as no choice.
        let is_default = base.providers()[0].name() == chosen.name;
        self.choices
            .set(key, (!is_default).then(|| chosen.name.clone()));
        CommandReply::ModelSwitched(chosen)
    }

    pub(super) fn status(&self, key: &str) -> StatusReport {
        let chain = self.chain(key);
        let cooldowns = chain.cooldowns();
        let ready = chain
            .providers()
            .iter()
            .filter(|p| {
                cooldowns
                    .remaining(&Cooldowns::key(p.name(), p.model()))
                    .is_none()
            })
            .count();
        StatusReport {
            version: env!("CARGO_PKG_VERSION"),
            uptime: self.started.elapsed(),
            model: first(&chain),
            providers: chain.providers().len(),
            ready,
            busy: self.turns.is_running(key),
        }
    }
}

fn label(provider: &Arc<dyn Provider>) -> ModelLabel {
    ModelLabel {
        name: provider.name().to_owned(),
        model: provider.model().to_owned(),
    }
}

fn first(chain: &ProviderChain) -> Option<ModelLabel> {
    chain.providers().first().map(label)
}

fn labels(chain: &ProviderChain) -> Vec<ModelLabel> {
    chain.providers().iter().map(label).collect()
}
