//! A ChatGPT Plus or Pro subscription as an LLM provider, through the backend
//! the Codex CLI uses: OAuth sign-in (browser or device code), token storage
//! and refresh, and the Responses API.

pub mod codex_import;
pub mod device;
mod jwt;
pub mod oauth;
pub mod provider;
mod responses;
mod responses_stream;
pub mod session;

/// Now, in Unix seconds.
pub(crate) fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
