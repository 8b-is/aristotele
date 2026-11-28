use aristotele_adk_loop::bigquery::{
    build_sample_row, default_spool_path, flush_spool_to_bigquery,
};
use aristotele_adk_loop::config::LoopConfig;
use aristotele_adk_loop::http_server::serve_http;
use aristotele_adk_loop::telemetry::AgentLogRecord;
use aristotele_adk_loop::{build_mock_model, resolve_model_from_env, run_agent_turn};
use serde_json::json;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut env_flag: Option<String> = None;
    let mut provider_flag: Option<String> = None;
    let mut model_flag: Option<String> = None;
    let mut prompt_flag: Option<String> = None;
    let mut check_only = false;
    let mut serve_mode = false;
    let mut port_flag: Option<u16> = None;
    let mut spool_flag: Option<PathBuf> = None;
    let mut emit_sample_path: Option<PathBuf> = None;
    let mut flush_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--env" if i + 1 < args.len() => {
                env_flag = Some(args[i + 1].clone());
                i += 2;
            }
            "--provider" if i + 1 < args.len() => {
                provider_flag = Some(args[i + 1].clone());
                i += 2;
            }
            "--model" if i + 1 < args.len() => {
                model_flag = Some(args[i + 1].clone());
                i += 2;
            }
            "--prompt" if i + 1 < args.len() => {
                prompt_flag = Some(args[i + 1].clone());
                i += 2;
            }
            "--serve" => {
                serve_mode = true;
                i += 1;
            }
            "--port" if i + 1 < args.len() => {
                port_flag = args[i + 1].parse::<u16>().ok();
                i += 2;
            }
            "--spool" if i + 1 < args.len() => {
                spool_flag = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--emit-sample-bq" if i + 1 < args.len() => {
                emit_sample_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--flush-bq" if i + 1 < args.len() => {
                flush_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--check" => {
                check_only = true;
                i += 1;
            }
            _ => {
                if prompt_flag.is_none() && !args[i].starts_with('-') {
                    prompt_flag = Some(args[i].clone());
                }
                i += 1;
            }
        }
    }

    let cfg = LoopConfig::from_env_and_args(
        env_flag.as_deref(),
        provider_flag.as_deref(),
        model_flag.as_deref(),
    );

    if let Some(out_path) = emit_sample_path {
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let row = build_sample_row(&cfg);
        let line = serde_json::to_string(&row)?;
        fs::write(&out_path, format!("{line}\n"))?;
        println!("{}", out_path.display());
        return Ok(());
    }

    if let Some(in_path) = flush_path {
        let msg = flush_spool_to_bigquery(&cfg.firebase_project_id, &cfg.bigquery_dataset, &in_path)?;
        println!("{msg}");
        return Ok(());
    }

    if serve_mode {
        let port = port_flag
            .or_else(|| env::var("PORT").ok().and_then(|v| v.parse::<u16>().ok()))
            .unwrap_or(8085);
        let spool = spool_flag.unwrap_or_else(|| default_spool_path(&cfg));
        return serve_http(cfg, port, spool).await;
    }

    let t0 = Instant::now();
    let reply = if check_only {
        let mock = build_mock_model("ADK-Rust agentic loop check passed.");
        run_agent_turn(&cfg, mock, "check-user", "health check").await?
    } else {
        let prompt =
            prompt_flag.unwrap_or_else(|| "Summarize active tools and runtime mode.".to_string());
        let model = resolve_model_from_env(&cfg)?;
        run_agent_turn(&cfg, model, "local-user", &prompt).await?
    };

    let elapsed = t0.elapsed().as_millis();
    let log = AgentLogRecord::new(
        &cfg,
        "INFO",
        if check_only { "check" } else { "agent_turn" },
        elapsed,
        json!({ "mcp_url": cfg.mcp_url, "check_only": check_only }),
    );
    eprintln!("{}", serde_json::to_string(&log)?);
    println!("{reply}");
    Ok(())
}
