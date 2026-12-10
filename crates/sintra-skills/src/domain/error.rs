//! Why a skill could not be read, installed or removed.

/// Errors of the skills domain.
#[derive(Debug, thiserror::Error)]
pub enum SkillError {
    /// No skill has this name.
    #[error("no skill named {0}")]
    NotFound(String),
    /// The name breaks the naming rules.
    #[error("skill name {0:?} must be 1 to 64 letters, digits and single hyphens")]
    InvalidName(String),
    /// `SKILL.md` is missing or malformed.
    #[error("invalid SKILL.md: {0}")]
    Invalid(String),
    /// The install source cannot be parsed.
    #[error("invalid source {0:?}: use owner/repo/path, or a github.com tree or blob URL")]
    InvalidSource(String),
    /// Downloading failed.
    #[error("download failed: {0}")]
    Download(String),
    /// The download is larger than allowed.
    #[error("the skill is too large: {0}")]
    TooLarge(String),
    /// The skill is installed and replacing it was not asked for.
    #[error("skill {0} is already installed")]
    AlreadyInstalled(String),
    /// The files changed between the preview and the install.
    #[error("the skill changed since it was previewed; preview it again")]
    Changed,
    /// Only skills in the user's data directory can be removed.
    #[error("skill {0} is not an installed skill")]
    NotRemovable(String),
    /// No user data directory could be found.
    #[error("no data directory: set HOME or XDG_DATA_HOME")]
    NoDataDir,
    /// A file could not be read or written.
    #[error("{0}")]
    Io(String),
}

impl From<std::io::Error> for SkillError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}
