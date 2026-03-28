use rmcp::handler::server::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::*;
use rmcp::schemars;
use rmcp::{tool, tool_handler, tool_router, ServerHandler, ServiceExt};

pub struct FetchHandler {
    client: reqwest::Client,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct FetchUrlParams {
    /// URL to fetch
    pub url: String,
    /// Maximum content length in characters (default: 10000)
    pub max_length: Option<usize>,
}

#[tool_router]
impl FetchHandler {
    /// Fetch a web page and return its content as plain text
    #[tool(name = "fetch_url")]
    async fn fetch_url(
        &self,
        Parameters(params): Parameters<FetchUrlParams>,
    ) -> String {
        let max_len = params.max_length.unwrap_or(10000);

        let response = match self.client.get(&params.url).send().await {
            Ok(r) => r,
            Err(e) => return format!("Fetch error: {e}"),
        };

        let status = response.status();
        if !status.is_success() {
            return format!("HTTP {status} for {}", params.url);
        }

        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let body = match response.text().await {
            Ok(t) => t,
            Err(e) => return format!("Read error: {e}"),
        };

        let text = if content_type.contains("text/html") {
            html2text::from_read(body.as_bytes(), 80)
                .unwrap_or(body)
        } else {
            body
        };

        if text.len() > max_len {
            format!(
                "{}...\n\n(truncated at {max_len} chars)",
                &text[..max_len]
            )
        } else {
            text
        }
    }
}

#[tool_handler]
impl ServerHandler for FetchHandler {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }
}

pub async fn serve() {
    let client = reqwest::Client::builder()
        .user_agent("mcp-kit-fetch/0.1.0")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client");

    let handler = FetchHandler {
        client,
        tool_router: FetchHandler::tool_router(),
    };

    let transport = rmcp::transport::io::stdio();
    match handler.serve(transport).await {
        Ok(running) => {
            let _ = running.waiting().await;
        }
        Err(e) => {
            eprintln!("mcp-kit fetch: {e}");
            std::process::exit(1);
        }
    }
}
