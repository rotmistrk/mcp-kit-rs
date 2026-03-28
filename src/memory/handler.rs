use rmcp::handler::server::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::*;
use rmcp::schemars;
use rmcp::{tool, tool_handler, tool_router, ServerHandler, ServiceExt};

use std::sync::Mutex;

use super::store::Store;

pub struct MemoryHandler {
    store: Mutex<Store>,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct StoreParams {
    /// Unique key for this memory entry
    pub key: String,
    /// The content to remember
    pub value: String,
    /// Optional tags for categorization
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct RecallParams {
    /// Key to recall
    pub key: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct SearchParams {
    /// Search query (matches key, value, and tags)
    pub query: String,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ListParams {
    /// Optional tag filter
    pub tag: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ForgetParams {
    /// Key to forget
    pub key: String,
}

#[tool_router]
impl MemoryHandler {
    /// Store a fact or piece of information for later recall
    #[tool(name = "store")]
    fn store(
        &self,
        Parameters(params): Parameters<StoreParams>,
    ) -> String {
        let mut store = self.store.lock().unwrap();
        store.store(params.key.clone(), params.value, params.tags);
        format!("Stored: {}", params.key)
    }

    /// Recall a specific memory entry by key
    #[tool(name = "recall")]
    fn recall(
        &self,
        Parameters(params): Parameters<RecallParams>,
    ) -> String {
        let store = self.store.lock().unwrap();
        match store.recall(&params.key) {
            Some(entry) => serde_json::to_string_pretty(entry)
                .unwrap_or_else(|_| "serialization error".into()),
            None => format!("No entry found for key: {}", params.key),
        }
    }

    /// Search memory entries by keyword (matches key, value, tags)
    #[tool(name = "search")]
    fn search(
        &self,
        Parameters(params): Parameters<SearchParams>,
    ) -> String {
        let store = self.store.lock().unwrap();
        let results = store.search(&params.query);
        if results.is_empty() {
            return format!("No results for: {}", params.query);
        }
        serde_json::to_string_pretty(&results)
            .unwrap_or_else(|_| "serialization error".into())
    }

    /// List all memory entries, optionally filtered by tag
    #[tool(name = "list")]
    fn list(
        &self,
        Parameters(params): Parameters<ListParams>,
    ) -> String {
        let store = self.store.lock().unwrap();
        let results = store.list(params.tag.as_deref());
        if results.is_empty() {
            return "No entries".into();
        }
        serde_json::to_string_pretty(&results)
            .unwrap_or_else(|_| "serialization error".into())
    }

    /// Remove a memory entry by key
    #[tool(name = "forget")]
    fn forget(
        &self,
        Parameters(params): Parameters<ForgetParams>,
    ) -> String {
        let mut store = self.store.lock().unwrap();
        if store.forget(&params.key) {
            format!("Forgotten: {}", params.key)
        } else {
            format!("No entry found for key: {}", params.key)
        }
    }
}

#[tool_handler]
impl ServerHandler for MemoryHandler {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(
            ServerCapabilities::builder().enable_tools().build(),
        )
    }
}

pub async fn serve() {
    let handler = MemoryHandler {
        store: Mutex::new(Store::load()),
        tool_router: MemoryHandler::tool_router(),
    };

    let transport = rmcp::transport::io::stdio();
    match handler.serve(transport).await {
        Ok(running) => {
            let _ = running.waiting().await;
        }
        Err(e) => {
            eprintln!("mcp-kit memory: {e}");
            std::process::exit(1);
        }
    }
}
