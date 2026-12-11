//! `sintra serve`: the HTTP gateway for the web dashboard and the chat channels.

use crate::cli::channels;
use crate::legacy_owner::LegacyOwner;
use crate::runtime::Runtime;
use anyhow::Context;
use sintra_gateway::{
    BrowserAdminService, CatalogService, ChatService, ChatgptAuthService, ConfigService, EngineCli,
    Gateway, GatewayServices, GatewayToken, McpService, MemoryAdminService, ParseService,
    ProviderTestService, RecognitionService, RecordingService, ScheduleService, SecretService,
    SkillService, SoundService, StatusService, TokenAuth, UsersService, VoiceService, WatchService,
};
use sintra_host::{
    ChannelHost, ChannelRegistry, ChannelStatusBoard, ChannelSupervisor, CommandService,
    MODEL_CAPABILITY,
};
use sintra_identity::AclStore;
use sintra_scheduler::{
    MESSAGE_OTHERS_CAPABILITY, OTHERS_CAPABILITY, SchedulerRunner, WatchRunner,
};
use sintra_shared::StateStore;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// Environment variable that holds the API token.
const TOKEN_ENV: &str = "SINTRA_GATEWAY_TOKEN";

/// Options of `sintra serve`.
pub struct ServeOptions {
    pub config: PathBuf,
    pub listen: SocketAddr,
    pub web_dir: Option<PathBuf>,
    pub secrets: Option<PathBuf>,
    pub acl: Option<PathBuf>,
    pub db: Option<PathBuf>,
}

pub fn run(options: ServeOptions) -> anyhow::Result<()> {
    let token = std::env::var(TOKEN_ENV).unwrap_or_default();
    let token = GatewayToken::new(token).with_context(|| {
        format!(
            "{TOKEN_ENV} must be set to a random secret of at least {} characters, \
             for example from `openssl rand -hex 32`",
            GatewayToken::MIN_LEN
        )
    })?;
    if let Some(dir) = &options.web_dir
        && !dir.join("index.html").is_file()
    {
        anyhow::bail!("{} has no index.html", dir.display());
    }
    let runtime = Runtime::load(
        &options.config,
        options.secrets.clone(),
        options.acl.clone(),
    )?;
    let metrics = crate::metrics::start(&runtime.store.get().metrics);
    let history = runtime.history(options.db.clone())?;
    // Entered before anything that spawns, such as the speech client.
    let tokio = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let _entered = tokio.enter();
    let state: Arc<dyn StateStore> = Arc::new(history.state());
    let memory = runtime.memory(&history);
    if let Some(legacy) = LegacyOwner::new(&runtime.acl.directory) {
        tokio.block_on(legacy.adopt(&history, &memory.service));
    }
    let voice = voice_hub(&runtime, state.clone())?;
    let mcp = runtime.extensions.mcp.clone();
    let _keeper = mcp.spawn_keeper();
    let catalog = runtime.catalog.clone();
    // Context windows come from this copy; fetched now so the first turns
    // need not use the default window.
    let warm = catalog.clone();
    tokio.spawn(async move { warm.refresh().await });
    let active_skills = runtime.extensions.active_skills(state.clone());
    let store = runtime.store.clone();
    let engine = EngineCli::new(
        crate::cli::speech::binary(&store.get(), store.path()),
        store.path().to_path_buf(),
    );
    let registry = Arc::new(ChannelRegistry::new());
    let board = Arc::new(ChannelStatusBoard::new());
    let scheduler = crate::scheduler::scheduler(&runtime, &history, registry.clone());
    let watcher = crate::watch::watcher(&runtime, &history)?;
    let browser = runtime.browser.clone();
    let commands = Arc::new(
        CommandService::new(
            runtime.agent_with(
                voice_control(&voice),
                Some(scheduler.clone()),
                Some(watcher.clone()),
                state,
                &memory,
            )?,
            runtime.chain.clone(),
            history,
            runtime.gate.clone(),
        )
        .with_scheduler(scheduler.clone())
        .with_memory(memory.service.clone())
        .with_shared_context(memory.shared.clone())
        .with_conversation_state(active_skills.clone()),
    );
    let runner = crate::scheduler::runner(scheduler.clone(), commands.clone());
    let host = ChannelHost::new(
        commands.clone(),
        runtime.acl.directory.clone(),
        registry.clone(),
    );
    let users = UsersService::new(
        AclStore::new(
            runtime.acl_path.clone(),
            runtime.acl.directory.clone(),
            runtime.gate.clone(),
        ),
        runtime.gate.clone(),
        host.unknown_accounts(),
        capabilities(&commands),
    );
    let watch_runner = crate::watch::runner(watcher.clone(), host.clone());
    let rooms = recording_rooms(&voice);
    let supervisor = ChannelSupervisor::new(
        store.clone(),
        runtime.secrets.clone(),
        channels::factories(voice),
        Arc::new(host),
        registry,
        board.clone(),
    );
    let services = GatewayServices {
        auth: TokenAuth::new(token),
        status: StatusService::new(
            env!("CARGO_PKG_VERSION"),
            store.clone(),
            Instant::now(),
            board,
        )
        .with_mcp(mcp.clone()),
        config: ConfigService::new(store.clone(), runtime.secrets.clone()),
        secrets: SecretService::new(runtime.secrets.clone()),
        catalog: CatalogService::new(catalog),
        chat: ChatService::new(commands, runtime.acl.directory.clone()),
        chatgpt: ChatgptAuthService::new(runtime.chatgpt.clone()),
        provider_test: ProviderTestService::new(runtime.chain.clone()),
        parse: ParseService::new(store.clone(), ParseService::DEFAULT_MAX_CHARS),
        voices: VoiceService::new(store.clone(), engine),
        recognition: RecognitionService::new(store.clone(), runtime.secrets.clone()),
        schedule: ScheduleService::new(scheduler),
        watches: WatchService::new(watcher),
        memory: MemoryAdminService::new(memory.service, runtime.acl.directory.clone()),
        mcp: McpService::new(store, mcp, runtime.secrets.clone()),
        skills: SkillService::new(
            runtime.extensions.skills.clone(),
            runtime.extensions.installer()?,
            active_skills,
        ),
        sounds: SoundService::new(runtime.sounds.fetcher.clone(), runtime.secrets.clone()),
        recordings: RecordingService::new(runtime.recordings.clone(), rooms),
        browser: BrowserAdminService::new(browser.clone()),
        metrics,
        users,
    };
    let runners = Runners {
        jobs: runner,
        watches: watch_runner,
        browser,
    };
    tokio.block_on(serve(options, services, supervisor, runners))
}

/// Built-in tools and the grants that are not tools, for the dashboard's
/// view of what each role may use.
fn capabilities(commands: &CommandService) -> Vec<sintra_gateway::CapabilityDto> {
    let tools = commands.agent().tool_capabilities().into_iter();
    let grants = [
        MODEL_CAPABILITY,
        OTHERS_CAPABILITY,
        MESSAGE_OTHERS_CAPABILITY,
    ]
    .map(|grant| (grant.to_owned(), grant.to_owned()));
    tools
        .chain(grants)
        .map(|(name, capability)| sintra_gateway::CapabilityDto { name, capability })
        .collect()
}

/// The Discord voice hub, when Discord is compiled in and its voice is on.
#[cfg(feature = "discord")]
fn voice_hub(
    runtime: &Runtime,
    state: Arc<dyn StateStore>,
) -> anyhow::Result<Option<channels::VoiceHub>> {
    crate::cli::voice::hub(
        &runtime.store.get(),
        runtime.store.path(),
        &runtime.acl,
        state,
        runtime.sounds.bank.clone(),
        runtime.recordings.clone(),
    )
}

#[cfg(not(feature = "discord"))]
fn voice_hub(
    _runtime: &Runtime,
    _state: Arc<dyn StateStore>,
) -> anyhow::Result<Option<channels::VoiceHub>> {
    Ok(None)
}

/// The hub as the port the music and voice tools use.
#[cfg(feature = "discord")]
fn voice_control(
    voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_voice::VoiceControl>> {
    voice.clone().map(|hub| Arc::new(hub) as _)
}

#[cfg(not(feature = "discord"))]
fn voice_control(
    _voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_voice::VoiceControl>> {
    None
}

/// The hub as the port the dashboard's recordings use.
#[cfg(feature = "discord")]
fn recording_rooms(
    voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_recording::RecordingRooms>> {
    voice.clone().map(|hub| Arc::new(hub) as _)
}

#[cfg(not(feature = "discord"))]
fn recording_rooms(
    _voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_recording::RecordingRooms>> {
    None
}

/// The background loops that run beside the gateway, and the browser to
/// quit when it stops.
struct Runners {
    jobs: SchedulerRunner,
    watches: WatchRunner,
    browser: Option<Arc<sintra_browser::BrowserService>>,
}

async fn serve(
    options: ServeOptions,
    services: GatewayServices,
    supervisor: ChannelSupervisor,
    runners: Runners,
) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind(options.listen)
        .await
        .with_context(|| format!("cannot listen on {}", options.listen))?;
    tracing::info!(listen = %options.listen, web_dir = ?options.web_dir, "gateway started");
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let (stop_jobs, jobs_stopped) = tokio::sync::oneshot::channel::<()>();
    let jobs = tokio::spawn(runners.jobs.run(async {
        let _ = jobs_stopped.await;
    }));
    let (stop_watches, watches_stopped) = tokio::sync::oneshot::channel::<()>();
    let watches = tokio::spawn(runners.watches.run(async {
        let _ = watches_stopped.await;
    }));
    let channels = tokio::spawn(async move {
        supervisor
            .run(async {
                let _ = stopped.await;
            })
            .await;
    });
    // The gateway returns on Ctrl-C; the adapters are stopped after it.
    let served = Gateway::new(services, options.web_dir)
        .serve(listener)
        .await;
    let _ = stop_jobs.send(());
    let _ = stop_watches.send(());
    let _ = stop.send(());
    jobs.await.context("scheduler")?;
    watches.await.context("watches")?;
    if let Some(browser) = runners.browser {
        browser.shutdown().await;
    }
    channels.await.context("channel supervisor")?;
    served?;
    Ok(())
}
