//! HTTP adapters: OpenAI-compatible and Anthropic Messages endpoints.

mod anthropic;
mod anthropic_stream;
pub mod factory;
pub mod http;
mod openai;
mod openai_stream;
mod stream;
pub mod wire;

#[cfg(test)]
mod stream_tests;
