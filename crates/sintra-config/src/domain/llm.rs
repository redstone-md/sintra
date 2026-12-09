//! LLM provider settings.

use serde::Deserialize;

/// Wire protocol of a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderKind {
    /// Any `/v1/chat/completions` endpoint: NVIDIA NIM, Groq, Gemini, OpenRouter,
    /// Ollama, llama.cpp, vLLM.
    OpenaiCompatible,
    /// Anthropic Messages API.
    Anthropic,
}

/// One provider in the fallback chain.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ProviderConfig {
    /// Short name for logs.
    pub name: String,
    /// Wire protocol.
    pub kind: ProviderKind,
    /// API base URL, such as `https://integrate.api.nvidia.com/v1`.
    pub base_url: String,
    /// Model id at that provider.
    pub model: String,
    /// Name of the environment variable that holds the key. Keys never go in the file.
    pub api_key_env: Option<String>,
}

/// The `[llm]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LlmConfig {
    /// Providers in preference order.
    pub providers: Vec<ProviderConfig>,
}
