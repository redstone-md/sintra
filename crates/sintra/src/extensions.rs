//! MCP servers and skills: the tools and prompt text they add to the agent.

use sintra_agent::Agent;
use sintra_config::{ConfigStore, SecretStore};
use sintra_identity::ToolGate;
use sintra_mcp::McpManager;
use sintra_skills::{GitHubFetcher, SkillCatalog, SkillInstaller, SkillsPrompt, SkillsRead};
use sintra_tools::ToolRegistry;
use std::sync::Arc;

/// Secret that authenticates skill downloads from GitHub, when set.
const GITHUB_TOKEN: &str = "GITHUB_TOKEN";

/// The MCP manager and the skills catalog of a running Sintra.
pub struct Extensions {
    pub mcp: Arc<McpManager>,
    pub skills: Arc<SkillCatalog>,
    secrets: Arc<SecretStore>,
}

impl Extensions {
    /// Creates both; nothing connects or reads skills yet. Workspace skills
    /// live in `skills/` beside the configuration.
    pub fn load(store: &Arc<ConfigStore>, secrets: &Arc<SecretStore>) -> anyhow::Result<Self> {
        let mcp = McpManager::new(store.clone(), secrets.clone())?;
        let workspace = store.path().parent().map(|dir| dir.join("skills"));
        let skills = Arc::new(SkillCatalog::new(
            workspace,
            sintra_skills::user_skills_dir(),
        ));
        Ok(Self {
            mcp,
            skills,
            secrets: secrets.clone(),
        })
    }

    /// Adds the MCP tools, `tools.search` and `skills.read` to `registry`.
    pub fn register(&self, registry: &mut ToolRegistry) {
        self.mcp.register(registry);
        registry.register(Arc::new(SkillsRead::new(self.skills.clone())));
    }

    /// The agent with the skills catalog in its prompt.
    pub fn extend(&self, agent: Agent, gate: ToolGate) -> Agent {
        agent.with_section(Arc::new(SkillsPrompt::new(self.skills.clone(), gate)))
    }

    /// The owner's skill installer, using `GITHUB_TOKEN` when it is set.
    pub fn installer(&self) -> anyhow::Result<SkillInstaller> {
        let fetcher = GitHubFetcher::new(self.secrets.get(GITHUB_TOKEN))?;
        Ok(SkillInstaller::new(self.skills.clone(), Arc::new(fetcher)))
    }
}
