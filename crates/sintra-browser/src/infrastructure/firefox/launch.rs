//! Starts geckodriver and, through it, Firefox with Sintra's profile.
//! geckodriver launches Firefox with its Remote Agent on, so the browser
//! reports itself as automated (`navigator.webdriver` is true); nothing here
//! changes that.

use crate::domain::error::BrowserError;
use crate::domain::settings::BrowserSettings;
use crate::infrastructure::profile::ensure_private_dir;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use thirtyfour::common::capabilities::desiredcapabilities::{
    BrowserCapabilitiesHelper, CapabilitiesHelper,
};
use thirtyfour::{DesiredCapabilities, WebDriver};
use tokio::process::{Child, Command};

/// Firefox executables looked for on `PATH`, Debian's ESR first.
const FIREFOX_NAMES: [&str; 2] = ["firefox-esr", "firefox"];
/// How long geckodriver and Firefox may take to start.
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(60);
/// Environment that turns Firefox's sandboxes off when `sandbox = false`.
const NO_SANDBOX_ENV: [&str; 4] = [
    "MOZ_DISABLE_CONTENT_SANDBOX",
    "MOZ_DISABLE_GMP_SANDBOX",
    "MOZ_DISABLE_RDD_SANDBOX",
    "MOZ_DISABLE_SOCKET_PROCESS_SANDBOX",
];

/// Whether Firefox and geckodriver are both found.
pub fn installed(executable: Option<&PathBuf>) -> bool {
    firefox_binary(executable).is_ok() && geckodriver().is_ok()
}

/// A WebDriver session with BiDi on, and the geckodriver process behind it.
pub async fn start(settings: &BrowserSettings) -> Result<(WebDriver, Child), BrowserError> {
    let config = &settings.config;
    let binary = firefox_binary(config.executable.as_ref())?;
    let driver = geckodriver()?;
    ensure_private_dir(&settings.profile_dir)?;
    let port = free_port()?;
    let websocket = free_port()?;
    let failed = |e: std::io::Error| BrowserError::Launch(format!("geckodriver: {e}"));
    // Firefox inherits geckodriver's environment: the display of a headed
    // browser and the switches that turn its sandboxes off.
    let mut command = Command::new(driver);
    if !config.headless
        && let Some(display) = &config.display
    {
        command.env("DISPLAY", display);
    }
    if !config.sandbox {
        for name in NO_SANDBOX_ENV {
            command.env(name, "1");
        }
    }
    let mut child = command
        .args(["--port", &port.to_string()])
        .args(["--websocket-port", &websocket.to_string()])
        .args(["--log", "error"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(failed)?;
    let capabilities = capabilities(settings, &binary)?;
    let server = format!("http://127.0.0.1:{port}");
    let session = tokio::time::timeout(LAUNCH_TIMEOUT, async {
        // geckodriver listens a moment after it starts.
        loop {
            match WebDriver::new(&server, capabilities.clone()).await {
                Ok(driver) => return Ok(driver),
                Err(error) if is_not_listening(&error) => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(error) => return Err(BrowserError::Launch(error.to_string())),
            }
        }
    })
    .await;
    match session {
        Ok(Ok(driver)) => Ok((driver, child)),
        Ok(Err(error)) => {
            let _ = child.kill().await;
            Err(error)
        }
        Err(_) => {
            let _ = child.kill().await;
            Err(BrowserError::Launch("Firefox did not start in time".into()))
        }
    }
}

/// Firefox's options: Sintra's profile used in place and the window.
/// Certificate errors are respected.
fn capabilities(
    settings: &BrowserSettings,
    binary: &std::path::Path,
) -> Result<thirtyfour::FirefoxCapabilities, BrowserError> {
    let failed = |e: thirtyfour::error::WebDriverError| BrowserError::Launch(e.to_string());
    let mut caps = DesiredCapabilities::firefox();
    let mut args = vec![
        "-profile".to_owned(),
        settings.profile_dir.display().to_string(),
    ];
    if settings.config.headless {
        args.push("-headless".into());
    }
    caps.set_browser_option("binary", binary.display().to_string())
        .map_err(failed)?;
    caps.set_browser_option("args", args).map_err(failed)?;
    caps.enable_bidi().map_err(failed)?;
    Ok(caps)
}

fn is_not_listening(error: &thirtyfour::error::WebDriverError) -> bool {
    let text = error.to_string().to_lowercase();
    text.contains("connect") || text.contains("refused")
}

fn firefox_binary(executable: Option<&PathBuf>) -> Result<PathBuf, BrowserError> {
    if let Some(path) = executable {
        return Ok(path.clone());
    }
    FIREFOX_NAMES
        .iter()
        .find_map(|name| which::which(name).ok())
        .ok_or_else(|| BrowserError::NotInstalled {
            program: "Firefox".into(),
            hint: "install it (on Debian 13: sudo apt install firefox-esr) or set [browser] executable"
                .into(),
        })
}

fn geckodriver() -> Result<PathBuf, BrowserError> {
    which::which("geckodriver").map_err(|_| BrowserError::NotInstalled {
        program: "geckodriver".into(),
        hint: "it drives Firefox and Debian 13 does not package it: put the release from \
            github.com/mozilla/geckodriver/releases in /usr/local/bin, or run \
            cargo install geckodriver --root /usr/local"
            .into(),
    })
}

/// A port nothing listens on now; geckodriver binds it a moment later.
fn free_port() -> Result<u16, BrowserError> {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|e| BrowserError::Launch(format!("no free local port: {e}")))
}
