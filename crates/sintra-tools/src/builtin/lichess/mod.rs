//! Lichess tools: `lichess.accept`, `lichess.decline`, `lichess.challenge`,
//! `lichess.games`, `lichess.state`, `lichess.move`, `lichess.resign`,
//! `lichess.draw`, `lichess.chat` and `lichess.upgrade`, over the Bot API
//! of a BOT account. Each call notes the conversation, where the game's
//! news is announced afterwards.

mod kind;

use crate::application::registry::ToolRegistry;
use crate::builtin::common::args;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use kind::{ALL, Kind};
use serde_json::Value;
use sintra_lichess::{ChallengeRequest, Lichess, LichessError, ReplyTarget};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use std::sync::Arc;

/// One Lichess tool.
struct LichessTool {
    kind: Kind,
    lichess: Arc<Lichess>,
}

impl LichessTool {
    async fn run(&self, ctx: &ToolContext, a: &Value) -> Result<String, DomainError> {
        let lichess = &self.lichess;
        let flag = |key: &str| a.get(key).and_then(Value::as_bool).unwrap_or(false);
        let result = match self.kind {
            Kind::Accept => lichess.accept(args::text(a, "challenge")?).await,
            Kind::Decline => {
                let reason = args::optional_text(a, "reason");
                lichess.decline(args::text(a, "challenge")?, reason).await
            }
            Kind::Challenge => lichess.challenge(&challenge(a)?).await,
            Kind::Games => lichess.games().await,
            Kind::State => lichess.state(args::text(a, "game")?).await,
            Kind::Move => {
                let (game, input) = (args::text(a, "game")?, args::text(a, "move")?);
                lichess.play(game, input, flag("offer_draw")).await
            }
            Kind::Resign => lichess.resign(args::text(a, "game")?).await,
            Kind::Draw => lichess.draw(args::text(a, "game")?, flag("accept")).await,
            Kind::Chat => {
                let (game, text) = (args::text(a, "game")?, args::text(a, "text")?);
                lichess.chat(game, text, flag("spectators")).await
            }
            Kind::Upgrade => {
                if !ctx.principal.is_owner() {
                    return Err(DomainError::new(
                        sintra_shared::ErrorKind::Forbidden,
                        "only the owner may upgrade the Lichess account",
                    ));
                }
                if !flag("confirm") {
                    return Err(LichessError::Invalid(
                        "the upgrade is irreversible: ask the owner to confirm, then call again with confirm=true".into(),
                    )
                    .into());
                }
                lichess.upgrade().await
            }
        };
        Ok(result?)
    }
}

/// The challenge of `lichess.challenge`; minutes become clock seconds.
fn challenge(a: &Value) -> Result<ChallengeRequest, DomainError> {
    let minutes = a.get("minutes").and_then(Value::as_f64);
    let increment = a.get("increment").and_then(Value::as_u64).unwrap_or(0);
    let clock = minutes.map(|m| {
        let limit = (m * 60.0).round().clamp(0.0, f64::from(u32::MAX));
        (limit as u32, u32::try_from(increment).unwrap_or(u32::MAX))
    });
    Ok(ChallengeRequest {
        username: args::text(a, "username")?.to_owned(),
        rated: a.get("rated").and_then(Value::as_bool).unwrap_or(false),
        clock,
        days: a
            .get("days")
            .and_then(Value::as_u64)
            .map(|d| u32::try_from(d).unwrap_or(u32::MAX)),
        color: args::optional_text(a, "color")
            .unwrap_or("random")
            .to_owned(),
    })
}

#[async_trait]
impl Tool for LichessTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.kind.name().into(),
            description: self.kind.description().into(),
            parameters: self.kind.parameters(),
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        self.kind.risk()
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        self.lichess.remember(ReplyTarget {
            principal: ctx.principal.clone(),
            audience: ctx.audience,
            origin: ctx.origin.clone(),
        });
        let content = self.run(ctx, &args).await?;
        // Names and games come from Lichess users.
        Ok(ToolOutput {
            content,
            tainted: matches!(self.kind, Kind::Games | Kind::State),
        })
    }
}

/// Registers the Lichess tools over `lichess`.
pub fn register_lichess(registry: &mut ToolRegistry, lichess: Arc<Lichess>) {
    for kind in ALL {
        registry.register(Arc::new(LichessTool {
            kind,
            lichess: lichess.clone(),
        }));
    }
}
