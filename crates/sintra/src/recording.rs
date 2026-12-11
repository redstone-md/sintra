//! Wires recordings: the folder and limits from `[recording]`, and closing
//! recordings the last run left open.

use sintra_config::Config;
use sintra_recording::{LibrarySettings, RecordingLibrary, RecordingLimits};
use std::path::Path;
use std::time::Duration;

/// The recordings library, or `None` when `[recording] enabled` is off.
/// Recordings a crash left open are closed and old ones pruned here.
pub fn library(config: &Config, config_path: &Path) -> Option<RecordingLibrary> {
    let section = &config.recording;
    if !section.enabled {
        return None;
    }
    let days = u64::from(section.keep_days);
    let limits = RecordingLimits {
        max_duration: Duration::from_secs(u64::from(section.max_minutes) * 60),
        keep_for: (days > 0).then(|| Duration::from_secs(days * 86_400)),
        max_total_bytes: section.max_total_mb * 1024 * 1024,
    };
    let library = RecordingLibrary::new(LibrarySettings {
        dir: section.path(config_path),
        limits,
    });
    let closed = library.recover();
    let pruned = library.prune();
    tracing::info!(dir = %library.dir().display(), closed, pruned, "recordings");
    Some(library)
}
