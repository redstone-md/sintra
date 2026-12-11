//! A skill and the rules for its name.

use serde::Serialize;
use std::path::PathBuf;

/// Longest name.
pub const MAX_NAME: usize = 64;
/// Longest description.
pub const MAX_DESCRIPTION: usize = 1_024;

/// Where a skill was found, in lookup order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillTier {
    /// `skills/` beside `sintra.toml`.
    Workspace,
    /// The user's data directory, where installs go.
    User,
    /// Shipped in the binary.
    Builtin,
}

/// Whether an installed skill still matches `skills.lock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LockState {
    /// Not installed by Sintra, so not in the lock file.
    Unlocked,
    /// The files hash to the recorded SHA-256.
    Verified,
    /// The files changed since the install.
    Modified,
}

/// Name, description and location of a skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkillMeta {
    /// Name used in the catalog, `skills.read` and `/use`.
    pub name: String,
    /// When to use the skill.
    pub description: String,
    /// Where it was found.
    pub tier: SkillTier,
    /// Its directory; `None` for builtins.
    pub dir: Option<PathBuf>,
    /// `false` when its frontmatter says `enabled: false`: the model neither
    /// sees nor loads it, and an active copy stops applying.
    pub enabled: bool,
}

/// A skill with its instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// Name, description and location.
    pub meta: SkillMeta,
    /// `SKILL.md` without the frontmatter.
    pub body: String,
}

/// Whether `name` follows the naming rules of OpenClaw, picoclaw and Claude
/// skills: ASCII letters and digits in groups joined by single hyphens, at
/// most 64 characters.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name
            .split('-')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::valid_name;

    #[test]
    fn names_follow_the_shared_rules() {
        for good in ["weather", "skill-creator", "PDF2text", "a"] {
            assert!(valid_name(good), "{good}");
        }
        for bad in [
            "",
            "-a",
            "a-",
            "a--b",
            "a_b",
            "a.b",
            "../x",
            &"a".repeat(65),
        ] {
            assert!(!valid_name(bad), "{bad}");
        }
    }
}
