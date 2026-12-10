//! The MCP tools as a dynamic source of the tool registry.

use crate::application::manager::McpManager;
use crate::discovery::search::{SEARCH_TOOL, ToolSearch};
use sintra_tools::{Tool, ToolContext, ToolSource};
use std::sync::Arc;

/// Offers the tools of visible servers, the promoted tools of hidden ones,
/// and `tools.search` while any hidden server is switched on.
pub struct McpToolSource {
    manager: Arc<McpManager>,
    search: Arc<ToolSearch>,
}

impl McpToolSource {
    /// Creates the source.
    pub fn new(manager: Arc<McpManager>, search: ToolSearch) -> Self {
        Self {
            manager,
            search: Arc::new(search),
        }
    }
}

impl ToolSource for McpToolSource {
    fn offered(&self, ctx: &ToolContext) -> Vec<Arc<dyn Tool>> {
        let promoted = self.manager.promotions().active(ctx);
        let mut offered: Vec<Arc<dyn Tool>> = Vec::new();
        let mut any_hidden = false;
        for server in self.manager.handles() {
            let config = server.config();
            if !config.enabled {
                continue;
            }
            let hidden = config.is_hidden();
            any_hidden |= hidden;
            for tool in server.tools() {
                if !hidden || promoted.contains(&tool.spec().name) {
                    offered.push(tool);
                }
            }
        }
        if any_hidden {
            offered.push(self.search.clone());
        }
        offered
    }

    fn find(&self, name: &str) -> Option<Arc<dyn Tool>> {
        if name == SEARCH_TOOL {
            return Some(self.search.clone());
        }
        self.manager
            .handles()
            .into_iter()
            .flat_map(|server| server.tools())
            .find(|tool| tool.spec().name == name)
            .map(|tool| tool as Arc<dyn Tool>)
    }

    fn begin_turn(&self, ctx: &ToolContext) {
        self.manager.promotions().begin_turn(ctx);
    }
}
