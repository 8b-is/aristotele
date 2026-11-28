//! `aristotele`: Sovereign OS-agnostic BeeHive Assistant CLI, OpenAI daemon & bidirectional MCP host.

use aristotele_ayefire::{
    AristoteleRuntime, JsonValue, McpStdioClient, RuntimeConfig, audit_wal_file,
    format_worker_mask, hex_encode, run_mcp_stdio, serve_http,
};
use aristotele_beehive::{BeeHiveCoordinator, DeliberationRequest, DeliberationStatus, EngramTable};
use aristotele_engine::KolibryEngine;
use aristotele_hiverl::{
    TraceEpisode, compact_episode, export_hive_rl_bundle, verify_ospop_capsule,
};
use aristotele_spherepop::{
    CapabilityRung, FrameParams, SpherepopOp, SphistError, WORKER_ENGRAM, WORKER_LATENT,
    blake3_hash, mint_capability, seal_litany_wire_64b, verify_litany_wire_64b,
};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

struct CliOptions {
    workspace: PathBuf,
    wal: Option<PathBuf>,
    engram: Option<PathBuf>,
    rung: CapabilityRung,
    provider: Option<String>,
    model: Option<String>,
    bind: String,
    out_dir: Option<PathBuf>,
    skill: String,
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
            wal: None,
            engram: None,
            rung: CapabilityRung::Rung1WorkspaceRead,
            provider: std::env::var("ARISTOTELE_PROVIDER").ok(),
            model: std::env::var("ARISTOTELE_MODEL").ok(),
            bind: "127.0.0.1:1337".to_string(),
            out_dir: None,
            skill: "beehive-session".to_string(),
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
        "ask" => cmd_ask(opts),
        "chat" => cmd_chat(opts),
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
            "--wal" => opts.wal = Some(PathBuf::from(next_val(&mut i, "--wal")?)),
            "--engram" => opts.engram = Some(PathBuf::from(next_val(&mut i, "--engram")?)),
            "--rung" => {
                let raw = next_val(&mut i, "--rung")?;
                let v = raw
                    .parse::<u8>()
                    .map_err(|_| format!("invalid rung '{raw}', expected 0..=3"))?;
                opts.rung = CapabilityRung::from_u8(v)
                    .ok_or_else(|| format!("invalid rung '{raw}', expected 0..=3"))?;
            }
            "--provider" => opts.provider = Some(next_val(&mut i, "--provider")?),
            "--model" => opts.model = Some(next_val(&mut i, "--model")?),
            "--bind" => opts.bind = next_val(&mut i, "--bind")?,
            "--out" => opts.out_dir = Some(PathBuf::from(next_val(&mut i, "--out")?)),
            "--skill" => opts.skill = next_val(&mut i, "--skill")?,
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

fn build_runtime_config(opts: &CliOptions) -> RuntimeConfig {
    let mut cfg = RuntimeConfig::for_workspace(opts.workspace.clone(), opts.rung);
    cfg.wal_path = opts.wal.clone();
    cfg.engram_path = opts.engram.clone();
    cfg.coop_base_url = opts.provider.clone();
    cfg.coop_model = opts.model.clone();
    cfg.coop_api_key = std::env::var("OPENAI_API_KEY").ok();
    cfg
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

    // 1. BLAKE3 vector check
    let h = blake3_hash(b"abc");
    let expected_abc = "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85";
    let got_hex = hex_encode(&h);
    if got_hex != expected_abc {
        return Err(format!("BLAKE3 vector mismatch: {got_hex} != {expected_abc}"));
    }
    println!("[ok] BLAKE3-256 reference vector verified");

    // 2. 0x62 BeehiveLitanyFrame64 seal + tamper check
    let key = [0x62u8; 32];
    let mut frame = seal_litany_wire_64b(
        &key,
        FrameParams {
            op: SpherepopOp::Collapse,
            worker_mask: WORKER_LATENT | WORKER_ENGRAM,
            origin_gen: 0,
            toss_freedom: 1,
            scale_q16: 256,
            bfp64_fold: 0xDEAD_BEEF,
            parent_sphist: [0u8; 24],
        },
    );
    if !verify_litany_wire_64b(&key, &frame) {
        return Err("0x62 frame verification failed".to_string());
    }
    frame.gate_magic = 0x00;
    if verify_litany_wire_64b(&key, &frame) {
        return Err("tampered 0x62 frame accepted unexpectedly".to_string());
    }
    println!("[ok] 0x62 BeehiveLitanyFrame64 (64-byte) + MAC tamper rejection verified");

    // 3. F_TOSS 9-step coordinator & REFUSE invariance check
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
        return Err("F_TOSS 9-step deliberation failed to collapse at step 9".to_string());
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
    println!("[ok] F_TOSS [8,7,6,5,4,4,3,2,1] + REFUSE world-state invariance verified");

    // 4. Kolibry CPU ASM + Metal GPU pack5 parity probe
    let probe = KolibryEngine::eval_ternary_pack5_probe(128, 512, 0x2026_0062)?;
    println!(
        "[ok] kolibry 1.6-bpw pack5 128x512 parity: cpu_2bit={:.2}us cpu_pack5={:.2}us gpu_pack5={:?}us max_err={:.5}",
        probe.cpu_ternary_us, probe.cpu_pack5_us, probe.gpu_pack5_us, probe.parity_max_err
    );
    Ok(())
}

fn cmd_bench() -> Result<(), String> {
    let hw = KolibryEngine::hardware_profile();
    println!(
        "Aristotele Sovereign Benchmark | {}/{} | CPU={} | GPU={} (metal={})",
        hw.os, hw.arch, hw.cpu_isa, hw.gpu_backend, hw.metal_active
    );

    // 1. 0x62 Wire sealing throughput
    let key = [0x42u8; 32];
    let n_seals = 50_000usize;
    let t0 = Instant::now();
    let mut fold = 0x1234_5678_9ABC_DEF0u64;
    for i in 0..n_seals {
        let f = seal_litany_wire_64b(
            &key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask: WORKER_LATENT | WORKER_ENGRAM,
                origin_gen: 0,
                toss_freedom: 1,
                scale_q16: 64,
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

    // 2. O(1) Engram Table lookup speed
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
    println!(
        "  O(1) Engram Lookup:   {hits}/{n_lookups} hits, {:.3} us/lookup",
        lookup_us
    );

    // 3. F_TOSS 9-step Coordinator Deliberation (with SPHIST/1 logging)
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

    // 4. Kolibry CPU ASM + Metal GPU 1.6-bpw pack5 probe (4096x1024)
    let probe = KolibryEngine::eval_ternary_pack5_probe(1024, 4096, 0xCAFE_6200)?;
    println!(
        "  Kolibry 1024x4096:    pack5={} KiB | CPU 2-bit={:.1} us | CPU pack5={:.1} us | GPU pack5={:?} us | max_err={:.5}",
        probe.pack5_bytes / 1024,
        probe.cpu_ternary_us,
        probe.cpu_pack5_us,
        probe.gpu_pack5_us,
        probe.parity_max_err
    );
    Ok(())
}

fn cmd_ask(opts: CliOptions) -> Result<(), String> {
    if opts.positional.is_empty() {
        return Err("usage: aristotele ask \"<prompt>\" [flags]".to_string());
    }
    let prompt = opts.positional.join(" ");
    let cfg = build_runtime_config(&opts);
    let rt = AristoteleRuntime::open(cfg)?;
    let res = rt.handle_chat(&prompt, None)?;

    println!("{}", res.reply);
    println!(
        "\n--- witness: {} | band={} | workers={} | engram_hit={} | {} us | head={} ---",
        hex_encode(&res.frame.witness_seal),
        res.winning_band,
        format_worker_mask(res.worker_mask),
        res.engram_hit,
        res.latency_us,
        hex_encode(&res.audit_head)
    );
    Ok(())
}

fn cmd_chat(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts);
    let rt = AristoteleRuntime::open(cfg)?;
    let hw = AristoteleRuntime::hardware_profile();
    println!(
        "Aristotele REPL ({}/{}, cpu={}, gpu={}, max_rung={})",
        hw.os,
        hw.arch,
        hw.cpu_isa,
        hw.gpu_backend,
        opts.rung.as_str()
    );
    println!("Commands: /tools | /tool <name> <json> | /promote <prompt> => <response> | /status | /quit");

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut line = String::new();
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
                "events={} committed={} refused={} collapses={} engrams={} audit_head={}",
                sum.events,
                sum.committed_ops,
                sum.refused_ops,
                sum.collapse_count,
                rt.engram_count(),
                hex_encode(&sum.audit_head)
            );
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

        let turn = rt.handle_chat(input, None)?;
        println!(
            "{}\n[band={} workers={} engram_hit={} {}us witness={}]",
            turn.reply,
            turn.winning_band,
            format_worker_mask(turn.worker_mask),
            turn.engram_hit,
            turn.latency_us,
            hex_encode(&turn.frame.witness_seal)
        );
    }
    Ok(())
}

fn cmd_serve(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts);
    let rt = Arc::new(AristoteleRuntime::open(cfg)?);
    let hw = AristoteleRuntime::hardware_profile();
    println!(
        "Aristotele AyeFire HTTP daemon listening on http://{} ({}/{}, cpu={}, gpu={}, max_rung={})",
        opts.bind,
        hw.os,
        hw.arch,
        hw.cpu_isa,
        hw.gpu_backend,
        opts.rung.as_str()
    );
    println!("Routes: GET /health | GET /v1/models | POST /v1/chat/completions | POST /mcp | GET /v1/sphist | GET,POST /v1/engram");
    serve_http(rt, &opts.bind).map_err(|e| format!("HTTP server error: {e}"))
}

fn cmd_mcp(opts: CliOptions) -> Result<(), String> {
    let cfg = build_runtime_config(&opts);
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

    let cfg = build_runtime_config(&opts);
    let key = cfg.secret_key;
    let tok = mint_capability(&key, 1, opts.rung, b"*", 0);

    // Enforce Rung2ToolExec BEFORE spawning external MCP child process.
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
                    _ => b"refused",
                },
                _ => tool.as_bytes(),
            };
            wal.append_entry(rec, payload)
                .map_err(|e| format!("WAL append error: {e}"))?;
        }
    }

    if let DeliberationStatus::Refused(refusal) = delib.status {
        return Err(format!(
            "REFUSE external MCP tool '{tool}': {} (pass --rung 2 or --rung 3 to authorize)",
            refusal.reason_str()
        ));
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
        .ok_or_else(|| "usage: aristotele audit <sphist.wal> [--workspace <dir>]".to_string())?;
    let cfg = build_runtime_config(&opts);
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
        .ok_or_else(|| "usage: aristotele hive-rl --wal <sphist.wal> --out <dir>".to_string())?;
    let out_dir = opts
        .out_dir
        .clone()
        .ok_or_else(|| "missing required --out <dir>".to_string())?;

    let cfg = build_runtime_config(&opts);
    let (entries, summary) = audit_wal_file(&wal_path, &cfg.secret_key)?;
    if summary.origin_zero_collapses == 0 {
        return Err(
            "WAL contains zero Originist g=0 collapsed transitions eligible for HIVE-RL"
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
    let compacted = compact_episode(&ep)
        .map_err(|e| format!("HIVE-RL Originist rejection: {e:?}"))?;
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
    println!("  SKILL.md: {}", skill_path.display());
    println!(
        "  Capsule:  {} ({} bytes, {}x{} pack5, witness={})",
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
        "aristotele {} — OS-agnostic Sovereign BeeHive Assistant

USAGE:
  aristotele verify                       Verify BLAKE3, 0x62 wire seal, F_TOSS, and Kolibry parity
  aristotele bench                        Benchmark 0x62 seals, O(1) Engram, F_TOSS, and Kolibry pack5
  aristotele ask \"<prompt>\" [FLAGS]       Execute single sovereign deliberation turn
  aristotele chat [FLAGS]                 Interactive Sovereign BeeHive REPL
  aristotele serve [--bind 127.0.0.1:1337] [FLAGS]
                                          Start OpenAI + MCP + SPHIST/1 HTTP/SSE server
  aristotele mcp [FLAGS]                  Start stdio MCP JSON-RPC 2.0 server
  aristotele mcp-call --cmd <bin> [--arg <a>]* --tool <name> [--json <obj>] [FLAGS]
                                          Connect to an external stdio MCP server & invoke a tool
  aristotele audit <sphist.wal>           Replay & cryptographically verify a SPHIST/1 WAL file
  aristotele hive-rl --wal <sphist.wal> --out <dir> [--skill <name>]
                                          Compact Originist g=0 WAL traces into SKILL.md + .ospop capsule

FLAGS:
  --workspace <dir>       Workspace root jail (default: current directory)
  --wal <path>            Persistent SPHIST/1 append-only WAL file
  --engram <path>         Persistent O(1) Engram TSV table
  --rung <0..3>           honest-auth capability rung (default: 1 = Rung1WorkspaceRead)
  --provider <url>        OpenAI-compatible http:// endpoint (Ollama, Osaurus, llama.cpp, LAN)
  --model <name>          Model name passed to co-op provider",
        env!("CARGO_PKG_VERSION")
    );
}
