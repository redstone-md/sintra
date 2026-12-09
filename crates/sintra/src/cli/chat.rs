//! `sintra chat`: one message to the agent from the terminal.

use crate::runtime::Runtime;
use sintra_identity::{Assurance, Principal, Role};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::ToolContext;
use std::path::PathBuf;

pub fn run(config: PathBuf, secrets: Option<PathBuf>, message: &str) -> anyhow::Result<()> {
    let runtime = Runtime::load(&config, secrets)?;
    let agent = runtime.agent()?;
    let ctx = ToolContext {
        principal: Principal {
            id: PrincipalId::new("cli"),
            roles: vec![Role::new("owner")],
            locale: Locale::detect(message),
        },
        assurance: Assurance::Account,
        audience: 1,
    };
    let reply = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let chain = runtime.chain.current();
            agent.run(&chain, &ctx, &mut Vec::new(), message).await
        })
        .map_err(|e| anyhow::anyhow!("no provider answered: {e:?}"))?;
    for step in &reply.steps {
        eprintln!("[{} {:?}] {}", step.tool, step.status, step.output);
    }
    println!("{}", reply.reply);
    eprintln!("— {} · {}", reply.provider, reply.model);
    Ok(())
}
