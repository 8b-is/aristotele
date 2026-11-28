pub mod config;
pub mod telemetry;
pub mod tools;

use adk_rust::memory::MemoryServiceAdapter;
use adk_rust::model::anthropic::{AnthropicClient, AnthropicConfig};
use adk_rust::model::ollama::{OllamaConfig, OllamaModel};
use adk_rust::model::openai::{OpenAIClient, OpenAIConfig};
use adk_rust::model::openai_compatible::{OpenAICompatible, OpenAICompatibleConfig};
use adk_rust::model::{GeminiModel, MockLlm};
use adk_rust::prelude::*;
use adk_rust::session::CreateRequest;
use adk_rust::{EventTextDeltas, Memory, SessionId, UserId};
use anyhow::Result;
use config::{LoopConfig, ProviderKind};
use futures::StreamExt;
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use tools::build_aristotele_tools;

pub fn resolve_model_from_env(cfg: &LoopConfig) -> anyhow::Result<Arc<dyn Llm>> {
    match cfg.provider {
        ProviderKind::Gemini => {
            let key = env::var("GOOGLE_API_KEY")
                .or_else(|_| env::var("GEMINI_API_KEY"))
                .map_err(|_| anyhow::anyhow!("GOOGLE_API_KEY or GEMINI_API_KEY must be set"))?;
            Ok(Arc::new(GeminiModel::new(&key, &cfg.model)?))
        }
        ProviderKind::HuggingFace => {
            let key = env::var("HF_TOKEN")
                .or_else(|_| env::var("HUGGINGFACE_API_KEY"))
                .map_err(|_| anyhow::anyhow!("HF_TOKEN or HUGGINGFACE_API_KEY must be set"))?;
            Ok(Arc::new(OpenAICompatible::new(
                OpenAICompatibleConfig::new(key, &cfg.model)
                    .with_provider_name("huggingface")
                    .with_base_url("https://router.huggingface.co/v1"),
            )?))
        }
        ProviderKind::OpenAI => {
            let key = env::var("OPENAI_API_KEY")
                .map_err(|_| anyhow::anyhow!("OPENAI_API_KEY must be set"))?;
            Ok(Arc::new(OpenAIClient::new(OpenAIConfig::new(key, &cfg.model))?))
        }
        ProviderKind::Anthropic => {
            let key = env::var("ANTHROPIC_API_KEY")
                .map_err(|_| anyhow::anyhow!("ANTHROPIC_API_KEY must be set"))?;
            Ok(Arc::new(AnthropicClient::new(AnthropicConfig::new(
                key,
                &cfg.model,
            ))?))
        }
        ProviderKind::Ollama => Ok(Arc::new(OllamaModel::new(OllamaConfig {
            model: cfg.model.clone(),
            ..Default::default()
        })?)),
    }
}

pub fn build_mock_model(reply_text: &str) -> Arc<dyn Llm> {
    let resp = LlmResponse::new(Content::new("model").with_text(reply_text));
    Arc::new(MockLlm::new("aristotele-mock").with_response(resp))
}

pub fn build_aristotele_agent(
    cfg: &LoopConfig,
    model: Arc<dyn Llm>,
) -> anyhow::Result<Arc<dyn Agent>> {
    let instruction = format!(
        "You are Aristotele's behind-the-scenes ADK-Rust orchestrator ({} mode, project {}, BigQuery dataset {}). Use local Aristotele MCP tools for Engram, MemPalace, SPHIST/1 status, and Maple benchmarks cleanly.",
        cfg.app_env.as_str(),
        cfg.firebase_project_id,
        cfg.bigquery_dataset,
    );

    let mut builder = LlmAgentBuilder::new("aristotele_orchestrator")
        .description("Behind-the-scenes ADK-Rust agentic loop paired with Aristotele MCP")
        .instruction(instruction)
        .model(model);

    for t in build_aristotele_tools(cfg.mcp_url.clone()) {
        builder = builder.tool(t);
    }

    Ok(Arc::new(builder.build()?))
}

pub async fn run_agent_turn(
    cfg: &LoopConfig,
    model: Arc<dyn Llm>,
    user_id: &str,
    prompt: &str,
) -> Result<String> {
    let agent = build_aristotele_agent(cfg, model)?;
    let app_name = format!("aristotele-{}", cfg.app_env.as_str());
    let session_service: Arc<dyn adk_rust::session::SessionService> =
        Arc::new(InMemorySessionService::new());
    let memory_service: Arc<dyn Memory> = Arc::new(
        MemoryServiceAdapter::new(
            Arc::new(InMemoryMemoryService::new()),
            app_name.clone(),
            user_id.to_string(),
        )
        .with_project_id(cfg.firebase_project_id.clone()),
    );

    let session_id = SessionId::generate();
    session_service
        .create(CreateRequest {
            app_name: app_name.clone(),
            user_id: user_id.to_string(),
            session_id: Some(session_id.to_string()),
            state: HashMap::new(),
        })
        .await?;

    let runner = Runner::builder()
        .app_name(app_name)
        .agent(agent)
        .session_service(session_service)
        .memory_service(memory_service)
        .build()?;

    let content = Content::new("user").with_text(prompt);
    let mut stream = runner.run(UserId::new(user_id)?, session_id, content).await?;

    let mut out = String::new();
    let mut deltas = EventTextDeltas::default();
    while let Some(evt) = stream.next().await {
        let evt = evt?;
        let evt = deltas.push(&evt);
        if let Some(c) = &evt.llm_response.content {
            for part in &c.parts {
                if let Some(t) = part.text() {
                    out.push_str(t);
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use telemetry::AgentLogRecord;

    #[test]
    fn env_separation_and_telemetry_schema() {
        let dev_cfg = LoopConfig::from_env_and_args(Some("dev"), Some("gemini"), None);
        assert_eq!(dev_cfg.app_env.as_str(), "development");
        assert_eq!(dev_cfg.bigquery_dataset, "aristotele_dev");
        assert_eq!(dev_cfg.cloud_log_name, "aristotele-dev");
        assert_eq!(dev_cfg.app_env.firebase_app_id(), "1:1031258784135:web:444362aad8a51eb35d5322");

        let prod_cfg = LoopConfig::from_env_and_args(Some("prod"), Some("ollama"), Some("qwen2.5-coder:7b"));
        assert_eq!(prod_cfg.app_env.as_str(), "production");
        assert_eq!(prod_cfg.bigquery_dataset, "aristotele_prod");
        assert_eq!(prod_cfg.cloud_log_name, "aristotele-prod");
        assert_eq!(prod_cfg.app_env.firebase_app_id(), "1:1031258784135:web:bf91ebb9b86dc7395d5322");

        let log = AgentLogRecord::new(&dev_cfg, "INFO", "self_check", 2, json!({"tools": 4}));
        assert!(log.log_name.ends_with("/logs/aristotele-dev"));
        assert!(log.to_bigquery_ndjson().contains("\"environment\":\"development\""));
    }

    #[tokio::test]
    async fn adk_loop_mock_runner_executes_cleanly() {
        let cfg = LoopConfig::from_env_and_args(Some("dev"), Some("gemini"), None);
        let mock = build_mock_model("ADK-Rust mock loop ready.");
        let reply = run_agent_turn(&cfg, mock, "test-user", "ping")
            .await
            .unwrap();
        assert_eq!(reply, "ADK-Rust mock loop ready.");
    }

    #[test]
    fn huggingface_provider_preset_defaults() {
        let hf_cfg = LoopConfig::from_env_and_args(Some("prod"), Some("hf"), None);
        assert_eq!(hf_cfg.provider, ProviderKind::HuggingFace);
        assert_eq!(hf_cfg.provider.as_str(), "huggingface");
        assert_eq!(hf_cfg.model, "Qwen/Qwen2.5-Coder-32B-Instruct");
        assert_eq!(hf_cfg.bigquery_dataset, "aristotele_prod");
    }
}
