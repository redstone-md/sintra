//! Wires the services into a running server.

use crate::application::auth::TokenAuth;
use crate::application::browser::BrowserAdminService;
use crate::application::catalog::CatalogService;
use crate::application::chat::ChatService;
use crate::application::chatgpt_auth::ChatgptAuthService;
use crate::application::config::ConfigService;
use crate::application::mcp::McpService;
use crate::application::memory::MemoryAdminService;
use crate::application::metrics::MetricsService;
use crate::application::parse::ParseService;
use crate::application::provider_test::ProviderTestService;
use crate::application::recognition::RecognitionService;
use crate::application::recordings::RecordingService;
use crate::application::schedule::ScheduleService;
use crate::application::secrets::SecretService;
use crate::application::skills::SkillService;
use crate::application::sounds::SoundService;
use crate::application::status::StatusService;
use crate::application::users::UsersService;
use crate::application::voices::VoiceService;
use crate::application::watch::WatchService;
use crate::presentation::http::router;
use axum::Router;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

/// The use cases the HTTP layer calls.
pub struct GatewayServices {
    /// Bearer-token check.
    pub auth: TokenAuth,
    /// `/status`.
    pub status: StatusService,
    /// `/config`.
    pub config: ConfigService,
    /// `/secrets`.
    pub secrets: SecretService,
    /// `/catalog`.
    pub catalog: CatalogService,
    /// `/chat`.
    pub chat: ChatService,
    /// `/auth/chatgpt`.
    pub chatgpt: ChatgptAuthService,
    /// `/providers/test`.
    pub provider_test: ProviderTestService,
    /// `/parse`.
    pub parse: ParseService,
    /// `/speech/voices`.
    pub voices: VoiceService,
    /// `/speech/recognition`.
    pub recognition: RecognitionService,
    /// `/schedule`.
    pub schedule: ScheduleService,
    /// `/watches`.
    pub watches: WatchService,
    /// `/memory`.
    pub memory: MemoryAdminService,
    /// `/mcp`.
    pub mcp: McpService,
    /// `/skills`.
    pub skills: SkillService,
    /// `/users`.
    pub users: UsersService,
    /// `/sounds`.
    pub sounds: SoundService,
    /// `/recordings`.
    pub recordings: RecordingService,
    /// `/browser`.
    pub browser: BrowserAdminService,
    /// `/metrics`.
    pub metrics: MetricsService,
}

/// The HTTP gateway.
pub struct Gateway {
    services: Arc<GatewayServices>,
    web_dir: Option<PathBuf>,
}

impl Gateway {
    /// Creates the gateway; `web_dir` holds the built dashboard, if any.
    pub fn new(services: GatewayServices, web_dir: Option<PathBuf>) -> Self {
        Self {
            services: Arc::new(services),
            web_dir,
        }
    }

    /// The axum application.
    pub fn router(&self) -> Router {
        router::build(self.services.clone(), self.web_dir.as_deref())
    }

    /// Serves on `listener` until Ctrl-C.
    pub async fn serve(self, listener: TcpListener) -> std::io::Result<()> {
        axum::serve(listener, self.router())
            .with_graceful_shutdown(shutdown_signal())
            .await
    }
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "cannot listen for Ctrl-C");
        std::future::pending::<()>().await;
    }
}
