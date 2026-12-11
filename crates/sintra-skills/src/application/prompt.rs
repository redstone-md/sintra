//! The skills block of the system prompt.

use crate::application::catalog::SkillCatalog;
use crate::application::read_tool::READ_TOOL;
use sintra_agent::PromptSection;
use sintra_identity::{AccessRequest, Decision, ToolGate};
use sintra_tools::ToolContext;
use std::sync::Arc;

/// Most skills listed in the prompt.
const MAX_LISTED: usize = 40;
/// Longest description in the prompt.
const MAX_DESCRIPTION: usize = 200;

/// Lists skill names and descriptions for callers who may use
/// `skills.read`; nothing for the rest or when there are no skills.
pub struct SkillsPrompt {
    catalog: Arc<SkillCatalog>,
    gate: ToolGate,
}

impl SkillsPrompt {
    /// Creates the section.
    pub fn new(catalog: Arc<SkillCatalog>, gate: ToolGate) -> Self {
        Self { catalog, gate }
    }
}

impl PromptSection for SkillsPrompt {
    fn section(&self, ctx: &ToolContext) -> Option<String> {
        let decision = self.gate.check(&AccessRequest {
            principal: &ctx.principal,
            assurance: ctx.assurance,
            capability: READ_TOOL,
            audience: ctx.audience,
        });
        if decision == Decision::Deny {
            return None;
        }
        let mut skills = self.catalog.list();
        skills.retain(|skill| skill.enabled);
        if skills.is_empty() {
            return None;
        }
        let mut block = String::from(
            "<skills>\nSkills hold instructions for specific tasks. When a request matches \
             one, call skills.read with its name first, then follow it.\n",
        );
        for skill in skills.iter().take(MAX_LISTED) {
            let description: String = skill.description.chars().take(MAX_DESCRIPTION).collect();
            block.push_str(&format!("- {}: {}\n", skill.name, description));
        }
        block.push_str("</skills>");
        Some(block)
    }
}
