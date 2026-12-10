//! Servers on your own machine or LAN; they need no key.

use super::preset::ProviderPreset;
use sintra_config::ProviderKind;

/// Ollama (local).
pub(super) const OLLAMA: ProviderPreset = ProviderPreset {
    id: "ollama",
    name: "Ollama (local)",
    kind: ProviderKind::OpenaiCompatible,
    base_url: "http://127.0.0.1:11434/v1",
    api_key_env: None,
    models_dev: None,
    free_tier: false,
    local: true,
    signup_url: None,
    default_model: None,
};

/// LM Studio (local).
pub(super) const LMSTUDIO: ProviderPreset = ProviderPreset {
    id: "lmstudio",
    name: "LM Studio (local)",
    kind: ProviderKind::OpenaiCompatible,
    base_url: "http://127.0.0.1:1234/v1",
    api_key_env: None,
    models_dev: Some("lmstudio"),
    free_tier: false,
    local: true,
    signup_url: None,
    default_model: Some("openai/gpt-oss-20b"),
};

/// llama.cpp server (local).
pub(super) const LLAMACPP: ProviderPreset = ProviderPreset {
    id: "llamacpp",
    name: "llama.cpp server (local)",
    kind: ProviderKind::OpenaiCompatible,
    base_url: "http://127.0.0.1:8080/v1",
    api_key_env: None,
    models_dev: None,
    free_tier: false,
    local: true,
    signup_url: None,
    default_model: None,
};

/// vLLM (local).
pub(super) const VLLM: ProviderPreset = ProviderPreset {
    id: "vllm",
    name: "vLLM (local)",
    kind: ProviderKind::OpenaiCompatible,
    base_url: "http://127.0.0.1:8000/v1",
    api_key_env: None,
    models_dev: None,
    free_tier: false,
    local: true,
    signup_url: None,
    default_model: None,
};
