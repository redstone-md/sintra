//! Music sources: radio-browser.info over HTTPS and yt-dlp as a subprocess.

pub mod radio;
pub mod ytdlp;

pub use radio::RadioBrowser;
pub use ytdlp::YtDlp;
