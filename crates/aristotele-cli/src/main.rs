//! `aristotele`: Sovereign OS-agnostic BeeHive Assistant CLI, TUI, WebApp & MCP host.

mod tui;

use aristotele_ayefire::{
    AristoteleRuntime, JsonValue, McpStdioClient, MemoryStore, RuntimeConfig, audit_wal_file,
    detect_available_providers, format_worker_mask, hex_encode, probe_ecosystem,
    resolve_default_home, resolve_sovereign_key, run_mcp_stdio, serve_http, spawn_http_server,
};
use aristotele_beehive::{BeeHiveCoordinator, DeliberationRequest, DeliberationStatus, EngramTable};
use aristotele_engine::KolibryEngine;
use aristotele_hiverl::{
    TraceEpisode, compact_episode, export_hive_rl_bundle, verify_ospop_capsule,
};
use aristotele_spherepop::{
    CapabilityRung, FrameParams, GEN_DIRECT, SpherepopOp, SphistError, WORKER_ENGRAM, WORKER_LATENT,
    blake3_hash, mint_capability, seal_audit_frame_64b, verify_audit_frame_64b,
};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::time::Instant;
use tui::{TuiTab, run_tui};

struct CliOptions {
    workspace: PathBuf,
    home_dir: Option<PathBuf>,
    wal: Option<PathBuf>,
    no_wal: bool,
    engram: Option<PathBuf>,
    rung: Option<CapabilityRung>,
    provider: Option<String>,
    model: Option<String>,
    bind: String,
    tab: String,
    once: bool,
    no_open: bool,
    out_dir: Option<PathBuf>,
    skill: String,
    doc: String,
    section: String,
    non_interactive: bool,
    cmd_bin: Option<String>,
    cmd_args: Vec<String>,
    tool_name: Option<String>,
    tool_json: String,
    positional: Vec<String>,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            workspace: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            home_dir: None,
            wal: None,
            no_wal: false,
            engram: None,
            rung: None,
            provider: std::env::var("ARISTOTELE_PROVIDER").ok(),
            model: std::env::var("ARISTOTELE_MODEL").ok(),
            bind: "127.0.0.1:1337".to_string(),
            tab: "chat".to_string(),
            once: false,
            no_open: false,
            out_dir: None,
            skill: "beehive-session".to_string(),
            doc: "MEMORY.md".to_string(),
            section: "Verified Insights".to_string(),
            non_interactive: false,
            cmd_bin: None,
            cmd_args: Vec::new(),
            tool_name: None,
            tool_json: "{}".to_string(),
            positional: Vec::new(),
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 || matches!(args[1].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if matches!(args[1].as_str(), "-V" | "--version" | "version") {
        println!("aristotele {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let subcmd = args[1].as_str();
    let opts = match parse_flags(&args[2..]) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    let res = match subcmd {
        "verify" => cmd_verify(),
        "bench" => cmd_bench(),
        "setup" => cmd_setup(opts),
        "doctor" => cmd_doctor(opts),
        "providers" => cmd_providers(),
        "ecosystem" => cmd_ecosystem(),
        "memory" => cmd_memory(opts),
        "ask" => cmd_ask(opts),
        "chat" => cmd_chat(opts),
        "tui" => cmd_tui(opts),
        "app" => cmd_app(opts),
        "serve" => cmd_serve(opts),
        "mcp" => cmd_mcp(opts),
        "mcp-call" => cmd_mcp_call(opts),
        "audit" => cmd_audit(opts),
        "hive-rl" => cmd_hive_rl(opts),
        other => Err(format!("unknown subcommand '{other}' (run --help)")),
    };

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn parse_flags(rest: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions::default();
    let mut i = 0usize;
    while i < rest.len() {
        let arg = rest[i].as_str();
        let next_val = |idx: &mut usize, flag: &str| -> Result<String, String> {
            *idx += 1;
            rest.get(*idx)
                .cloned()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match arg {
            "--workspace" => opts.workspace = PathBuf::from(next_val(&mut i, "--workspace")?),
            "--home" => opts.home_dir = Some(PathBuf::from(next_val(&mut i, "--home")?)),
            "--wal" => opts.wal = Some(PathBuf::from(next_val(&mut i, "--wal")?)),
            "--no-wal" => opts.no_wal = true,
            "--engram" => opts.engram = Some(PathBuf::from(next_val(&mut i, "--engram")?)),
            "--rung" => {
                let raw = next_val(&mut i, "--rung")?;
                let v = raw
                    .parse::<u8>()
                    .map_err(|_| format!("invalid rung '{raw}', expected 0..=3"))?;
                opts.rung = Some(
                    CapabilityRung::from_u8(v)
                        .ok_or_else(|| format!("invalid rung '{raw}', expected 0..=3"))?,
                );
            }
            "--provider" => opts.provider = Some(next_val(&mut i, "--provider")?),
            "--model" => opts.model = Some(next_val(&mut i, "--model")?),
            "--bind" => opts.bind = next_val(&mut i, "--bind")?,
            "--tab" => opts.tab = next_val(&mut i, "--tab")?,
            "--once" => opts.once = true,
            "--no-open" => opts.no_open = true,
            "--out" => opts.out_dir = Some(PathBuf::from(next_val(&mut i, "--out")?)),
            "--skill" => opts.skill = next_val(&mut i, "--skill")?,
            "--doc" => opts.doc = next_val(&mut i, "--doc")?,
            "--section" => opts.section = next_val(&mut i, "--section")?,
            "--non-interactive" => opts.non_interactive = true,
            "--cmd" => opts.cmd_bin = Some(next_val(&mut i, "--cmd")?),
            "--arg" => opts.cmd_args.push(next_val(&mut i, "--arg")?),
            "--tool" => opts.tool_name = Some(next_val(&mut i, "--tool")?),
            "--json" => opts.tool_json = next_val(&mut i, "--json")?,
            other if other.starts_with("--") => {
                return Err(format!("unknown flag '{other}'"));
            }
            pos => opts.positional.push(pos.to_string()),
        }
        i += 1;
    }
    Ok(opts)
}

fn effective_home(opts: &CliOptions) -> PathBuf {
    opts.home_dir.clone().unwrap_or_else(resolve_default_home)
}

fn build_runtime_config(opts: &CliOptions, use_default_home: bool) -> Result<RuntimeConfig, String> {
    let home = effective_home(opts);
    let loaded_mem = if use_default_home {
        Some(MemoryStore::open_or_bootstrap(home.clone())?)
    } else {
        None
    };

    let rung = opts
        .rung
        .or_else(|| {
            loaded_mem
                .as_ref()
                .and_then(|m| CapabilityRung::from_u8(m.config.default_rung))
        })
        .unwrap_or(CapabilityRung::Rung1WorkspaceRead);

    let mut cfg = if use_default_home {
        let mut c = RuntimeConfig::for_home_and_workspace(
            Some(home.clone()),
            opts.workspace.clone(),
            rung,
        );
        c.home_dir = Some(home.clone());
        c
    } else {
        RuntimeConfig::for_workspace(opts.workspace.clone(), rung)
    };
    cfg.wal_path = if opts.no_wal {
        None
    } else if opts.wal.is_some() {
        opts.wal.clone()
    } else {
        loaded_mem.as_ref().map(|m| m.default_wal_path())
    };
    cfg.engram_path = opts
        .engram
        .clone()
        .or_else(|| loaded_mem.as_ref().map(|m| m.default_engram_path()));
    cfg.coop_base_url = opts.provider.clone();
    cfg.coop_model = opts.model.clone();
    cfg.coop_api_key = std::env::var("OPENAI_API_KEY").ok();
    Ok(cfg)
}

fn cmd_setup(opts: CliOptions) -> Result<(), String> {
    let home = effective_home(&opts);
    let mut store = MemoryStore::open_or_bootstrap(home.clone())?;

    if let Some(ref p) = opts.provider {
        store.config.primary_provider = p.clone();
    } else if !opts.non_interactive {
        let detected = detect_available_providers();
        if let Some(first_ext) = detected
            .iter()
            .find(|p| p.available && p.id != "kolibry")
        {
            store.config.primary_provider = first_ext.id.to_string();
            store.config.default_model = first_ext.default_model.to_string();
            store.config.default_rung = CapabilityRung::Rung3ExternalNet as u8;
        }
    }
    if let Some(ref m) = opts.model {
        store.config.default_model = m.clone();
    }
    if let Some(r) = opts.rung {
        store.config.default_rung = r as u8;
    }
    store.save_config()?;

    let hw = KolibryEngine::hardware_profile();
    let hw_label = format!("{}/{} {}", hw.os, hw.arch, hw.cpu_isa);
    let m8_path = store.export_aye_consciousness_m8(&home, "genesis", 0, &hw_label)?;

    println!("Aristotele v{} Setup Complete", env!("CARGO_PKG_VERSION"));
    println!("  Home directory:   {}", home.display());
    println!("  Default memory:   {}, USER.md, SOUL.md", home.join("MEMORY.md").display());
    println!("  Safety policy:    {}", home.join("policy.json").display());
    println!("  Smart-Tree sync:  {}", m8_path.display());
    println!(
        "  Primary provider: {} (model={}, rung={})",
        store.config.primary_provider, store.config.default_model, store.config.default_rung
    );
    cmd_verify()
}

fn cmd_doctor(opts: CliOptions) -> Result<(), String> {
    let hw = KolibryEngine::hardware_profile();
    let home = effective_home(&opts);
    println!("Aristotele Doctor (v{})", env!("CARGO_PKG_VERSION"));
    println!(
        "  Platform:  os={} arch={} cpu={} gpu={} (metal={}) threads={}",
        hw.os, hw.arch, hw.cpu_isa, hw.gpu_backend, hw.metal_active, hw.cpu_threads
    );
    println!(
        "  Home dir:  {} ({})",
        home.display(),
        if home.join("config.json").exists() {
            "initialized"
        } else {
            "not initialized yet (run `aristotele setup`)"
        }
    );
    let wal = opts.wal.clone().unwrap_or_else(|| home.join("sessions").join("default.wal"));
    if wal.exists() {
        let mut cfg = build_runtime_config(&opts, home.join("config.json").exists())?;
        if opts.wal.is_none() {
            cfg.secret_key = resolve_sovereign_key(Some(&home), &opts.workspace);
        }
        match audit_wal_file(&wal, &cfg.secret_key) {
            Ok((entries, sum)) => println!(
                "  WAL audit: OK ({} events, {} collapses, {} refused)",
                entries.len(),
                sum.collapse_count,
                sum.refused_ops
            ),
            Err(e) => println!("  WAL audit: WARN ({e})"),
        }
    } else {
        println!("  WAL audit: clean (no WAL file yet at {})", wal.display());
    }

    let provs = detect_available_providers();
    let ready_provs: Vec<&str> = provs
        .iter()
        .filter(|p| p.available)
        .map(|p| p.id)
        .collect();
    println!(
        "  Providers: {}/{} ready [{}]",
        ready_provs.len(),
        provs.len(),
        ready_provs.join(", ")
    );

    let eco = probe_ecosystem();
    let wired: Vec<String> = eco
        .iter()
        .filter(|e| e.in_process || e.detected_binary.is_some())
        .map(|e| {
            if let Some(ref b) = e.detected_binary {
                format!("{} (bin: {})", e.name, b.display())
            } else {
                format!("{} (in-process)", e.name)
            }
        })
        .collect();
    println!("  8b-is:     {}/{} active:", wired.len(), eco.len());
    for item in wired {
        println!("             - {item}");
    }
    Ok(())
}

fn cmd_providers() -> Result<(), String> {
    println!("Aristotele Universal Providers (4 Transports: Local / HTTP / Cloud HTTPS / CLI Bridges):");
    for p in detect_available_providers() {
        let badge = if p.available { "READY " } else { "idle  " };
        println!(
            "  [{badge}] {:<12} {:<18} model={:<34} | {}",
            p.id, p.dialect, p.default_model, p.detail
        );
    }
    Ok(())
}

fn cmd_ecosystem() -> Result<(), String> {
    println!("Aristotele x 8b-is & Sovereign Rust Ecosystem:");
    for e in probe_ecosystem() {
        let status = if let Some(ref b) = e.detected_binary {
            format!("bin: {}", b.display())
        } else if e.in_process {
            "compiled-in".to_string()
        } else {
            "available-to-install".to_string()
        };
        println!("  - {:<24} [{:<19}] {}", e.name, status, e.role);
        println!("      {} | {}", e.repo, e.mcp_hint);
    }
    Ok(())
}

fn cmd_memory(opts: CliOptions) -> Result<(), String> {
    let home = effective_home(&opts);
    let store = MemoryStore::open_or_bootstrap(home)?;
    let sub = opts.positional.first().map(String::as_str).unwrap_or("show");
    match sub {
        "show" => {
            let content = store.read_doc(&opts.doc)?;
            println!("{content}");
            Ok(())
        }
        "add" => {
            let note = opts.positional[1..].join(" ");
            let p = store.append_memory(&opts.section, &note)?;
            println!("Appended to {}", p.display());
            Ok(())
        }
        "search" => {
            let query = opts.positional[1..].join(" ");
            if query.is_empty() {
                return Err("usage: aristotele memory search <query>".to_string());
            }
            let hits = store.search_memory(&query);
            if hits.is_empty() {
                println!("no memory matches for '{query}'");
            } else {
                for h in hits {
                    println!("{h}");
                }
            }
            Ok(())
        }
        other => Err(format!(
            "unknown memory action '{other}' (expected show, add <note>, search <query>)"
        )),
    }
}

fn cmd_verify() -> Result<(), String> {
    let hw = KolibryEngine::hardware_profile();
    println!(
        "Aristotele v{} | os={} arch={} cpu_isa={} gpu={} metal_active={} threads={}",
        env!("CARGO_PKG_VERSION"),
        hw.os,
        hw.arch,
        hw.cpu_isa,
        hw.gpu_backend,
        hw.metal_active,
        hw.cpu_threads
    );

    let h = blake3_hash(b"abc");
    let expected_abc = "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85";
    let got_hex = hex_encode(&h);
    if got_hex != expected_abc {
        return Err(format!("BLAKE3 vector mismatch: {got_hex} != {expected_abc}"));
    }
    println!("[ok] BLAKE3-256 reference vector verified");

    let key = [0x62u8; 32];
    let mut frame = seal_audit_frame_64b(
        &key,
        FrameParams {
            op: SpherepopOp::Collapse,
            worker_mask: WORKER_LATENT | WORKER_ENGRAM,
            origin_gen: GEN_DIRECT,
            toss_freedom: 1,
            scale_q8: 256,
            bfp64_fold: 0xDEAD_BEEF,
            parent_sphist: [0u8; 24],
        },
    );
    if !verify_audit_frame_64b(&key, &frame) {
        return Err("0x62 frame verification failed".to_string());
    }
    frame.gate_magic = 0x00;
    if verify_audit_frame_64b(&key, &frame) {
        return Err("tampered 0x62 frame accepted unexpectedly".to_string());
    }
    println!("[ok] 0x62 AuditFrame64 (64-byte) + MAC tamper rejection verified");

    let mut coord = BeeHiveCoordinator::<16>::new();
    let tok = mint_capability(&key, 1, CapabilityRung::Rung1WorkspaceRead, b"*", 0);
    let ok = coord.deliberate(
        &key,
        &DeliberationRequest {
            prompt: "verify beehive",
            required_rung: CapabilityRung::Rung1WorkspaceRead,
            scope: b"verify",
            token: &tok,
            now_epoch_s: 100,
            timestamp_ms: 100,
            has_coop_llm: false,
            external_engram_hit: false,
        },
    );
    if !matches!(ok.status, DeliberationStatus::Collapsed) || ok.toss_steps_run != 9 {
        return Err("F_TOSS 9-step schedule failed at step 9".to_string());
    }
    let world_before = coord.ledger().world_state_hash();
    let ref_out = coord.deliberate(
        &key,
        &DeliberationRequest {
            prompt: "run_command",
            required_rung: CapabilityRung::Rung2ToolExec,
            scope: b"run_command",
            token: &tok,
            now_epoch_s: 101,
            timestamp_ms: 101,
            has_coop_llm: false,
            external_engram_hit: false,
        },
    );
    if !matches!(ref_out.status, DeliberationStatus::Refused(_))
        || coord.ledger().world_state_hash() != world_before
    {
        return Err("SPHIST/1 REFUSE invariant failed".to_string());
    }
    let empty_out = coord.deliberate(
        &key,
        &DeliberationRequest {
            prompt: "   ",
            required_rung: CapabilityRung::Rung2ToolExec,
            scope: b"run_command",
            token: &tok,
            now_epoch_s: 102,
            timestamp_ms: 102,
            has_coop_llm: false,
            external_engram_hit: false,
        },
    );
    if !matches!(empty_out.status, DeliberationStatus::NoAdmissibleCandidate { .. })
        || empty_out.final_frame.toss_freedom != 0
        || coord.ledger().world_state_hash() != world_before
    {
        return Err("F_TOSS universal refusal invariant failed".to_string());
    }
    println!("[ok] Heuristic F_TOSS [8..1] + universal refusal (freedom=0) + REFUSE state hash invariant verified");

    let probe = KolibryEngine::eval_ternary_pack5_probe(128, 512, 0x2026_0062)?;
    println!(
        "[ok] kolibry 1.6-bpw pack5 128x512 parity: cpu_2bit={:.2}us cpu_pack5={:.2}us gpu_pack5={:?}us max_err={:.5}",
        probe.cpu_ternary_us, probe.cpu_pack5_us, probe.gpu_pack5_us, probe.parity_max_err
    );
    let maple = KolibryEngine::eval_maple_moe_probe(256, 256, 0x27000)?;
    println!(
        "[ok] Maple 20B-A1B ternary MoE ({}/{} experts, SWA-512 {}:{} = {}:{}, TQ1_0/TQ2_0/pack5) parity: max_err={:.5}",
        maple.active_experts,
        maple.total_experts,
        maple.swa_layers,
        maple.global_layers,
        maple.swa_layers / 6,
        maple.global_layers / 6,
        maple.parity_max_err
    );
    Ok(())
}

fn cmd_bench() -> Result<(), String> {
    let hw = KolibryEngine::hardware_profile();
    println!(
        "Aristotele v{} Sovereign Benchmark | {}/{} | CPU={} | GPU={} (metal={})",
        env!("CARGO_PKG_VERSION"),
        hw.os,
        hw.arch,
        hw.cpu_isa,
        hw.gpu_backend,
        hw.metal_active
    );

    let key = [0x42u8; 32];
    let n_seals = 50_000usize;
    let t0 = Instant::now();
    let mut fold = 0x1234_5678_9ABC_DEF0u64;
    for i in 0..n_seals {
        let f = seal_audit_frame_64b(
            &key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask: WORKER_LATENT | WORKER_ENGRAM,
                origin_gen: GEN_DIRECT,
                toss_freedom: 1,
                scale_q8: 64,
                bfp64_fold: fold.wrapping_add(i as u64),
                parent_sphist: [0u8; 24],
            },
        );
        fold ^= f.witness_seal[0] as u64;
    }
    let seal_sec = t0.elapsed().as_secs_f64();
    println!(
        "  0x62 Wire Seals:      {} frames in {:.2} ms ({:.0} frames/s, sink={fold})",
        n_seals,
        seal_sec * 1e3,
        n_seals as f64 / seal_sec
    );

    let mut engram = EngramTable::<256, 8>::new();
    engram.insert(b"inspect Cargo.toml workspace status", 0, [0x62u8; 24]);
    let n_lookups = 20_000usize;
    let t1 = Instant::now();
    let mut hits = 0usize;
    for _ in 0..n_lookups {
        if engram.lookup(b"Inspect cargo.toml workspace status").is_some() {
            hits += 1;
        }
    }
    let lookup_us = t1.elapsed().as_secs_f64() * 1e6 / n_lookups as f64;
    println!("  O(1) Engram Lookup:   {hits}/{n_lookups} hits, {:.3} us/lookup", lookup_us);

    let mut coord = BeeHiveCoordinator::<4096>::new();
    let tok = mint_capability(&key, 1, CapabilityRung::Rung2ToolExec, b"*", 0);
    let n_rounds = 1_000usize;
    let t2 = Instant::now();
    for i in 0..n_rounds {
        let out = coord.deliberate(
            &key,
            &DeliberationRequest {
                prompt: "read workspace kolibry pack5 file",
                required_rung: CapabilityRung::Rung1WorkspaceRead,
                scope: b"read_file",
                token: &tok,
                now_epoch_s: 1000,
                timestamp_ms: i as u64,
                has_coop_llm: false,
                external_engram_hit: false,
            },
        );
        if !matches!(out.status, DeliberationStatus::Collapsed) {
            return Err("deliberation bench failed".to_string());
        }
    }
    let delib_us = t2.elapsed().as_secs_f64() * 1e6 / n_rounds as f64;
    println!(
        "  F_TOSS 9-step Route:  {n_rounds} rounds, {:.2} us/deliberation (events={})",
        delib_us,
        coord.ledger().len()
    );

    let probe = KolibryEngine::eval_ternary_pack5_probe(1024, 4096, 0xCAFE_6200)?;
    println!(
        "  Kolibry 1024x4096:    pack5={} KiB | CPU 2-bit={:.1} us | CPU pack5={:.1} us | GPU pack5={:?} us | max_err={:.5}",
        probe.pack5_bytes / 1024,
        probe.cpu_ternary_us,
        probe.cpu_pack5_us,
        probe.gpu_pack5_us,
        probe.parity_max_err
    );
    let maple = KolibryEngine::eval_maple_moe_probe(1024, 512, 0x27000)?;
    println!(
        "  Maple 20B-A1B (8/256): pack5={} KiB vs TQ1_0={} KiB vs TQ2_0={} KiB vs FP16={} KiB | CPU pack5={:.1} us | 2-bit={:.1} us | max_err={:.5}",
        maple.pack5_bytes / 1024,
        maple.tq1_0_bytes / 1024,
        maple.tq2_0_bytes / 1024,
        maple.fp16_bytes / 1024,
        maple.cpu_pack5_us,
        maple.cpu_2bit_us,
        maple.parity_max_err
    );
    Ok(())
}

fn cmd_ask(opts: CliOptions) -> Result<(), String> {
    if opts.positional.is_empty() {
        return Err("usage: aristotele ask \"<prompt>\" [flags]".to_string());
    }
    let prompt = opts.positional.join(" ");
    let cfg = build_runtime_config(&opts, true)?;
    let rt = AristoteleRuntime::open(cfg)?;
    let res = rt.handle_session_chat(None, &prompt, None)?;

    println!("{}", res.turn.reply);
    if std::env::var("ARISTOTELE_DEV").is_ok_and(|v| v == "1") {
        println!(
            "\n[provider={} | band={} | workers={} | engram_hit={} | {} us | witness={}]",
            res.turn.provider_used,
            res.turn.winning_band,
            format_worker_mask(res.turn.worker_mask),
            res.turn.engram_hit,
            res.turn.latency_us,
            hex_encode(&res.turn.frame.witness_seal)
        );
    }
    Ok(())
}

fn cmd_chat(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts, true)?;
    let rt = AristoteleRuntime::open(cfg)?;
    let hw = AristoteleRuntime::hardware_profile();
    println!(
        "Aristotele v{} REPL ({}/{}, cpu={}, gpu={}, max_rung={})",
        env!("CARGO_PKG_VERSION"),
        hw.os,
        hw.arch,
        hw.cpu_isa,
        hw.gpu_backend,
        rt.session_token().max_rung.as_str()
    );
    println!("Commands: /tools | /tool <name> <json> | /memory | /remember <note> | /providers | /ecosystem | /promote <p> => <r> | /status | /quit");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut line = String::new();
    let mut active_sid: Option<String> = None;
    loop {
        print!("aristotele> ");
        stdout.flush().map_err(|e| format!("flush failed: {e}"))?;
        line.clear();
        let n = stdin
            .lock()
            .read_line(&mut line)
            .map_err(|e| format!("stdin read failed: {e}"))?;
        if n == 0 {
            break;
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if matches!(input, "/quit" | "/exit") {
            break;
        }
        if input == "/status" {
            let sum = rt.sphist_summary()?;
            println!(
                "events={} committed={} refused={} collapses={} engrams={} memory={} audit_head={}",
                sum.events,
                sum.committed_ops,
                sum.refused_ops,
                sum.collapse_count,
                rt.engram_count(),
                rt.has_memory_store(),
                hex_encode(&sum.audit_head)
            );
            continue;
        }
        if input == "/memory" {
            println!("{}", rt.read_memory_doc("MEMORY.md")?);
            continue;
        }
        if let Some(note) = input.strip_prefix("/remember ") {
            let p = rt.append_memory_note("Verified Insights", note)?;
            println!("Saved to {}", p.display());
            continue;
        }
        if input == "/providers" {
            cmd_providers()?;
            continue;
        }
        if input == "/ecosystem" {
            cmd_ecosystem()?;
            continue;
        }
        if input == "/tools" {
            for t in aristotele_ayefire::BUILTIN_TOOLS {
                println!("  {:<16} [{}] {}", t.name, t.required_rung.as_str(), t.description);
            }
            continue;
        }
        if let Some(rest) = input.strip_prefix("/tool ") {
            let mut parts = rest.splitn(2, ' ');
            let tname = parts.next().unwrap_or("").trim();
            let raw_args = parts.next().unwrap_or("{}").trim();
            let args = JsonValue::parse(if raw_args.is_empty() { "{}" } else { raw_args })
                .map_err(|e| format!("invalid JSON tool args: {e}"))?;
            let res = rt.invoke_tool(tname, &args, None)?;
            println!(
                "[{} | witness={}]\n{}",
                if res.allowed { "ALLOWED" } else { "REFUSED" },
                hex_encode(&res.witness_seal),
                res.output
            );
            continue;
        }
        if let Some(rest) = input.strip_prefix("/promote ") {
            if let Some((p, r)) = rest.split_once("=>") {
                let seal = rt.promote_engram(p.trim(), r.trim(), "repl-promoted")?;
                println!("Promoted into O(1) Engram table (witness={})", hex_encode(&seal));
            } else {
                println!("usage: /promote <prompt> => <response>");
            }
            continue;
        }

        let res = rt.handle_session_chat(active_sid.as_deref(), input, None)?;
        active_sid = Some(res.session.id.clone());
        println!("\n{}", res.turn.reply);
        if let Some(ref saved) = res.reply_message.memory_saved {
            println!("  [Remembered: {saved}]");
        }
        if std::env::var("ARISTOTELE_DEV").is_ok_and(|v| v == "1") {
            println!(
                "[provider={} band={} workers={} engram_hit={} {}us witness={}]",
                res.turn.provider_used,
                res.turn.winning_band,
                format_worker_mask(res.turn.worker_mask),
                res.turn.engram_hit,
                res.turn.latency_us,
                hex_encode(&res.turn.frame.witness_seal)
            );
        }
        println!();
    }
    Ok(())
}

fn cmd_tui(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts, true)?;
    let rt = AristoteleRuntime::open(cfg)?;
    let initial = TuiTab::from_name(&opts.tab).ok_or_else(|| {
        format!(
            "unknown --tab '{}' (expected chat, providers, integrations, connectors, memory, settings)",
            opts.tab
        )
    })?;
    run_tui(&rt, initial, opts.once)
}

fn cmd_app(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts, true)?;
    let max_rung = cfg.max_rung;
    let rt = Arc::new(AristoteleRuntime::open(cfg)?);
    let mut handle =
        spawn_http_server(Arc::clone(&rt), &opts.bind).map_err(|e| format!("HTTP bind failed: {e}"))?;
    let url = format!("http://{}/", handle.addr);
    let hw = AristoteleRuntime::hardware_profile();
    println!(
        "Aristotele v{} Studio WebApp running at {url} ({}/{}, cpu={}, max_rung={})",
        env!("CARGO_PKG_VERSION"),
        hw.os,
        hw.arch,
        hw.cpu_isa,
        max_rung.as_str()
    );
    if !opts.no_open {
        open_in_os_browser(&url);
    }
    if opts.once {
        handle.stop();
        return Ok(());
    }
    println!("Press Ctrl+C to stop server.");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

fn open_in_os_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let _ = url;
}

fn cmd_serve(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts, true)?;
    let max_rung = cfg.max_rung;
    let rt = Arc::new(AristoteleRuntime::open(cfg)?);
    let hw = AristoteleRuntime::hardware_profile();
    println!(
        "Aristotele v{} AyeFire Server listening on http://{} ({}/{}, cpu={}, gpu={}, max_rung={})",
        env!("CARGO_PKG_VERSION"),
        opts.bind,
        hw.os,
        hw.arch,
        hw.cpu_isa,
        hw.gpu_backend,
        max_rung.as_str()
    );
    println!("Routes: GET / (Console) | /health | /v1/models | POST /v1/chat/completions | POST /v1/messages | POST /mcp | /.well-known/agent.json | POST /a2a | /v1/providers | /v1/memory | /v1/ecosystem | /v1/webhook | /v1/sphist | /v1/engram");
    serve_http(rt, &opts.bind).map_err(|e| format!("HTTP server error: {e}"))
}

fn cmd_mcp(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts, true)?;
    let rt = AristoteleRuntime::open(cfg)?;
    run_mcp_stdio(&rt).map_err(|e| format!("MCP stdio error: {e}"))
}

fn cmd_mcp_call(opts: CliOptions) -> Result<(), String> {
    let bin = opts
        .cmd_bin
        .as_deref()
        .ok_or_else(|| "usage: aristotele mcp-call --cmd <binary> [--arg <a>]* --tool <name> [--json <obj>]".to_string())?;
    let tool = opts
        .tool_name
        .as_deref()
        .ok_or_else(|| "missing --tool <name>".to_string())?;

    let rung = opts.rung.unwrap_or(CapabilityRung::Rung1WorkspaceRead);
    let mut cfg = build_runtime_config(&opts, false)?;
    cfg.max_rung = rung;
    let key = cfg.secret_key;
    let tok = mint_capability(&key, 1, rung, b"*", 0);

    let mut coord = BeeHiveCoordinator::<8>::new();
    let delib = coord.deliberate(
        &key,
        &DeliberationRequest {
            prompt: tool,
            required_rung: CapabilityRung::Rung2ToolExec,
            scope: tool.as_bytes(),
            token: &tok,
            now_epoch_s: 0,
            timestamp_ms: 0,
            has_coop_llm: false,
            external_engram_hit: false,
        },
    );
    if let Some(ref wal_path) = opts.wal {
        let mut wal = aristotele_spherepop::wal::SphistWal::open_or_create(wal_path)
            .map_err(|e| format!("WAL error: {e}"))?;
        for rec in delib.emitted_records[..delib.emitted_count]
            .iter()
            .flatten()
        {
            let payload = match rec.frame.op {
                SpherepopOp::Refuse => match delib.status {
                    DeliberationStatus::Refused(r) => r.reason_str().as_bytes(),
                    DeliberationStatus::NoAdmissibleCandidate { reason } => reason.as_bytes(),
                    _ => b"refused",
                },
                _ => tool.as_bytes(),
            };
            wal.append_entry(rec, payload)
                .map_err(|e| format!("WAL append error: {e}"))?;
        }
    }

    match delib.status {
        DeliberationStatus::Refused(refusal) => {
            return Err(format!(
                "REFUSE external MCP tool '{tool}': {} (pass --rung 2 or --rung 3 to authorize)",
                refusal.reason_str()
            ));
        }
        DeliberationStatus::NoAdmissibleCandidate { reason } => {
            return Err(format!("REFUSE external MCP tool '{tool}': {reason}"));
        }
        DeliberationStatus::LedgerError(err) => {
            return Err(format!("SPHIST/1 ledger error: {err:?}"));
        }
        DeliberationStatus::Collapsed => {}
    }

    let args_val = JsonValue::parse(&opts.tool_json)
        .map_err(|e| format!("invalid --json arguments: {e}"))?;
    let mut client = McpStdioClient::connect(bin, &opts.cmd_args)?;
    let res = client.call_tool(tool, args_val)?;
    println!(
        "{}",
        JsonValue::obj(vec![
            ("tool", JsonValue::Str(tool.to_string())),
            (
                "witness_seal",
                JsonValue::Str(hex_encode(&delib.final_frame.witness_seal)),
            ),
            ("result", res),
        ])
        .to_json_string()
    );
    Ok(())
}

fn cmd_audit(opts: CliOptions) -> Result<(), String> {
    let wal_path = opts
        .positional
        .first()
        .map(PathBuf::from)
        .or(opts.wal.clone())
        .unwrap_or_else(|| effective_home(&opts).join("sessions").join("default.wal"));
    let mut cfg = build_runtime_config(&opts, false)?;
    if opts.positional.is_empty() && opts.wal.is_none() {
        cfg.secret_key = resolve_sovereign_key(Some(&effective_home(&opts)), &opts.workspace);
    }
    let (entries, summary) = audit_wal_file(&wal_path, &cfg.secret_key)?;
    println!(
        "SPHIST/1 AUDIT VERIFIED: path={} events={} committed={} refused={} collapses={} origin_g0={}",
        wal_path.display(),
        entries.len(),
        summary.committed_ops,
        summary.refused_ops,
        summary.collapse_count,
        summary.origin_zero_collapses
    );
    println!("  audit_head:       {}", hex_encode(&summary.audit_head));
    println!(
        "  world_state_hash: {}",
        hex_encode(&summary.world_state_hash)
    );
    Ok(())
}

fn cmd_hive_rl(opts: CliOptions) -> Result<(), String> {
    let wal_path = opts
        .wal
        .clone()
        .or_else(|| opts.positional.first().map(PathBuf::from))
        .unwrap_or_else(|| effective_home(&opts).join("sessions").join("default.wal"));
    let out_dir = opts
        .out_dir
        .clone()
        .unwrap_or_else(|| effective_home(&opts).join("skills").join(&opts.skill));

    let mut cfg = build_runtime_config(&opts, false)?;
    if opts.positional.is_empty() && opts.wal.is_none() {
        cfg.secret_key = resolve_sovereign_key(Some(&effective_home(&opts)), &opts.workspace);
    }
    let (entries, summary) = audit_wal_file(&wal_path, &cfg.secret_key)?;
    if summary.origin_zero_collapses == 0 {
        return Err(
            "WAL contains zero direct-execution (origin_gen == 0) collapsed entries eligible for compaction"
                .to_string(),
        );
    }

    let mut prompt_acc = String::new();
    let mut logs_acc = String::new();
    let mut tools_acc = String::new();
    let mut collapsed_ok = false;

    for e in &entries {
        if e.record.frame.origin_gen != 0 {
            continue;
        }
        let text = String::from_utf8_lossy(&e.payload);
        match e.record.frame.op {
            SpherepopOp::Bind => {
                tools_acc.push_str(&format!("bind scope={} seq={}\n", text, e.record.seq));
            }
            SpherepopOp::Pop => {
                if prompt_acc.is_empty() {
                    prompt_acc = text.into_owned();
                } else {
                    logs_acc.push_str(&format!("pop seq={} payload={}\n", e.record.seq, text));
                }
            }
            SpherepopOp::Collapse => {
                collapsed_ok = true;
                logs_acc.push_str(&format!(
                    "collapse seq={} witness={} ok exit_code=0 0x62 SPHIST/1\n",
                    e.record.seq,
                    hex_encode(&e.record.frame.witness_seal)
                ));
            }
            SpherepopOp::Refuse => {
                logs_acc.push_str(&format!("refuse seq={} world_invariant_ok\n", e.record.seq));
            }
        }
    }

    if prompt_acc.is_empty() {
        prompt_acc = opts.skill.clone();
    }

    let ep = TraceEpisode {
        episode_id: summary.collapse_count,
        origin_gen: 0,
        witness_valid: collapsed_ok,
        exit_code: 0,
        prompt: &prompt_acc,
        logs: &logs_acc,
        tool_calls: &tools_acc,
        reasoning: "",
    };
    let compacted =
        compact_episode(&ep).map_err(|e| format!("trace compaction provenance rejection: {e:?}"))?;
    let (skill_path, cap_path) = export_hive_rl_bundle(
        &out_dir,
        &cfg.secret_key,
        &opts.skill,
        &compacted,
        summary.audit_head,
    )
    .map_err(|e| format!("failed exporting HIVE-RL bundle: {e}"))?;

    let cap_bytes =
        std::fs::read(&cap_path).map_err(|e| format!("failed reading capsule: {e}"))?;
    let hdr = verify_ospop_capsule(&cfg.secret_key, &cap_bytes)
        .map_err(|e| format!("capsule verification error: {e:?}"))?;

    println!(
        "HIVE-RL synthesized verified bundle ({} -> {} bytes compacted):",
        compacted.metrics.raw_bytes, compacted.metrics.kept_bytes
    );
    println!("  SKILL.md:          {}", skill_path.display());
    println!("  trajectories.jsonl: {}", out_dir.join("trajectories.jsonl").display());
    println!(
        "  Capsule:           {} ({} bytes, {}x{} pack5, witness={})",
        cap_path.display(),
        cap_bytes.len(),
        hdr.rows,
        hdr.cols,
        hex_encode(&hdr.frame.witness_seal)
    );
    let _ = SphistError::AuditHeadMismatch;
    Ok(())
}

fn print_help() {
    println!(
        "aristotele {} — Sovereign OS-Agnostic Local AI Assistant

USAGE:
  aristotele setup [FLAGS]                Bootstrap ~/.aristotele memory, config, policy & .aye_consciousness.m8
  aristotele doctor [FLAGS]               Check hardware, memory, WAL, providers, and wired 8b-is projects
  aristotele providers                    List all 24 supported local, LAN, HTTPS & CLI subscription providers
  aristotele ecosystem                    Show status & MCP/CLI wiring for 8b-is repositories
  aristotele memory [show|add <note>|search <q>]
                                          Inspect, append to, or search MEMORY.md / USER.md / SOUL.md / skills
  aristotele verify                       Verify BLAKE3, 0x62 AuditFrame64 MAC, heuristic F_TOSS + refusal, and Kolibry parity
  aristotele bench                        Benchmark 0x62 frames, O(1) Engram, heuristic F_TOSS, and 1.60-bpw pack5
  aristotele ask \"<prompt>\" [FLAGS]       Execute single local routing turn
  aristotele chat [FLAGS]                 Interactive terminal chat REPL
  aristotele tui [--tab <name>] [--once] [FLAGS]
                                          Launch clean 6-tab ANSI TUI (Chat/Providers/Integrations/Connectors/Memory/Settings)
  aristotele app [--bind 127.0.0.1:1337] [--no-open] [FLAGS]
                                          Start Studio WebApp UI & open it in your browser
  aristotele serve [--bind 127.0.0.1:1337] [FLAGS]
                                          Start WebApp + OpenAI + Anthropic + MCP + A2A HTTP server
  aristotele mcp [FLAGS]                  Start stdio MCP JSON-RPC 2.0 server
  aristotele mcp-call --cmd <bin> [--arg <a>]* --tool <name> [--json <obj>] [FLAGS]
                                          Connect to an external stdio MCP server & invoke a tool
  aristotele audit [sphist.wal]           Replay & verify local MACs/hashes in a SPHIST/1 WAL file
  aristotele hive-rl [--wal <p>] [--out <dir>] [--skill <name>]
                                          Compact gen=0 WAL traces into SKILL.md, .ospop (1.60-bpw) & ShareGPT JSONL

FLAGS:
  --home <dir>            Aristotele state directory (default: $ARISTOTELE_HOME or ~/.aristotele)
  --workspace <dir>       Workspace root jail (default: current directory)
  --wal <path>            SPHIST/1 WAL path (default: <home>/sessions/default.wal)
  --no-wal                Run stateless without reading/writing a WAL file
  --engram <path>         O(1) Engram TSV path (default: <home>/sessions/engram.tsv)
  --rung <0..3>           honest-auth capability rung (default from config.json or 1 = Rung1WorkspaceRead)
  --provider <id|url>     Provider preset (ollama, osaurus, openai, anthropic, gemini, openrouter, cli:claude, ...) or http(s):// URL
  --model <name>          Model name passed to provider",
        env!("CARGO_PKG_VERSION")
    );
}
