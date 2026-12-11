//! Why `acl.toml` was rejected.

/// Error raised when `acl.toml` cannot be read or is malformed.
#[derive(Debug, thiserror::Error)]
pub enum PolicyError {
    /// The file exists but cannot be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file.
        path: String,
        /// The I/O error.
        source: std::io::Error,
    },
    /// The file is not valid TOML or does not match the schema.
    #[error("invalid acl policy: {0}")]
    Parse(String),
    /// A capability pattern is not a valid glob.
    #[error("invalid capability pattern {pattern:?}: {reason}")]
    Pattern {
        /// The offending pattern.
        pattern: String,
        /// Why it was rejected.
        reason: String,
    },
    /// A person entry is inconsistent: empty or repeated id.
    #[error("invalid acl people: {0}")]
    Person(String),
    /// An account is not shaped `<channel>:<id>` or belongs to two people.
    #[error("invalid acl account {account:?}: {reason}")]
    Account {
        /// The account as written.
        account: String,
        /// Why it was rejected.
        reason: &'static str,
    },
    /// No person has this id.
    #[error("no person with id {0:?}")]
    UnknownPerson(String),
    /// The change would leave nobody with the owner role.
    #[error(
        "keep at least one person with the owner role: the dashboard and voice auto-join act as them"
    )]
    LastOwner,
    /// A role or capability name is malformed.
    #[error("invalid {0}")]
    Invalid(String),
    /// The file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file.
        path: String,
        /// The I/O error.
        source: std::io::Error,
    },
}
