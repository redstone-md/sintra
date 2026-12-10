//! `sintra chat`: one message to the agent from the terminal.

use crate::runtime::Runtime;
use sintra_agent::HistoryStore;
use sintra_identity::{Assurance, Principal, Role};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::ToolContext;
use std::path::PathBuf;
use std::sync::Arc;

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
    let agent = runtime.agent(Arc::new(history.state()), runtime.memory(&history))?;
    let message = options.message.as_str();
    let ctx = ToolContext {
        principal: Principal {
            id: PrincipalId::new("cli"),
            roles: vec![Role::new("owner")],
            locale: Locale::detect(message),
        },
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
    };
    // Without --session the message stands alone and nothing is stored.
    let stored = options
        .session
        .map(|session| (history, format!("cli:{session}")));
    let reply = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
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
