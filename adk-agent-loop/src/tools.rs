use adk_rust::prelude::*;
use adk_rust::serde_json::{Value, json};
use serde::Serialize;
use std::sync::Arc;

async fn call_aristotele_mcp(mcp_url: &str, tool_name: &str, arguments: Value) -> Result<Value> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| AdkError::tool(format!("http client init failed: {e}")))?;

    let rpc_body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": arguments
        }
    });

    let mut req = client.post(mcp_url).json(&rpc_body);
    if let Ok(tok) = std::env::var("ARISTOTELE_CSRF_TOKEN")
        && !tok.trim().is_empty()
    {
        req = req.header("X-Aristotele-Token", tok.trim());
    }

    let resp = req
        .send()
        .await
        .map_err(|e| AdkError::tool(format!("failed calling Aristotele MCP ({mcp_url}): {e}")))?;
    let status = resp.status();
    let payload: Value = resp
        .json()
        .await
        .map_err(|e| AdkError::tool(format!("invalid MCP JSON response (HTTP {status}): {e}")))?;
    if !status.is_success() {
        return Err(AdkError::tool(format!(
            "MCP HTTP {status}: {payload}"
        )));
    }
    Ok(payload.get("result").cloned().unwrap_or(payload))
}

#[derive(Serialize)]
struct QuerySchemaHint {
    query: String,
}

/// Build ADK `FunctionTool` bridges targeting Aristotele's local MCP endpoint.
pub fn build_aristotele_tools(mcp_url: String) -> Vec<Arc<dyn Tool>> {
    let url1 = mcp_url.clone();
    let engram_lookup = FunctionTool::new(
        "engram_lookup",
        "Query Aristotele's local O(1) pinned Engram answer table.",
        move |_ctx, args| {
            let url = url1.clone();
            async move { call_aristotele_mcp(&url, "engram_lookup", args).await }
        },
    )
    .with_read_only(true)
    .with_concurrency_safe(true);

    let url2 = mcp_url.clone();
    let sphist_status = FunctionTool::new(
        "sphist_status",
        "Inspect local SPHIST/1 append-only WAL status, audit head, and refusal count.",
        move |_ctx, args| {
            let url = url2.clone();
            async move { call_aristotele_mcp(&url, "sphist_status", args).await }
        },
    )
    .with_read_only(true)
    .with_concurrency_safe(true);

    let url3 = mcp_url.clone();
    let maple_moe_eval = FunctionTool::new(
        "maple_moe_eval",
        "Run single-slice Maple 20B-A1B Ternary MoE weight packing & timing probe.",
        move |_ctx, args| {
            let url = url3.clone();
            async move { call_aristotele_mcp(&url, "maple_moe_eval", args).await }
        },
    )
    .with_read_only(true)
    .with_concurrency_safe(true);

    let url4 = mcp_url;
    let palace_search = FunctionTool::new(
        "palace_search",
        "Search MemPalace drawers and knowledge graph triples in local Aristotele memory.",
        move |_ctx, args| {
            let url = url4.clone();
            async move {
                let _hint = QuerySchemaHint {
                    query: args["query"].as_str().unwrap_or("").to_string(),
                };
                call_aristotele_mcp(&url, "palace_search", args).await
            }
        },
    )
    .with_read_only(true)
    .with_concurrency_safe(true);

    vec![
        Arc::new(engram_lookup),
        Arc::new(sphist_status),
        Arc::new(maple_moe_eval),
        Arc::new(palace_search),
    ]
}
