//! HTTP gateway.
//!
//! Serves a token-protected JSON API under `/api/v1` and, optionally, the built
//! web dashboard. The API reads and saves the configuration, stores provider
//! keys, signs a ChatGPT account in, manages MCP servers and skills, lists
//! provider presets and models, lists and cancels scheduled jobs, manages the
//! soundpad, lists, serves and plays voice-room recordings, shows and
//! steers the built-in browser's tabs, edits what the assistant remembers
//! about each person, edits the people and role rules
//! of `acl.toml` and applies them live, streams load, latency and live
//! activity, runs phrases
//! through the voice interpreter, and lists, downloads and previews the speech
//! voices; it never returns secret values.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::auth::TokenAuth;
pub use application::browser::BrowserAdminService;
pub use application::catalog::CatalogService;
pub use application::chat::ChatService;
pub use application::chatgpt_auth::ChatgptAuthService;
pub use application::config::ConfigService;
pub use application::mcp::McpService;
pub use application::memory::MemoryAdminService;
pub use application::metrics::MetricsService;
pub use application::parse::ParseService;
pub use application::provider_test::ProviderTestService;
pub use application::recognition::RecognitionService;
pub use application::recordings::RecordingService;
pub use application::schedule::ScheduleService;
pub use application::secrets::SecretService;
pub use application::skills::SkillService;
pub use application::sounds::SoundService;
pub use application::status::StatusService;
pub use application::users::UsersService;
pub use application::voices::VoiceService;
pub use application::watch::WatchService;
pub use domain::error::GatewayError;
pub use domain::token::GatewayToken;
pub use domain::users::CapabilityDto;
pub use infrastructure::engine_cli::EngineCli;
pub use presentation::http::server::{Gateway, GatewayServices};
