//! `sintra auth`: accounts used as LLM providers instead of API keys.

mod browser;

use crate::runtime::chatgpt_session;
use clap::{Args, Subcommand, ValueEnum};
use sintra_config::ChatgptAccount;
use sintra_llm::{ChatgptSession, codex_auth_path, import_codex};
use std::path::PathBuf;

/// Accounts Sintra can sign in to.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Account {
    /// A ChatGPT Plus or Pro subscription, used through the Codex backend.
    Chatgpt,
}

/// Where the sign-in is kept: `chatgpt-auth.json` beside the configuration.
#[derive(Debug, Args)]
pub struct AuthFiles {
    /// Path to sintra.toml.
    #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
    config: PathBuf,
}

/// `sintra auth` subcommands.
#[derive(Debug, Subcommand)]
pub enum AuthCommand {
    /// Sign in. Prints a link and a one-time code to enter on any device, so
    /// it works on a headless Raspberry Pi or server.
    Login {
        /// The account.
        account: Account,
        /// Sign in through a browser instead: the callback goes to
        /// localhost:1455, or paste the address the browser ends up at.
        #[arg(long)]
        browser: bool,
        #[command(flatten)]
        files: AuthFiles,
    },
    /// Show the signed-in accounts.
    Status {
        #[command(flatten)]
        files: AuthFiles,
    },
    /// Sign out and delete the stored tokens.
    Logout {
        /// The account.
        account: Account,
        #[command(flatten)]
        files: AuthFiles,
    },
    /// Reuse the ChatGPT sign-in of the official Codex CLI.
    ImportCodex {
        /// Codex auth file [default: $CODEX_HOME/auth.json or ~/.codex/auth.json].
        #[arg(long)]
        from: Option<PathBuf>,
        #[command(flatten)]
        files: AuthFiles,
    },
}

impl AuthCommand {
    /// Runs the subcommand.
    pub fn run(self) -> anyhow::Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        match self {
            Self::Login {
                account: Account::Chatgpt,
                browser,
                files,
            } => {
                let session = chatgpt_session(&files.config)?;
                let tokens = runtime.block_on(async {
                    if browser {
                        browser::login(session.oauth()).await
                    } else {
                        device_login(&session).await
                    }
                })?;
                session.sign_in(&tokens)?;
                println!("Signed in as {}.", describe(&tokens.account()));
            }
            Self::Status { files } => {
                let session = chatgpt_session(&files.config)?;
                match session.account()? {
                    Some(account) => println!("chatgpt: signed in as {}", describe(&account)),
                    None => println!("chatgpt: not signed in"),
                }
            }
            Self::Logout {
                account: Account::Chatgpt,
                files,
            } => {
                chatgpt_session(&files.config)?.sign_out()?;
                println!("Signed out of ChatGPT; the stored tokens are deleted.");
            }
            Self::ImportCodex { from, files } => {
                let path = from
                    .or_else(codex_auth_path)
                    .ok_or_else(|| anyhow::anyhow!("HOME is not set; pass --from"))?;
                let tokens = import_codex(&path)?;
                chatgpt_session(&files.config)?.sign_in(&tokens)?;
                println!(
                    "Imported the Codex CLI sign-in: {}.\n\
                     Refresh tokens are single-use, so after one program refreshes them \
                     the other may have to sign in again.",
                    describe(&tokens.account())
                );
            }
        }
        Ok(())
    }
}

async fn device_login(session: &ChatgptSession) -> anyhow::Result<sintra_config::ChatgptTokens> {
    let login = session.oauth().start_device_login().await?;
    println!(
        "To sign in with your ChatGPT account:\n\n\
         1. Open {} on any device and sign in.\n\
         2. Enter this code (expires in 15 minutes): {}\n\n\
         Continue only if you started this sign-in. If someone else gave you this code, cancel.\n\
         Waiting for confirmation...",
        login.verification_url, login.user_code
    );
    Ok(session.oauth().wait_device_login(&login).await?)
}

fn describe(account: &ChatgptAccount) -> String {
    let email = account
        .email
        .as_deref()
        .unwrap_or("an account without email");
    match &account.plan {
        Some(plan) => format!("{email} ({plan})"),
        None => email.to_owned(),
    }
}
