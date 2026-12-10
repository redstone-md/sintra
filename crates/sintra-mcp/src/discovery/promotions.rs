//! Hidden tools found by `tools.search`, offered for a number of turns per
//! conversation.

use sintra_tools::ToolContext;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Conversations tracked at once; beyond this the oldest state is dropped.
const MAX_SCOPES: usize = 2_000;

/// Remaining turns of each promoted tool, by conversation and principal.
#[derive(Default)]
pub struct Promotions {
    scopes: Mutex<HashMap<String, HashMap<String, u8>>>,
}

impl Promotions {
    /// Offers `names` in `ctx`'s conversation for the rest of this turn and
    /// the next `turns` turns.
    pub fn promote(&self, ctx: &ToolContext, names: &[String], turns: u8) {
        let mut scopes = self.lock();
        if scopes.len() >= MAX_SCOPES {
            scopes.clear();
        }
        let scope = scopes.entry(scope(ctx)).or_default();
        for name in names {
            scope.insert(name.clone(), turns.saturating_add(1));
        }
    }

    /// Ages the promotions of `ctx`'s conversation by one turn.
    pub fn begin_turn(&self, ctx: &ToolContext) {
        let mut scopes = self.lock();
        let key = scope(ctx);
        if let Some(scope) = scopes.get_mut(&key) {
            scope.retain(|_, left| {
                *left -= 1;
                *left > 0
            });
            if scope.is_empty() {
                scopes.remove(&key);
            }
        }
    }

    /// Tools promoted in `ctx`'s conversation now.
    pub fn active(&self, ctx: &ToolContext) -> HashSet<String> {
        self.lock()
            .get(&scope(ctx))
            .map(|scope| scope.keys().cloned().collect())
            .unwrap_or_default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, HashMap<String, u8>>> {
        self.scopes.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One scope per principal and conversation; the dashboard and the CLI have
/// no conversation origin and share one per principal.
fn scope(ctx: &ToolContext) -> String {
    let principal = ctx.principal.id.as_str();
    match &ctx.origin {
        Some(origin) => format!(
            "{principal}|{}:{}",
            origin.channel.as_str(),
            origin.conversation.as_str()
        ),
        None => principal.to_owned(),
    }
}
