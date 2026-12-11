//! Why a gateway request or start-up failed.

/// Errors of the gateway use cases.
#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    /// The configured token is missing or too short.
    #[error("the gateway token must be at least {min_len} characters")]
    WeakToken {
        /// Required length in characters.
        min_len: usize,
    },
    /// The request carried no valid bearer token.
    #[error("unauthorized")]
    Unauthorized,
    /// The submitted configuration failed validation.
    #[error("{0}")]
    InvalidConfig(String),
    /// The key name is not an environment variable name.
    #[error("key name must match ^[A-Z][A-Z0-9_]{{1,63}}$ and not start with SINTRA_")]
    InvalidSecretName,
    /// The key value is empty.
    #[error("key value is empty")]
    EmptySecret,
    /// A file could not be written.
    #[error("{0}")]
    Storage(String),
    /// The catalogue could not answer.
    #[error(transparent)]
    Catalog(#[from] sintra_catalog::CatalogError),
    /// The chat message is empty or too long.
    #[error("message must be 1 to {max_chars} characters")]
    InvalidMessage {
        /// Limit in characters.
        max_chars: usize,
    },
    /// Every LLM provider failed.
    #[error("{0}")]
    Llm(String),
    /// `/stop` cancelled the turn.
    #[error("the turn was stopped")]
    Cancelled,
    /// Signing in to ChatGPT failed.
    #[error(transparent)]
    ChatgptAuth(#[from] sintra_llm::AuthError),
    /// No voice of that name is in the catalog.
    #[error("unknown voice {0}")]
    UnknownVoice(String),
    /// The speech engine could not download or speak.
    #[error("{0}")]
    Speech(String),
    /// The scheduler refused or failed.
    #[error(transparent)]
    Schedule(#[from] sintra_scheduler::ScheduleError),
    /// The watches refused or failed.
    #[error(transparent)]
    Watch(#[from] sintra_scheduler::WatchError),
    /// The soundpad refused the request or a download failed.
    #[error("{}", .0.message())]
    Sound(sintra_shared::DomainError),
    /// A recording or voice room refused the request.
    #[error("{}", .0.message())]
    Recording(sintra_shared::DomainError),
    /// The memory refused the request or its storage failed.
    #[error("{}", .0.message())]
    Memory(sintra_shared::DomainError),
    /// No MCP server or skill has this name, or metrics are off.
    #[error("{0}")]
    NotFound(String),
    /// A query string value is out of range.
    #[error("{0}")]
    InvalidQuery(String),
    /// Installing, reading or removing a skill failed.
    #[error(transparent)]
    Skill(#[from] sintra_skills::SkillError),
    /// The built-in browser refused or failed.
    #[error(transparent)]
    Browser(#[from] sintra_browser::BrowserError),
    /// The phrase is longer than allowed.
    #[error("phrase is longer than {max_chars} characters")]
    PhraseTooLong {
        /// Limit in characters.
        max_chars: usize,
    },
    /// `acl.toml` rejected the change or could not be read or written.
    #[error(transparent)]
    Acl(#[from] sintra_identity::PolicyError),
}
