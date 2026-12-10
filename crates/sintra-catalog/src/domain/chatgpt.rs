//! The ChatGPT (Codex) account preset and its models.
//!
//! The Codex backend's own model list (`GET /backend-api/codex/models`) is
//! filtered by the Codex CLI version making the request, so Sintra ships the
//! list instead: the models `codex-rs/models-manager/models.json` in
//! openai/codex marks visible, December 2026, in the order Codex shows them.

use super::model::ModelInfo;
use super::preset::ProviderPreset;
use sintra_config::ProviderKind;

/// Sign in with a ChatGPT Plus or Pro account instead of an API key.
pub(super) const PRESET: ProviderPreset = ProviderPreset {
    id: "chatgpt",
    name: "ChatGPT (Codex) account",
    kind: ProviderKind::Chatgpt,
    base_url: ProviderKind::CHATGPT_BASE_URL,
    api_key_env: None,
    models_dev: None,
    free_tier: false,
    local: false,
    signup_url: Some("https://chatgpt.com/codex"),
    default_model: Some("gpt-6.2-sol"),
};

/// Id, display name and context window in tokens.
const MODELS: &[(&str, &str, u64)] = &[
    ("gpt-6.2-sol", "GPT-6.2-Sol", 500_000),
    ("gpt-6.2-astra", "GPT-6.2-Astra", 272_000),
    ("gpt-6.1-terra", "GPT-6.1 Terra", 500_000),
    ("gpt-6.1-sol", "GPT-6.1-Sol", 500_000),
    ("gpt-6-astra", "GPT-6-Astra", 272_000),
    ("gpt-6-sol", "GPT-6-Sol", 272_000),
    ("gpt-6-luna", "GPT-6-Luna", 272_000),
    ("gpt-5.6-sol", "GPT-5.6-Sol", 272_000),
    ("gpt-5.6-terra", "GPT-5.6-Terra", 272_000),
    ("gpt-5.6-luna", "GPT-5.6-Luna", 272_000),
    ("gpt-5.5", "GPT-5.5", 272_000),
];

/// The models a ChatGPT account can use through the Codex backend. All of
/// them reason, call tools and read images; usage counts against the plan,
/// so no per-token price is given.
pub fn chatgpt_models() -> Vec<ModelInfo> {
    MODELS
        .iter()
        .map(|&(id, name, context)| ModelInfo {
            id: id.into(),
            name: name.into(),
            family: Some("gpt".into()),
            tool_call: true,
            reasoning: true,
            attachment: false,
            input: vec!["text".into(), "image".into()],
            output: vec!["text".into()],
            context: Some(context),
            output_limit: None,
            cost_input: None,
            cost_output: None,
            free: false,
            open_weights: false,
            status: None,
            knowledge: None,
            release_date: None,
        })
        .collect()
}
