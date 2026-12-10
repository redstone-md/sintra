//! Music sources: radio-browser.info over HTTPS and yt-dlp as a subprocess,
//! and the Spotify page reader for links.

pub mod radio;
pub mod spotify;
pub mod ytdlp;

pub use radio::RadioBrowser;
pub use spotify::SpotifyPages;
pub use ytdlp::YtDlp;
