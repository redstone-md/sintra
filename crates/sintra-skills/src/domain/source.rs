//! Where a skill is installed from.

use crate::domain::error::SkillError;
use std::fmt;

/// A directory in a GitHub repository that holds a `SKILL.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubSource {
    /// Repository owner.
    pub owner: String,
    /// Repository name.
    pub repo: String,
    /// Directory inside the repository; empty for the root.
    pub path: String,
    /// Branch, tag or commit; `None` for the default branch.
    pub reference: Option<String>,
}

impl GitHubSource {
    /// Parses `owner/repo[/path][@ref]` or a `github.com` URL of a
    /// repository, a `tree/<ref>/<path>` directory or a `blob/<ref>/<path>`
    /// file (a `SKILL.md` stands for its directory). In URLs the first
    /// segment after `tree` or `blob` is the ref.
    pub fn parse(text: &str) -> Result<Self, SkillError> {
        let invalid = || SkillError::InvalidSource(text.to_owned());
        let trimmed = text.trim().trim_end_matches('/');
        let url = ["https://github.com/", "http://github.com/", "github.com/"]
            .iter()
            .find_map(|prefix| trimmed.strip_prefix(prefix));
        let source = match url {
            Some(rest) => {
                let rest = rest.split(['?', '#']).next().unwrap_or_default();
                let parts: Vec<&str> = rest.split('/').collect();
                match parts.as_slice() {
                    [owner, repo] => Self::new(owner, repo, "", None),
                    [owner, repo, "tree" | "blob", reference, path @ ..] => {
                        Self::new(owner, repo, &path.join("/"), Some(reference))
                    }
                    _ => return Err(invalid()),
                }
            }
            None => {
                let (location, reference) = match trimmed.split_once('@') {
                    Some((location, reference)) => (location, Some(reference)),
                    None => (trimmed, None),
                };
                let mut parts = location.splitn(3, '/');
                let owner = parts.next().unwrap_or_default();
                let repo = parts.next().ok_or_else(invalid)?;
                Self::new(owner, repo, parts.next().unwrap_or_default(), reference)
            }
        };
        let mut source = source;
        if source.path == "SKILL.md" || source.path.ends_with("/SKILL.md") {
            let cut = source.path.len() - "SKILL.md".len();
            source.path = source.path[..cut].trim_end_matches('/').to_owned();
        }
        source.valid().then_some(source).ok_or_else(invalid)
    }

    fn new(owner: &str, repo: &str, path: &str, reference: Option<&str>) -> Self {
        Self {
            owner: owner.to_owned(),
            repo: repo.trim_end_matches(".git").to_owned(),
            path: path.trim_matches('/').to_owned(),
            reference: reference.filter(|r| !r.is_empty()).map(str::to_owned),
        }
    }

    fn valid(&self) -> bool {
        let name = |s: &str| {
            !s.is_empty()
                && s.len() <= 100
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
                && s != "."
                && s != ".."
        };
        let path_ok = self.path.is_empty()
            || self
                .path
                .split('/')
                .all(|p| !p.is_empty() && p != "." && p != ".." && !p.contains('\\'));
        let ref_ok = self.reference.as_deref().is_none_or(|r| {
            r.len() <= 200 && !r.contains("..") && r.chars().all(|c| c.is_ascii_graphic())
        });
        name(&self.owner) && name(&self.repo) && path_ok && ref_ok
    }
}

impl fmt::Display for GitHubSource {
    /// `github:owner/repo/path@ref`, as recorded in `skills.lock`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "github:{}/{}", self.owner, self.repo)?;
        if !self.path.is_empty() {
            write!(f, "/{}", self.path)?;
        }
        if let Some(reference) = &self.reference {
            write!(f, "@{reference}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::GitHubSource;

    fn parsed(text: &str) -> String {
        GitHubSource::parse(text).unwrap().to_string()
    }

    #[test]
    fn shorthand_and_urls_parse() {
        assert_eq!(parsed("acme/skills/weather"), "github:acme/skills/weather");
        assert_eq!(parsed("acme/skills@v1"), "github:acme/skills@v1");
        assert_eq!(
            parsed("https://github.com/acme/skills/tree/main/skills/pdf"),
            "github:acme/skills/skills/pdf@main"
        );
        assert_eq!(
            parsed("https://github.com/acme/skills/blob/main/pdf/SKILL.md"),
            "github:acme/skills/pdf@main"
        );
        assert_eq!(
            parsed("https://github.com/acme/skills"),
            "github:acme/skills"
        );
        for bad in [
            "acme",
            "acme/../x",
            "https://github.com/acme",
            "a/b/../c",
            "a b/c",
        ] {
            assert!(GitHubSource::parse(bad).is_err(), "{bad}");
        }
    }
}
