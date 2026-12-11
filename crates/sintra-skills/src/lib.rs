//! Skills.
//!
//! A skill is a directory with a `SKILL.md`: YAML frontmatter (`name`,
//! `description`) and Markdown instructions, the format of OpenClaw, picoclaw
//! and Claude skills. Skills are found in the workspace (`skills/` beside
//! `sintra.toml`), then the user's data directory, then the builtins; the
//! first one with a name wins. The prompt lists names and descriptions; the
//! model loads a whole skill with `skills.read`, which also switches it on in
//! the conversation: an active skill's instructions go into the prompt of
//! every later turn there until `skills.deactivate` or `/clear`. The owner
//! installs skills from GitHub, recorded in `skills.lock` with a SHA-256 of
//! their files. The owner also writes and edits workspace skills from the
//! dashboard; `enabled: false` in the frontmatter switches a skill off.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::active::deactivate_tool::{DEACTIVATE_TOOL, SkillsDeactivate};
pub use application::active::prompt::ActiveSkillsPrompt;
pub use application::active::store::{ActiveSkills, ConversationSkills, MAX_ACTIVE};
pub use application::catalog::SkillCatalog;
pub use application::editor::SkillEditor;
pub use application::installer::{InstallPreview, SkillFetcher, SkillInstaller};
pub use application::prompt::SkillsPrompt;
pub use application::read_tool::{READ_TOOL, SkillsRead};
pub use domain::draft::{MAX_BODY, SkillDraft};
pub use domain::error::SkillError;
pub use domain::skill::{LockState, Skill, SkillMeta, SkillTier};
pub use domain::source::GitHubSource;
pub use infrastructure::github::GitHubFetcher;
pub use infrastructure::paths::user_skills_dir;
