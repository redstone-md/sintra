//! A running browser: launched with Sintra's profile, or an existing one
//! attached over its DevTools address.

use crate::domain::error::BrowserError;
use crate::domain::settings::BrowserSettings;
use crate::infrastructure::profile::ensure_private_dir;
use chromiumoxide::cdp::browser_protocol::target::{EventTargetCreated, TargetId};
use chromiumoxide::handler::HandlerConfig;
use chromiumoxide::handler::viewport::Viewport;
use chromiumoxide::listeners::EventStream;
use chromiumoxide::{Browser, BrowserConfig as LaunchConfig, Page};
use futures_util::StreamExt;
use std::time::Duration;
use tokio::task::JoinHandle;

/// Window and viewport size in CSS pixels; large enough for most boards.
pub const VIEWPORT: (u32, u32) = (1280, 800);
/// How long Chrome may take to start.
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a launched browser may take to quit before it is killed.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// The browser and the task that pumps its protocol messages.
pub struct Session {
    browser: Browser,
    pump: JoinHandle<()>,
    launched: bool,
}

impl Session {
    /// Launches Chrome, or attaches when `cdp_url` is set.
    pub async fn start(settings: &BrowserSettings) -> Result<Self, BrowserError> {
        let failed = |e: chromiumoxide::error::CdpError| BrowserError::Launch(e.to_string());
        let config = &settings.config;
        let (browser, mut handler, launched) = match &config.cdp_url {
            Some(url) => {
                // The attached browser keeps its own window size and checks
                // certificates as it always does.
                let handler = HandlerConfig {
                    ignore_https_errors: false,
                    viewport: None,
                    ..HandlerConfig::default()
                };
                let (browser, events) = Browser::connect_with_config(url.clone(), handler)
                    .await
                    .map_err(failed)?;
                (browser, events, false)
            }
            None => {
                let (browser, events) = Browser::launch(launch_config(settings)?)
                    .await
                    .map_err(failed)?;
                (browser, events, true)
            }
        };
        let pump = tokio::spawn(async move {
            while let Some(event) = handler.next().await {
                if let Err(error) = event {
                    tracing::debug!(%error, "browser protocol message failed");
                }
            }
        });
        tracing::info!(launched, headless = config.headless, "browser started");
        Ok(Self {
            browser,
            pump,
            launched,
        })
    }

    /// Whether the connection to the browser is still up.
    pub fn alive(&self) -> bool {
        !self.pump.is_finished()
    }

    /// A new blank tab.
    pub async fn new_page(&self) -> Result<Page, BrowserError> {
        self.browser
            .new_page("about:blank")
            .await
            .map_err(|e| BrowserError::Page(e.to_string()))
    }

    /// The tab of a target the browser reported.
    pub async fn page(&self, target: TargetId) -> Result<Page, BrowserError> {
        self.browser
            .get_page(target)
            .await
            .map_err(|e| BrowserError::Page(e.to_string()))
    }

    /// Tabs and windows the pages open themselves, such as popups.
    pub async fn new_targets(&self) -> Result<EventStream<EventTargetCreated>, BrowserError> {
        self.browser
            .event_listener::<EventTargetCreated>()
            .await
            .map_err(|e| BrowserError::Page(e.to_string()))
    }

    /// Quits a launched browser; an attached one is left running.
    pub async fn shutdown(mut self) {
        if self.launched {
            let _ = tokio::time::timeout(CLOSE_TIMEOUT, self.browser.close()).await;
            if tokio::time::timeout(CLOSE_TIMEOUT, self.browser.wait())
                .await
                .is_err()
            {
                let _ = self.browser.kill().await;
            }
        }
        self.pump.abort();
        tracing::info!("browser stopped");
    }
}

/// Whether a browser executable is found on this machine. The detector can
/// return a bare install directory, which does not launch, so only a file
/// counts.
pub fn browser_installed() -> bool {
    chromiumoxide::detection::default_executable(Default::default())
        .is_ok_and(|path| path.is_file())
}

/// Chrome's command line: Sintra's profile, the configured window and
/// sandbox, certificate errors respected. The browser keeps its own user
/// agent and reports itself as automated, as `chromiumoxide` launches it.
fn launch_config(settings: &BrowserSettings) -> Result<LaunchConfig, BrowserError> {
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
    builder.build().map_err(|e| {
        BrowserError::Launch(format!("{e}; install chromium or set [browser] executable"))
    })
}
