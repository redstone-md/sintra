//! LLM domain.
//!
//! Every backend (Anthropic Messages, any OpenAI-compatible endpoint such as NVIDIA
//! NIM, Groq, Gemini, OpenRouter or a local llama.cpp, and a ChatGPT account
//! through the Codex backend) implements [`Provider`].
//! [`ProviderChain`] falls through them on rate limits and outages, cools
//! failing ones down and streams text as it is generated.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::chain::ProviderChain;
pub use application::cooldown::Cooldowns;
pub use domain::auth::AuthError;
pub use domain::error::ProviderError;
pub use domain::message::{Message, Role, ToolCall, ToolSpec};
pub use domain::provider::{Completion, CompletionRequest, KeyLookup, OnDelta, Provider, Usage};
pub use domain::tokens::{estimate_messages, estimate_text};
pub use infrastructure::chatgpt::codex_import::{codex_auth_path, import_codex};
pub use infrastructure::chatgpt::device::{DEVICE_CODE_LIFETIME, DeviceLogin, DevicePoll};
pub use infrastructure::chatgpt::oauth::{BrowserLogin, CALLBACK_PORT, ChatgptOAuth};
pub use infrastructure::chatgpt::provider::ChatgptProvider;
pub use infrastructure::chatgpt::session::ChatgptSession;
pub use infrastructure::factory::{LiveChain, ProviderFactory};
pub use infrastructure::http::HttpProvider;
pub use infrastructure::wire::INVALID_JSON;
