//! The web group: `web.search`, `web.fetch` and `http.request`, and the
//! guarded client watches read through.

mod extract;
mod fetch_tool;
mod fetcher;
mod guard;
mod request_tool;
mod resolver;
mod search;
mod search_tool;

pub(crate) use extract::{readable_html, squeeze};
pub(crate) use fetch_tool::WebFetch;
pub(crate) use fetcher::{Fetcher, Kind, Page, Request};
pub(crate) use guard::check_url;
pub(crate) use request_tool::HttpRequest;
pub(crate) use resolver::vet;
pub(crate) use search_tool::WebSearch;
