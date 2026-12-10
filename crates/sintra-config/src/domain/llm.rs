//! LLM provider settings.

use crate::domain::secret::SecretName;
use serde::{Deserialize, Serialize};

/// Wire protocol of a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderKind {
    /// Any `/v1/chat/completions` endpoint: NVIDIA NIM, Groq, Gemini, OpenRouter,
    /// Ollama, llama.cpp, vLLM.
    OpenaiCompatible,
    /// Anthropic Messages API.
    Anthropic,
    /// A ChatGPT Plus or Pro subscription through the Codex backend (Responses
    /// API). Signed in with `sintra auth login chatgpt`, not with a key.
    Chatgpt,
}

impl ProviderKind {
    /// The only base URL a [`ProviderKind::Chatgpt`] provider may use: the
    /// account's tokens must never go anywhere else.
    pub const CHATGPT_BASE_URL: &str = "https://chatgpt.com/backend-api/codex";
}

/// One provider in the fallback chain.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderConfig {
    /// Short name for logs.
    pub name: String,
    /// Catalogue preset the provider was created from, such as `groq`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// Wire protocol.
    pub kind: ProviderKind,
    /// API base URL, such as `https://integrate.api.nvidia.com/v1`.
    pub base_url: String,
    /// Model id at that provider.
    pub model: String,
    /// Name of the key, looked up in the environment and then in the secrets
    /// file. Keys never go in `sintra.toml`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,
    /// The model's context window in tokens, when models.dev does not know
    /// it or is wrong for this endpoint, such as a local server started
    /// with a smaller window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<usize>,
}

impl ProviderConfig {
    /// Allowed `context_window`.
    pub const CONTEXT_WINDOW: std::ops::RangeInclusive<usize> = 1_024..=10_000_000;

    /// Checks that the required fields are filled in.
    pub fn validate(&self) -> Result<(), String> {
        let label = if self.name.trim().is_empty() {
            "an llm provider"
        } else {
            self.name.as_str()
        };
        for (field, value) in [
            ("name", &self.name),
            ("base_url", &self.base_url),
            ("model", &self.model),
        ] {
            if value.trim().is_empty() {
                return Err(format!("{label}: {field} is empty"));
            }
        }
        if !self.base_url.starts_with("https://") && !self.base_url.starts_with("http://") {
            return Err(format!(
                "{label}: base_url must start with http:// or https://"
            ));
        }
        if self
            .api_key_env
            .as_deref()
            .is_some_and(|v| v.trim().is_empty())
        {
            return Err(format!(
                "{label}: api_key_env is empty; remove it for keyless endpoints"
            ));
        }
        if self
            .context_window
            .is_some_and(|tokens| !Self::CONTEXT_WINDOW.contains(&tokens))
        {
            return Err(format!(
                "{label}: context_window must be between {} and {}",
                Self::CONTEXT_WINDOW.start(),
                Self::CONTEXT_WINDOW.end()
            ));
        }
        if self.kind == ProviderKind::Chatgpt {
            return self.validate_chatgpt(label);
        }
        if let Some(name) = &self.api_key_env
            && !SecretName::is_provider_key(name)
        {
            return Err(format!(
                "{label}: api_key_env must be a variable name like GROQ_API_KEY, \
                 not SINTRA_* or a channel bot token"
            ));
        }
        Ok(())
    }

    fn validate_chatgpt(&self, label: &str) -> Result<(), String> {
        if self.api_key_env.is_some() {
            return Err(format!(
                "{label}: a chatgpt provider uses the signed-in account; remove api_key_env"
            ));
        }
        if self.base_url.trim_end_matches('/') != ProviderKind::CHATGPT_BASE_URL {
            return Err(format!(
                "{label}: a chatgpt provider must use base_url {}",
                ProviderKind::CHATGPT_BASE_URL
            ));
        }
        Ok(())
    }
}

/// The `[llm]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LlmConfig {
    /// Providers in preference order.
    pub providers: Vec<ProviderConfig>,
}
