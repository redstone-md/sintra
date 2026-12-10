//! The web group: `web.search` and `web.fetch`.

mod extract;
mod fetch_tool;
mod fetcher;
mod guard;
mod resolver;
mod search;
mod search_tool;

pub(crate) use fetch_tool::WebFetch;
pub(crate) use search_tool::WebSearch;
