//! `sintra chat`: one message to the agent from the terminal.

use crate::legacy_owner::LegacyOwner;
use crate::runtime::Runtime;
use sintra_agent::HistoryStore;
use sintra_identity::Assurance;
use sintra_shared::Locale;
use sintra_tools::ToolContext;
use std::path::PathBuf;
use std::sync::Arc;

/// Principal id of `sintra chat` when `acl.toml` lists no owner.
const FALLBACK_PRINCIPAL: &str = "cli";

/// Options of `sintra chat`.
pub struct ChatOptions {
    pub config: PathBuf,
    pub secrets: Option<PathBuf>,
    pub acl: Option<PathBuf>,
    pub db: Option<PathBuf>,
    pub session: Option<String>,
    pub message: String,
}

pub fn run(options: ChatOptions) -> anyhow::Result<()> {
    let runtime = Runtime::load(&options.config, options.secrets, options.acl)?;
    // Notes and lists live in the database even when the chat is not stored.
    let history = runtime.history(options.db)?;
    let memory = runtime.memory(&history);
    let agent = runtime.agent(Arc::new(history.state()), &memory)?;
    let message = options.message.as_str();
    // The owner of acl.toml, so the terminal shares their memory.
    let principal = runtime
        .acl
        .directory
        .owner_principal(FALLBACK_PRINCIPAL, Locale::detect(message));
    let ctx = ToolContext {
        principal,
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
        conversation: options
            .session
            .as_ref()
            .map(|session| format!("cli:{session}")),
    };
    // Without --session the message stands alone and nothing is stored.
    let stored = options
        .session
        .map(|session| (history.clone(), format!("cli:{session}")));
    let reply = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            if let Some(legacy) = LegacyOwner::new(&runtime.acl.directory) {
                legacy.adopt(&history, &memory.service).await;
            }
            let mut history = match &stored {
                Some((store, key)) => store.history(key).await?,
                None => Vec::new(),
            };
            runtime.extensions.mcp.connect_due().await;
            let chain = runtime.chain.current();
            let reply = agent
                .run(&chain, &ctx, &mut history, message)
                .await
                .map_err(|e| anyhow::anyhow!("no provider answered: {e:?}"))?;
            if let Some((store, key)) = &stored {
                store.save(key, history).await?;
            }
            anyhow::Ok(reply)
        })?;
    for step in &reply.steps {
        eprintln!("[{} {:?}] {}", step.tool, step.status, step.output);
    }
    println!("{}", reply.reply);
    eprintln!("— {} · {}", reply.provider, reply.model);
    Ok(())
}
