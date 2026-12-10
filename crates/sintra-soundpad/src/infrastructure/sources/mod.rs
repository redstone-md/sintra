//! Internet sources of sounds and the yt-dlp clipper for video links.

mod freesound;
mod myinstants;
mod ytdlp;

pub use freesound::Freesound;
pub use myinstants::MyInstants;
pub use ytdlp::YtDlpClipper;

use std::time::Duration;

/// Largest search page or API answer read.
pub(crate) const PAGE_BYTES: usize = 1_500_000;
/// Time limit of one search.
pub(crate) const SEARCH_TIMEOUT: Duration = Duration::from_secs(12);
