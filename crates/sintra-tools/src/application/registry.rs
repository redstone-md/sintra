//! Holds every tool and filters them per principal.

use crate::domain::tool::{Tool, ToolContext};
use sintra_identity::{AccessRequest, Decision, ToolGate};
use sintra_llm::ToolSpec;
use std::collections::BTreeMap;
use std::sync::Arc;

/// All registered tools, keyed by name.
pub struct ToolRegistry {
    tools: BTreeMap<String, Arc<dyn Tool>>,
    gate: ToolGate,
}

impl ToolRegistry {
    /// Creates an empty registry guarded by the gate.
    pub fn new(gate: ToolGate) -> Self {
        Self {
            tools: BTreeMap::new(),
            gate,
        }
    }

    /// Adds or replaces a tool.
    pub fn register(&mut self, tool: Arc<dyn Tool>) {
        self.tools.insert(tool.spec().name, tool);
    }

    /// Looks a tool up by name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools.get(name).cloned()
    }

    /// The gate's decision for calling `tool` in `ctx`.
    pub fn decide(&self, tool: &dyn Tool, ctx: &ToolContext) -> Decision {
        self.gate.check(&AccessRequest {
            principal: &ctx.principal,
            assurance: ctx.assurance,
            capability: tool.capability(),
            audience: ctx.audience,
        })
    }

    /// Specs of the tools the caller could use, possibly after confirmation. Denied
    /// tools are hidden, so the model never plans around them.
    pub fn visible_specs(&self, ctx: &ToolContext) -> Vec<ToolSpec> {
        self.tools
            .values()
            .filter(|tool| self.decide(tool.as_ref(), ctx) != Decision::Deny)
            .map(|tool| tool.spec())
            .collect()
    }
}
