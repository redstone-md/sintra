//! Reuses a sign-in of the official Codex CLI (`~/.codex/auth.json`).

use crate::domain::auth::AuthError;
use crate::infrastructure::chatgpt::jwt::Claims;
use crate::infrastructure::chatgpt::unix_now;
use serde::Deserialize;
use sintra_config::ChatgptTokens;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct CodexAuthFile {
    tokens: Option<CodexTokens>,
}

/// The `tokens` object; the ID token is stored as the raw JWT.
#[derive(Deserialize)]
struct CodexTokens {
    #[serde(default)]
    id_token: Option<String>,
    access_token: String,
    refresh_token: String,
    #[serde(default)]
    account_id: Option<String>,
}

/// `$CODEX_HOME/auth.json`, or `~/.codex/auth.json`.
pub fn codex_auth_path() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("CODEX_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(home).join("auth.json"));
    }
    std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(|home| PathBuf::from(home).join(".codex").join("auth.json"))
}

/// Reads the Codex CLI's ChatGPT tokens. A Codex CLI that keeps them in the
/// system keyring has none in the file.
pub fn import_codex(path: &Path) -> Result<ChatgptTokens, AuthError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| AuthError::Storage(format!("cannot read {}: {e}", path.display())))?;
    // The parser's message could quote a token, so only the position is kept.
    let file: CodexAuthFile = serde_json::from_str(&text).map_err(|e| {
        AuthError::Storage(format!(
            "{}: invalid JSON at line {} column {}",
            path.display(),
            e.line(),
            e.column()
        ))
    })?;
    let tokens = file.tokens.ok_or(AuthError::NotSignedIn)?;
    let id = tokens
        .id_token
        .as_deref()
        .map(Claims::read)
        .unwrap_or_default();
    let access = Claims::read(&tokens.access_token);
    let claims = id.or(access.clone());
    Ok(ChatgptTokens {
        // Unknown expiry counts as expired, so the first use refreshes.
        expires_at: access.expires_at.unwrap_or_else(unix_now),
        account_id: tokens
            .account_id
            .or(claims.account_id)
            .ok_or(AuthError::NoAccount)?,
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        email: claims.email,
        plan: claims.plan,
    })
}
