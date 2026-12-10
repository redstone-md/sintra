//! Tool-call markup that models write in their own tokens. Some
//! OpenAI-compatible servers fail to parse it and return it as text, which
//! must then never reach a chat or a speech synthesizer.

pub mod scan;
pub mod syntax;
