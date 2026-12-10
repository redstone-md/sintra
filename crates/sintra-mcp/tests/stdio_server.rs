//! End to end over stdio: the MCP client starts this test binary again with
//! `--serve`, where it runs a tiny `rmcp` server with an `echo` tool. A
//! plain `main` (no test harness) keeps the harness's output off stdout,
//! which carries the protocol.

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ServerHandler, ServiceExt};
use serde_json::json;
use sintra_config::{ConfigStore, SecretStore};
use sintra_identity::{AclPolicy, Assurance, Principal, Role, ToolGate};
use sintra_mcp::{McpManager, ServerState};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::{ToolContext, ToolRegistry};
use std::sync::Arc;

struct Echo;

impl ServerHandler for Echo {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let schema = json!({
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "required": ["text"]
        });
        let schema = schema.as_object().cloned().unwrap_or_default();
        Ok(ListToolsResult::with_all_items(vec![Tool::new(
            "echo",
            "Repeat the given text back",
            schema,
        )]))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let text = request
            .arguments
            .and_then(|a| a.get("text").and_then(|t| t.as_str().map(str::to_owned)))
            .unwrap_or_default();
        Ok(CallToolResult::success(vec![ContentBlock::text(format!("echo: {text}"))]).into())
    }
}

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    if std::env::args().any(|a| a == "--serve") {
        runtime.block_on(async {
            let running = Echo.serve(rmcp::transport::stdio()).await.expect("serve");
            let _ = running.waiting().await;
        });
        return;
    }
    runtime.block_on(client_lists_calls_and_promotes());
    println!("stdio_server: ok");
}

fn owner() -> ToolContext {
    ToolContext {
        principal: Principal {
            id: PrincipalId::new("owner"),
            roles: vec![Role::new("owner")],
            locale: Locale::En,
        },
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
        conversation: None,
    }
}

async fn client_lists_calls_and_promotes() {
    let dir = tempfile::tempdir().unwrap();
    let exe = std::env::current_exe().unwrap();
    let config = format!(
        "{}\n[[mcp.servers]]\nname = \"echo\"\ncommand = {exe:?}\nargs = [\"--serve\"]\n\
         [[mcp.servers]]\nname = \"later\"\ncommand = {exe:?}\nargs = [\"--serve\"]\n\
         deferred = true\n",
        include_str!("../../../configs/sintra.example.toml"),
        exe = exe.display().to_string(),
    );
    let path = dir.path().join("sintra.toml");
    std::fs::write(&path, config).unwrap();
    let store = Arc::new(ConfigStore::load(&path).unwrap());
    let secrets = Arc::new(SecretStore::load(&dir.path().join("s.toml")).unwrap());
    let manager = McpManager::new(store, secrets).unwrap();
    let policy = AclPolicy::from_toml("[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n").unwrap();
    let mut registry = ToolRegistry::new(ToolGate::new(policy));
    manager.register(&mut registry);
    let ctx = owner();

    // The visible server connects; the deferred one waits for a search.
    manager.connect_due().await;
    let states: Vec<ServerState> = manager.status().iter().map(|s| s.state).collect();
    assert_eq!(states, vec![ServerState::Connected, ServerState::Idle]);
    let names = |registry: &ToolRegistry| -> Vec<String> {
        registry
            .visible_specs(&ctx)
            .into_iter()
            .map(|s| s.name)
            .collect()
    };
    registry.begin_turn(&ctx);
    let offered = names(&registry);
    assert!(offered.contains(&"mcp.echo.echo".to_owned()), "{offered:?}");
    assert!(offered.contains(&"tools.search".to_owned()), "{offered:?}");
    assert!(
        !offered.contains(&"mcp.later.echo".to_owned()),
        "{offered:?}"
    );

    // A call returns the server's text, marked untrusted.
    let echo = registry.get("mcp.echo.echo").unwrap();
    assert_eq!(echo.capability(), "mcp.echo");
    assert_eq!(echo.risk(), sintra_tools::Risk::Act);
    let output = echo.call(&ctx, json!({"text": "hi"})).await.unwrap();
    assert_eq!(output.content, "echo: hi");
    assert!(output.tainted);

    // The search connects the deferred server and promotes its tool.
    let search = registry.get("tools.search").unwrap();
    let found = search
        .call(&ctx, json!({"query": "repeat text"}))
        .await
        .unwrap();
    assert!(
        found.content.contains("mcp.later.echo"),
        "{}",
        found.content
    );
    assert!(names(&registry).contains(&"mcp.later.echo".to_owned()));

    // Promotion lasts the current turn and the next three (the default).
    for _ in 0..3 {
        registry.begin_turn(&ctx);
        assert!(names(&registry).contains(&"mcp.later.echo".to_owned()));
    }
    registry.begin_turn(&ctx);
    assert!(!names(&registry).contains(&"mcp.later.echo".to_owned()));
}
