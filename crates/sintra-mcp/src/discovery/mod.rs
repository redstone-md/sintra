//! Tool discovery: hidden tools stay out of the prompt until `tools.search`
//! finds them, then stay offered for a number of turns.

pub mod index;
pub mod promotions;
pub mod search;

pub use index::{IndexedTool, ToolIndex};
pub use promotions::Promotions;
pub use search::ToolSearch;
