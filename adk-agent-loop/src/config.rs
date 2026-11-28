use serde::{Deserialize, Serialize};
use std::env;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    Development,
    Production,
}

impl AppEnv {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "dev" | "development" | "local" => Self::Development,
            _ => Self::Production,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Production => "production",
        }
    }

    pub const fn bigquery_dataset(self) -> &'static str {
        match self {
            Self::Development => "aristotele_dev",
            Self::Production => "aristotele_prod",
        }
    }

    pub const fn cloud_log_name(self) -> &'static str {
        match self {
            Self::Development => "aristotele-dev",
            Self::Production => "aristotele-prod",
        }
    }

    pub const fn firebase_app_id(self) -> &'static str {
        match self {
            Self::Development => "1:1031258784135:web:444362aad8a51eb35d5322",
            Self::Production => "1:1031258784135:web:bf91ebb9b86dc7395d5322",
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    Gemini,
    HuggingFace,
    OpenAI,
    Anthropic,
    Ollama,
}

impl ProviderKind {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "huggingface" | "hf" | "hf_free" => Self::HuggingFace,
            "openai" | "oai" => Self::OpenAI,
            "anthropic" | "claude" => Self::Anthropic,
            "ollama" | "local" => Self::Ollama,
            _ => Self::Gemini,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gemini => "gemini",
            Self::HuggingFace => "huggingface",
            Self::OpenAI => "openai",
            Self::Anthropic => "anthropic",
            Self::Ollama => "ollama",
        }
    }

    pub const fn default_model(self) -> &'static str {
        match self {
            Self::Gemini => "gemini-2.5-flash",
            Self::HuggingFace => "Qwen/Qwen2.5-Coder-32B-Instruct",
            Self::OpenAI => "gpt-5-mini",
            Self::Anthropic => "claude-sonnet-4-5",
            Self::Ollama => "qwen2.5-coder:7b",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoopConfig {
    pub app_env: AppEnv,
    pub firebase_project_id: String,
    pub bigquery_dataset: String,
    pub cloud_log_name: String,
    pub mcp_url: String,
    pub provider: ProviderKind,
    pub model: String,
}

impl LoopConfig {
    pub fn from_env_and_args(
        env_override: Option<&str>,
        provider_override: Option<&str>,
        model_override: Option<&str>,
    ) -> Self {
        let env_raw = env_override
            .map(ToString::to_string)
            .or_else(|| env::var("ARISTOTELE_ENV").ok())
            .unwrap_or_else(|| "development".to_string());
        let app_env = AppEnv::parse(&env_raw);

        // Load matching repo .env file if present without overriding explicit env vars.
        let dotenv_file = match app_env {
            AppEnv::Development => "firebase-app/.env.development",
            AppEnv::Production => "firebase-app/.env.production",
        };
        let _ = dotenvy::from_filename(dotenv_file);

        let firebase_project_id =
            env::var("FIREBASE_PROJECT_ID").unwrap_or_else(|_| "ailogic-74fae".to_string());
        let bigquery_dataset = env::var("BIGQUERY_DATASET")
            .unwrap_or_else(|_| app_env.bigquery_dataset().to_string());
        let cloud_log_name =
            env::var("CLOUD_LOG_NAME").unwrap_or_else(|_| app_env.cloud_log_name().to_string());
        let mcp_url =
            env::var("ARISTOTELE_MCP_URL").unwrap_or_else(|_| "http://127.0.0.1:1337/mcp".to_string());

        let provider = ProviderKind::parse(
            provider_override
                .map(ToString::to_string)
                .or_else(|| env::var("ARISTOTELE_ADK_PROVIDER").ok())
                .unwrap_or_else(|| "gemini".to_string())
                .as_str(),
        );
        let model = model_override
            .map(ToString::to_string)
            .or_else(|| env::var("ARISTOTELE_ADK_MODEL").ok())
            .unwrap_or_else(|| provider.default_model().to_string());

        Self {
            app_env,
            firebase_project_id,
            bigquery_dataset,
            cloud_log_name,
            mcp_url,
            provider,
            model,
        }
    }
}
