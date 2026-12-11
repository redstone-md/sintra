//! Chrome's command line.

use crate::domain::error::BrowserError;
use crate::domain::settings::{BrowserSettings, VIEWPORT};
use crate::infrastructure::profile::ensure_private_dir;
use chromiumoxide::BrowserConfig as LaunchConfig;
use chromiumoxide::handler::viewport::Viewport;
use std::time::Duration;

/// How long Chrome may take to start.
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(30);

/// Whether Chrome or Chromium is found on this machine. The detector can
/// return a bare install directory, which does not launch, so only a file
/// counts.
pub fn installed() -> bool {
    chromiumoxide::detection::default_executable(Default::default())
        .is_ok_and(|path| path.is_file())
}

/// Sintra's profile, the configured window and sandbox, certificate errors
/// respected. The browser keeps its own user agent and reports itself as
/// automated, as `chromiumoxide` launches it.
pub fn config(settings: &BrowserSettings) -> Result<LaunchConfig, BrowserError> {
    ensure_private_dir(&settings.profile_dir)?;
    let config = &settings.config;
    let (width, height) = VIEWPORT;
    let mut builder = LaunchConfig::builder()
        .user_data_dir(&settings.profile_dir)
        .respect_https_errors()
        .window_size(width, height)
        .launch_timeout(LAUNCH_TIMEOUT);
    if let Some(executable) = &config.executable {
        builder = builder.chrome_executable(executable);
    }
    if config.headless {
        builder = builder.new_headless_mode().viewport(Viewport {
            width,
            height,
            device_scale_factor: Some(1.0),
            ..Viewport::default()
        });
    } else {
        builder = builder.with_head().viewport(None);
        if let Some(display) = &config.display {
            builder = builder.env("DISPLAY", display);
        }
    }
    if !config.sandbox {
        builder = builder.no_sandbox();
    }
    builder.build().map_err(|error| {
        tracing::debug!(%error, "no Chrome to launch");
        BrowserError::NotInstalled {
            program: "Chrome or Chromium".into(),
            hint: "install it (on Debian: sudo apt install chromium) or set [browser] executable"
                .into(),
        }
    })
}
