//! `sintra serve`: the HTTP gateway for the web dashboard.

use crate::runtime::Runtime;
use anyhow::Context;
use sintra_catalog::{ModelCatalog, ModelsDev};
use sintra_gateway::{
    CatalogService, ChatService, ConfigService, Gateway, GatewayServices, GatewayToken,
    ParseService, ProviderTestService, SecretService, StatusService, TokenAuth,
};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Instant;

/// Environment variable that holds the API token.
const TOKEN_ENV: &str = "SINTRA_GATEWAY_TOKEN";

/// Options of `sintra serve`.
pub struct ServeOptions {
    pub config: PathBuf,
    pub listen: SocketAddr,
    pub web_dir: Option<PathBuf>,
    pub secrets: Option<PathBuf>,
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
    let runtime = Runtime::load(&options.config, options.secrets.clone())?;
    let catalog = ModelCatalog::new(Box::new(ModelsDev::new()?), ModelCatalog::DEFAULT_TTL);
    let store = runtime.store.clone();
    let services = GatewayServices {
        auth: TokenAuth::new(token),
        status: StatusService::new(env!("CARGO_PKG_VERSION"), store.clone(), Instant::now()),
        config: ConfigService::new(store.clone(), runtime.secrets.clone()),
        secrets: SecretService::new(runtime.secrets.clone()),
        catalog: CatalogService::new(catalog),
        chat: ChatService::new(runtime.agent()?, runtime.chain.clone()),
        provider_test: ProviderTestService::new(runtime.chain.clone()),
        parse: ParseService::new(store, ParseService::DEFAULT_MAX_CHARS),
    };
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(serve(options, services))
}

async fn serve(options: ServeOptions, services: GatewayServices) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind(options.listen)
        .await
        .with_context(|| format!("cannot listen on {}", options.listen))?;
    tracing::info!(listen = %options.listen, web_dir = ?options.web_dir, "gateway started");
    Gateway::new(services, options.web_dir)
        .serve(listener)
        .await?;
    Ok(())
}
