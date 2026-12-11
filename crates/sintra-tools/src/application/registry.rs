//! Holds every tool and filters them per principal.

use crate::domain::source::ToolSource;
use crate::domain::tool::{Tool, ToolContext};
use sintra_identity::{AccessRequest, Decision, ToolGate};
use sintra_llm::ToolSpec;
use std::collections::BTreeMap;
use std::sync::Arc;

/// All registered tools, keyed by name, and the dynamic sources asked on
/// every turn. A static tool wins over a source tool of the same name.
pub struct ToolRegistry {
    tools: BTreeMap<String, Arc<dyn Tool>>,
    sources: Vec<Arc<dyn ToolSource>>,
    gate: ToolGate,
}

impl ToolRegistry {
    /// Creates an empty registry guarded by the gate.
    pub fn new(gate: ToolGate) -> Self {
        Self {
            tools: BTreeMap::new(),
            sources: Vec::new(),
            gate,
        }
    }

    /// Adds or replaces a tool.
    pub fn register(&mut self, tool: Arc<dyn Tool>) {
        self.tools.insert(tool.spec().name, tool);
    }

    /// Adds a dynamic source of tools.
    pub fn add_source(&mut self, source: Arc<dyn ToolSource>) {
        self.sources.push(source);
    }

    /// The gate that guards the tools.
    pub fn gate(&self) -> &ToolGate {
        &self.gate
    }

    /// Name and capability of every registered tool, by name. Tools of
    /// dynamic sources such as MCP servers are left out.
    pub fn capabilities(&self) -> Vec<(String, String)> {
        self.tools
            .iter()
            .map(|(name, tool)| (name.clone(), tool.capability().to_owned()))
            .collect()
    }

    /// Looks a tool up by name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools
            .get(name)
            .cloned()
            .or_else(|| self.sources.iter().find_map(|source| source.find(name)))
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

    /// Starts a turn of `ctx` in every source.
    pub fn begin_turn(&self, ctx: &ToolContext) {
        for source in &self.sources {
            source.begin_turn(ctx);
        }
    }

    /// Specs of the tools the caller could use, possibly after confirmation. Denied
    /// tools are hidden, so the model never plans around them.
    pub fn visible_specs(&self, ctx: &ToolContext) -> Vec<ToolSpec> {
        let dynamic = self.sources.iter().flat_map(|source| source.offered(ctx));
        let mut specs: BTreeMap<String, ToolSpec> = BTreeMap::new();
        for tool in self.tools.values().cloned().chain(dynamic) {
            if self.decide(tool.as_ref(), ctx) == Decision::Deny {
                continue;
            }
            let spec = tool.spec();
            specs.entry(spec.name.clone()).or_insert(spec);
        }
        specs.into_values().collect()
    }
}
