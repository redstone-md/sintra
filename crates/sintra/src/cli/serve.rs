//! `sintra serve`: the HTTP gateway for the web dashboard.

use anyhow::Context;
use sintra_catalog::{ModelCatalog, ModelsDev};
use sintra_config::{ConfigStore, SecretStore};
use sintra_gateway::{
    CatalogService, ConfigService, Gateway, GatewayServices, GatewayToken, ParseService,
    SecretService, StatusService, TokenAuth,
};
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
    let store = Arc::new(ConfigStore::load(&options.config)?);
    let secrets_path = options
        .secrets
        .clone()
        .unwrap_or_else(|| SecretStore::beside(&options.config));
    let secrets = Arc::new(SecretStore::load(&secrets_path)?);
    if let Some(dir) = &options.web_dir
        && !dir.join("index.html").is_file()
    {
        anyhow::bail!("{} has no index.html", dir.display());
    }
    // reqwest is built without a crypto provider so aws-lc-rs stays out of the
    // aarch64 build (ADR 0006); ring is installed here instead. rustls 0.23.48
    // deprecates it for lacking post-quantum key exchange, which ADR 0006 accepts.
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    provider
        .install_default()
        .map_err(|_| anyhow::anyhow!("a TLS crypto provider is already installed"))?;
    let catalog = ModelCatalog::new(Box::new(ModelsDev::new()?), ModelCatalog::DEFAULT_TTL);
    let services = GatewayServices {
        auth: TokenAuth::new(token),
        status: StatusService::new(env!("CARGO_PKG_VERSION"), store.clone(), Instant::now()),
        config: ConfigService::new(store.clone(), secrets.clone()),
        secrets: SecretService::new(secrets),
        catalog: CatalogService::new(catalog),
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
