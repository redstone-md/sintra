//! HTTP adapters: OpenAI-compatible and Anthropic Messages endpoints, and a
//! ChatGPT account through the Codex backend.

mod anthropic;
mod anthropic_stream;
pub mod chatgpt;
pub mod factory;
pub mod http;
mod openai;
mod openai_stream;
mod stream;
pub mod wire;

#[cfg(test)]
mod stream_tests;
