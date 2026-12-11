//! Fixture shared by the HTTP tests.

mod api;
mod chat;
mod chatgpt;
mod extensions;
mod memory;
mod metrics;
mod recordings;
mod sounds;
mod users;
mod voices;

use crate::{
    BrowserAdminService, CatalogService, ChatService, ChatgptAuthService, ConfigService, EngineCli,
    Gateway, GatewayServices, GatewayToken, McpService, MemoryAdminService, ParseService,
    ProviderTestService, RecognitionService, RecordingService, ScheduleService, SecretService,
    SkillService, SoundService, StatusService, TokenAuth, UsersService, VoiceService, WatchService,
};
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::Value;
use sintra_agent::{Agent, AgentOptions, SessionStore, SqliteHistory};
use sintra_catalog::{CatalogError, ModelCatalog, ModelSource, ProviderModels};
use sintra_config::{ChatgptAuthStore, ConfigStore, SecretStore};
use sintra_host::{ChannelDelivery, CommandService};
use sintra_identity::{Acl, AclPolicy, AclStore, Directory, ToolGate, UnknownAccounts};
use sintra_llm::{ChatgptOAuth, ChatgptSession, LiveChain, ProviderFactory};
use sintra_memory::{InMemoryStore, MemoryService};
use sintra_scheduler::{
    MemoryJobs, MemoryWatches, Scheduler, SchedulerSettings, WatchSettings, Watcher,
};
use sintra_tools::{PageReader, ToolRegistry, register_builtin};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tower::ServiceExt;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
pub(super) const EXAMPLE: &str = include_str!("../../../../../../configs/sintra.example.toml");

struct Offline;

#[async_trait::async_trait]
impl ModelSource for Offline {
    async fn fetch(&self, _: &[&str]) -> Result<ProviderModels, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }
}

/// A gateway over a copy of the example config in a temporary directory.
pub(super) struct Fixture {
    pub(super) dir: TempDir,
    gateway: Gateway,
    /// The metrics store the gateway reads.
    pub(super) metrics: Arc<sintra_metrics::Registry>,
}

impl Fixture {
    pub(super) fn new() -> Self {
        Self::with_config(EXAMPLE)
    }

    pub(super) fn with_config(text: &str) -> Self {
        // reqwest is built without a crypto provider; the binary installs ring.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sintra.toml");
        std::fs::write(&path, text).unwrap();
        let store = Arc::new(ConfigStore::load(&path).unwrap());
        let secrets = Arc::new(SecretStore::load(&SecretStore::beside(&path)).unwrap());
        let catalog = ModelCatalog::new(Box::new(Offline), Duration::ZERO);
        let chatgpt = Arc::new(ChatgptSession::new(
            ChatgptAuthStore::beside(&path),
            ChatgptOAuth::new().unwrap(),
        ));
        let chain = Arc::new(LiveChain::new(
            store.clone(),
            ProviderFactory::new(secrets.clone(), chatgpt.clone()).unwrap(),
        ));
        let mcp = sintra_mcp::McpManager::new(store.clone(), secrets.clone()).unwrap();
        let skills = Arc::new(sintra_skills::SkillCatalog::new(
            Some(dir.path().join("workspace")),
            Some(dir.path().join("skills")),
        ));
        let installer = sintra_skills::SkillInstaller::new(
            skills.clone(),
            Arc::new(sintra_skills::GitHubFetcher::new(None).unwrap()),
        );
        let db = SqliteHistory::open(&dir.path().join("sintra.db"), 4, 40).unwrap();
        let active = Arc::new(sintra_skills::ActiveSkills::new(Arc::new(db.state())));
        let owner = "[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";
        let mut tools = ToolRegistry::new(ToolGate::new(AclPolicy::from_toml(owner).unwrap()));
        register_builtin(&mut tools);
        let agent = Agent::new(Arc::new(tools), AgentOptions::default());
        // The dashboard acts as this owner, with the same memory.
        let directory = Acl::from_toml("[[people]]\nid = \"alex\"\nroles = [\"owner\"]\n")
            .unwrap()
            .directory;
        let gate = ToolGate::new(AclPolicy::from_toml(owner).unwrap());
        let users = UsersService::new(
            AclStore::new(dir.path().join("acl.toml"), directory.clone(), gate.clone()),
            gate,
            Arc::new(UnknownAccounts::new()),
            vec![crate::CapabilityDto {
                name: "time.now".into(),
                capability: "time.now".into(),
            }],
        );
        let memory = Arc::new(MemoryService::new(
            Arc::new(InMemoryStore::new()),
            store.clone(),
        ));
        let metrics = sintra_metrics::Registry::new(24);
        let services = GatewayServices {
            auth: TokenAuth::new(GatewayToken::new(TOKEN).unwrap()),
            status: StatusService::new(
                "0.0.0-test",
                store.clone(),
                Instant::now(),
                Arc::new(sintra_host::ChannelStatusBoard::new()),
            )
            .with_mcp(mcp.clone()),
            config: ConfigService::new(store.clone(), secrets.clone()),
            secrets: SecretService::new(secrets.clone()),
            catalog: CatalogService::new(Arc::new(catalog)),
            chat: ChatService::new(
                Arc::new(
                    CommandService::new(
                        agent,
                        chain.clone(),
                        Arc::new(SessionStore::new(4, 40)),
                        ToolGate::new(AclPolicy::from_toml(owner).unwrap()),
                    )
                    .with_memory(memory.clone()),
                ),
                directory.clone(),
            ),
            chatgpt: ChatgptAuthService::new(chatgpt),
            provider_test: ProviderTestService::new(chain),
            parse: ParseService::new(store.clone(), ParseService::DEFAULT_MAX_CHARS),
            voices: VoiceService::new(store.clone(), EngineCli::new("/nonexistent".into(), path)),
            recognition: RecognitionService::new(store.clone(), secrets.clone()),
            schedule: ScheduleService::new(Arc::new(Scheduler::new(
                Arc::new(MemoryJobs::default()),
                Arc::new(ChannelDelivery::new(Arc::default())),
                ToolGate::new(AclPolicy::from_toml(owner).unwrap()),
                Directory::new(),
                SchedulerSettings::default(),
            ))),
            watches: WatchService::new(Arc::new(Watcher::new(
                Arc::new(MemoryWatches::default()),
                Arc::new(PageReader::new(store.clone()).unwrap()),
                Directory::new(),
                WatchSettings::default(),
            ))),
            memory: MemoryAdminService::new(memory, directory),
            mcp: McpService::new(store, mcp, secrets.clone()),
            skills: SkillService::new(skills, installer, active),
            sounds: SoundService::new(sound_fetcher(dir.path()), secrets),
            recordings: RecordingService::new(Some(recordings::library(dir.path())), None),
            browser: BrowserAdminService::new(None),
            metrics: crate::MetricsService::new(metrics.clone(), sintra_metrics::Hub::new(), true),
            users,
        };
        Self {
            dir,
            gateway: Gateway::new(services, None),
            metrics,
        }
    }

    pub(super) fn router(&self) -> axum::Router {
        self.gateway.router()
    }

    pub(super) async fn call(
        &self,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
            .header(header::CONTENT_TYPE, "application/json");
        let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
        let response = self
            .gateway
            .router()
            .oneshot(builder.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}

/// A soundpad in `dir/sounds` with no internet sources.
fn sound_fetcher(dir: &std::path::Path) -> Arc<sintra_soundpad::SoundFetcher> {
    use sintra_soundpad::{FetchLimits, Ffmpeg, SoundFetcher, Soundpad, SoundpadSettings};
    let settings = SoundpadSettings {
        dir: dir.join("sounds"),
        max_length: Duration::from_secs(10),
    };
    let pad = Arc::new(Soundpad::open(settings, Arc::new(Ffmpeg::default())));
    let http = sintra_tools::guarded_downloader().unwrap();
    Arc::new(SoundFetcher::new(
        pad,
        http,
        Vec::new(),
        FetchLimits::default(),
    ))
}

/// The view without fields the PUT body does not take.
pub(super) fn as_input(mut view: Value) -> Value {
    let object = view.as_object_mut().unwrap();
    object.remove("path");
    // Read-only: `[lichess]` is kept from the file.
    object.remove("lichess");
    for provider in object["llm"]["providers"].as_array_mut().unwrap() {
        provider.as_object_mut().unwrap().remove("key_source");
    }
    for channel in object["channels"].as_object_mut().unwrap().values_mut() {
        let channel = channel.as_object_mut().unwrap();
        channel.remove("token_name");
        channel.remove("token_source");
    }
    object["tools"]
        .as_object_mut()
        .unwrap()
        .remove("key_sources");
    view
}
