//! The web group: `web.search`, `web.fetch` and `http.request`, and the
//! guarded client watches and soundpad downloads go through.

mod download;
mod extract;
mod fetch_tool;
mod fetcher;
mod guard;
mod request_tool;
mod resolver;
mod search;
mod search_tool;

pub use download::guarded_downloader;
pub(crate) use extract::{readable_html, squeeze};
pub(crate) use fetch_tool::WebFetch;
pub(crate) use fetcher::{Fetcher, Kind, Page, Request};
pub(crate) use guard::check_url;
pub(crate) use request_tool::HttpRequest;
pub(crate) use resolver::vet;
pub(crate) use search_tool::WebSearch;
