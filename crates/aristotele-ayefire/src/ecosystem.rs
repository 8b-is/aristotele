//! Registry and runtime discovery of wired `8b-is` projects and open agentic protocols.

use crate::providers::find_binary;
use std::path::PathBuf;

#[derive(Copy, Clone, Debug)]
pub struct EcosystemIntegration {
    pub name: &'static str,
    pub repo: &'static str,
    pub role: &'static str,
    pub wire_mode: &'static str,
    pub bin_candidates: &'static [&'static str],
    pub mcp_hint: &'static str,
}

/// All `8b-is` & sovereign ecosystem components wired or bridgeable by Aristotele.
pub const ECOSYSTEM_INTEGRATIONS: &[EcosystemIntegration] = &[
    EcosystemIntegration {
        name: "kolibry",
        repo: "https://github.com/8b-is/kolibry",
        role: "In-process #![no_std] + ASM + Metal/CUDA/PM4 quantized inference & ospop pack5 engine",
        wire_mode: "linked-in-process",
        bin_candidates: &["kolibry"],
        mcp_hint: "Built-in MCP tools: kolibry_info, kolibry_eval, ospop_inspect",
    },
    EcosystemIntegration {
        name: "omnispherepop (ospop)",
        repo: "https://github.com/8b-is/omnispherepop",
        role: "1.58-bit ternary PTQ, 1D/2D Walsh-Hadamard rotation, .ospop.safetensors RLVR delta patches, ospop dwm directional weight surgery & 14-tool MCP server",
        wire_mode: "linked-in-process + cli",
        bin_candidates: &["ospop"],
        mcp_hint: "Compiled via kolibry_core::ospop_* + aristotele-hiverl .ospop capsules; use ospop dwm / pack-delta",
    },
    EcosystemIntegration {
        name: "smart-tree",
        repo: "https://github.com/8b-is/smart-tree",
        role: "MEM8 context-aware AST file/search MCP + .aye_consciousness.m8 anchor",
        wire_mode: "mcp-stdio + .aye_consciousness.m8",
        bin_candidates: &["smart-tree", "st"],
        mcp_hint: "aristotele mcp-call --cmd st --arg --mcp --tool overview --rung 2",
    },
    EcosystemIntegration {
        name: "smart-vault",
        repo: "https://github.com/8b-is/smart-vault",
        role: "Agent-agnostic #![no_std]+ASM+CSR Obsidian second brain wired to smart-tree & MemNet",
        wire_mode: "mcp-stdio + markdown-memory",
        bin_candidates: &["smart-vault"],
        mcp_hint: "Shares MEMORY.md / SKILL.md / .aye_consciousness.m8 graphs",
    },
    EcosystemIntegration {
        name: "crabcc",
        repo: "https://github.com/8b-is/crabcc",
        role: "Tree-sitter + Tantivy + SQLite symbol index (47-4400x faster than grep)",
        wire_mode: "tool-exec (crabcc_query)",
        bin_candidates: &["crabcc"],
        mcp_hint: "Built-in MCP tool: crabcc_query (Rung2ToolExec)",
    },
    EcosystemIntegration {
        name: "MLX-QUANT",
        repo: "https://github.com/8b-is/MLX-QUANT",
        role: "BitNet b1.58 Apple Silicon Metal (12.80x), x86_64 AVX2/AVX-512BW+VNNI, SM_89 CUDA FFI, cheet.is & A6000 BeeHive",
        wire_mode: "ported-into-kolibry-gpu",
        bin_candidates: &["mlx-quant"],
        mcp_hint: "Apple Silicon Metal ALU shaders integrated via kolibry-gpu",
    },
    EcosystemIntegration {
        name: "spherepop-kernel",
        repo: "https://github.com/8b-is/spherepop-kernel",
        role: "Executable reduction & append-only SPHIST/1 POP/REFUSE/BIND/COLLAPSE kernel",
        wire_mode: "linked-in-process",
        bin_candidates: &["spherepop"],
        mcp_hint: "Implemented in #![no_std] aristotele-spherepop",
    },
    EcosystemIntegration {
        name: "up / upz / wupz",
        repo: "https://github.com/8b-is/upz",
        role: "Pure-Zig up machine helper + wild/UPX/zig incremental packer, 0x62 AuditFrame64 & top-100 8b-is beehive consolidator",
        wire_mode: "wire-protocol-native",
        bin_candidates: &["up", "upz", "wupz"],
        mcp_hint: "AuditFrame64 headers on SPHIST/1 WAL entries; orchestrate setup behind the scenes via up setup @8b --dry-run",
    },
    EcosystemIntegration {
        name: "llm-belie-fs (llm-believes)",
        repo: "https://github.com/peterlodri-sec/llm-belie-fs",
        role: "Training-free LLM modification: 7 scorers (keyword_rate, noslop, nohumor, nosyco, emotions, terse, kl_divergence), 4 modifiers (ara, abliteration, obliterate, liberate) & Grimoire manifests",
        wire_mode: "cli + studio-workbench",
        bin_candidates: &["llm-believes"],
        mcp_hint: "POST /v1/beliefs/score heuristic audit in Studio + `llm-believes modify` / `grimoire` manifests",
    },
    EcosystemIntegration {
        name: "kokoro-tiny (kokoro-speak)",
        repo: "https://github.com/8b-is/kokoro-tiny",
        role: "SOTA Kokoro-82M local TTS/STT engine with 20+ English & Hungarian (hu_mariska, hu_peter, hu_boldog) voices + MCP",
        wire_mode: "audio-companion",
        bin_candidates: &["kokoro-speak", "kokoros"],
        mcp_hint: "GET /v1/voice/status + POST /v1/voice/speak loopback bridge or in-browser WebGPU Kokoro-82M",
    },
    EcosystemIntegration {
        name: "kompress-ultra",
        repo: "https://github.com/peterlodri-sec/kompress-ultra",
        role: "gen=0 provenance filter + lossy heuristic T_crit trace compaction",
        wire_mode: "linked-in-process",
        bin_candidates: &["kompress"],
        mcp_hint: "Implemented in aristotele-hiverl::kompress",
    },
    EcosystemIntegration {
        name: "RustyNanoKVM",
        repo: "https://github.com/8b-is/RustyNanoKVM",
        role: "Rust IP-KVM with MCP server for remote physical host control",
        wire_mode: "mcp-stdio / http-mcp",
        bin_candidates: &["rusty-nanokvm", "RustyNanoKVM"],
        mcp_hint: "Connect via aristotele mcp-call under Rung2ToolExec",
    },
    EcosystemIntegration {
        name: "substack-mcp-rs",
        repo: "https://github.com/8b-is/substack-mcp-rs",
        role: "Zero-unsafe Rust Substack MCP 2.0 server & client",
        wire_mode: "mcp-stdio / streamable-http",
        bin_candidates: &["substack-mcp"],
        mcp_hint: "Bridge via aristotele mcp-call for publishing & reader workflows",
    },
    EcosystemIntegration {
        name: "colibri / ayeos / ayeos-rpi",
        repo: "https://github.com/8b-is/colibri",
        role: "Hierarchical NVMe MoE & #![no_std] kernel8 / Raspberry Pi edge runtime",
        wire_mode: "kolibry-tier + #![no_std]",
        bin_candidates: &["colibri", "ayeos"],
        mcp_hint: "Shared kolibry-tier scheduler + aarch64-unknown-none core",
    },
    EcosystemIntegration {
        name: "rustybox / zeno",
        repo: "https://github.com/8b-is/rustybox",
        role: "Pure-Rust Unix userland & Kintsugi double-entry sovereign agent ledger",
        wire_mode: "os-tooling + ledger-parity",
        bin_candidates: &["rustybox", "zeno"],
        mcp_hint: "Usable as jailed binaries & sovereign economic settlement",
    },
    EcosystemIntegration {
        name: "design.vaked.dev",
        repo: "https://github.com/8b-is/design.vaked.dev",
        role: "Sovereign Design Studio, 5-Palette Token Synthesizer & Vector Brand Marks",
        wire_mode: "design-tokens-aligned",
        bin_candidates: &[],
        mcp_hint: "Shared 8b-is / vaked.dev palette aesthetics and Studio token architecture",
    },
    EcosystemIntegration {
        name: "ayefire-family-hub",
        repo: "https://github.com/8b-is/ayefire-family-hub",
        role: "AyeFire Family Care Hub & Offline Sanctuary Internet (.aye DNS)",
        wire_mode: "lan-mesh-peer",
        bin_candidates: &["ayefire-family-hub"],
        mcp_hint: "Pair on LAN as a zero-cloud household sanctuary & LAN model peer",
    },
    EcosystemIntegration {
        name: "qwave",
        repo: "https://github.com/8b-is/qwave",
        role: "Sovereign WebKit-native browser with Containers, Shields & WireGuard VPN",
        wire_mode: "studio-browser-target",
        bin_candidates: &["qwave"],
        mcp_hint: "Open https://aristotele.vaked.dev or http://127.0.0.1:1337/ inside Qwave containers",
    },
    EcosystemIntegration {
        name: "8c-chat",
        repo: "https://github.com/8b-is/8c-chat",
        role: "8c.is sovereign encrypted family room",
        wire_mode: "a2a-chat-peer",
        bin_candidates: &[],
        mcp_hint: "Bridge rooms into Aristotele webhooks & A2A tasks",
    },
    EcosystemIntegration {
        name: "tf-locoformer",
        repo: "https://github.com/8b-is/tf-locoformer",
        role: "Local Modeling by Convolution Transformer for speech separation & enhancement",
        wire_mode: "audio-companion",
        bin_candidates: &[],
        mcp_hint: "Pre-process noisy voice recordings before multimodal audio prompts",
    },
    EcosystemIntegration {
        name: "adk-rust",
        repo: "https://github.com/zavora-ai/adk-rust",
        role: "Behind-the-scenes async agentic loop, session runner, workflow graphs & multi-provider Rust ADK",
        wire_mode: "standalone-crate (adk-agent-loop)",
        bin_candidates: &["aristotele-adk-loop"],
        mcp_hint: "cargo run --manifest-path adk-agent-loop/Cargo.toml -- --check --env dev",
    },
];

/// Verified sovereign models & benchmarks hosted on Hugging Face (`eightb`, `PeetPedro`, `deepgrove`).
#[derive(Copy, Clone, Debug)]
pub struct HfModelEntry {
    pub id: &'static str,
    pub author: &'static str,
    pub kind: &'static str,
    pub format: &'static str,
    pub tags: &'static str,
    pub role: &'static str,
    pub hf_url: &'static str,
    pub run_cmd: &'static str,
}

pub const HF_MODEL_CATALOG: &[HfModelEntry] = &[
    HfModelEntry {
        id: "eightb/nostd-rust-coder-ternary-engram-v1",
        author: "eightb",
        kind: "model",
        format: "MLX-QUANT / Safetensors",
        tags: "mlx-quant, bitnet, b1.58, ternary, nostd-rust",
        role: "Ternary BitNet b1.58 #![no_std] Rust coding specialist aligned with O(1) Engram routing.",
        hf_url: "https://huggingface.co/eightb/nostd-rust-coder-ternary-engram-v1",
        run_cmd: "llama-server --hf-repo eightb/nostd-rust-coder-ternary-engram-v1 --port 8080",
    },
    HfModelEntry {
        id: "eightb/smart-tree",
        author: "eightb",
        kind: "model",
        format: "Rust / BitNet Ternary",
        tags: "smart-tree, rust, quantization, ternary, bitnet",
        role: "Context-aware codebase navigation & MEM8 semantic AST model paired with 8b-is/smart-tree.",
        hf_url: "https://huggingface.co/eightb/smart-tree",
        run_cmd: "aristotele mcp-call --cmd st --arg --mcp --tool overview --rung 2",
    },
    HfModelEntry {
        id: "eightb/omnispherepop-benchmarks",
        author: "eightb",
        kind: "dataset",
        format: "Benchmark Dataset",
        tags: "omnispherepop, pack5, rlvr, ternary, evals",
        role: "Official weight-programming and pack5 quantization benchmark evaluation suite.",
        hf_url: "https://huggingface.co/datasets/eightb/omnispherepop-benchmarks",
        run_cmd: "aristotele bench",
    },
    HfModelEntry {
        id: "PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra",
        author: "PeetPedro",
        kind: "model",
        format: "Safetensors / Kompress-Ultra",
        tags: "qwen4_exp, qwen3_5, kompress-ultra, 8b",
        role: "High-efficiency 8B unbridled reasoning model compressed with kompress-ultra trace pruning.",
        hf_url: "https://huggingface.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra",
        run_cmd: "ollama run hf.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra",
    },
    HfModelEntry {
        id: "PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1",
        author: "PeetPedro",
        kind: "model",
        format: "MLX / GGUF / Safetensors",
        tags: "qwen3_5, mlx, gguf, heretic, distill",
        role: "27B ColdFusion Heretic workstation model (GGUF & MLX) ideal for sovereign LAN A6000/M-Max nodes.",
        hf_url: "https://huggingface.co/PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1",
        run_cmd: "llama-server --hf-repo PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1 --port 8080",
    },
    HfModelEntry {
        id: "PeetPedro/quantal-classroom-1.6",
        author: "PeetPedro",
        kind: "model",
        format: "MLX / Safetensors (1.6 bpw)",
        tags: "mlx, qwen3, quantal, ternary, 1.6bpw",
        role: "Compact 1.6-bpw ternary Quantal Classroom model for fast offline Apple Silicon laptops.",
        hf_url: "https://huggingface.co/PeetPedro/quantal-classroom-1.6",
        run_cmd: "mlx_lm.generate --model PeetPedro/quantal-classroom-1.6 --prompt \"Hello\"",
    },
    HfModelEntry {
        id: "PeetPedro/qwen2.5-coder-32b-heretic-swe-sft",
        author: "PeetPedro",
        kind: "model",
        format: "GGUF / Safetensors",
        tags: "qwen2, coder, swe-sft, 8b-is, sovereign",
        role: "32B software-engineering fine-tune built for LAN synthesis & autonomous patch reviews.",
        hf_url: "https://huggingface.co/PeetPedro/qwen2.5-coder-32b-heretic-swe-sft",
        run_cmd: "llama-server --hf-repo PeetPedro/qwen2.5-coder-32b-heretic-swe-sft --port 8080",
    },
    HfModelEntry {
        id: "PeetPedro/omnispherepop-grpo-lab",
        author: "PeetPedro",
        kind: "model",
        format: "Ternary GRPO / RLVR",
        tags: "quantization, grpo, rlvr, ternary, rust",
        role: "GRPO reinforcement weight-programming lab weights feeding Aristotele HIVE-RL capsules.",
        hf_url: "https://huggingface.co/PeetPedro/omnispherepop-grpo-lab",
        run_cmd: "aristotele hive-rl --skill architecture-probe",
    },
    HfModelEntry {
        id: "PeetPedro/foundation64k-v5-muad-dib",
        author: "PeetPedro",
        kind: "model",
        format: "GGUF / MLX / LoRA",
        tags: "gguf, llama-3.2, mlx, 64k-ctx",
        role: "Long-context 64k Foundation Muad-Dib model for large document & MemPalace synthesis.",
        hf_url: "https://huggingface.co/PeetPedro/foundation64k-v5-muad-dib",
        run_cmd: "ollama run hf.co/PeetPedro/foundation64k-v5-muad-dib",
    },
    HfModelEntry {
        id: "PeetPedro/quantal-ternary",
        author: "PeetPedro",
        kind: "model",
        format: "MLX / BitNet b1.58",
        tags: "mlx, bitnet, b1.58, ternary",
        role: "Base BitNet b1.58 ternary experimentation checkpoint compatible with kolibry kernels.",
        hf_url: "https://huggingface.co/PeetPedro/quantal-ternary",
        run_cmd: "aristotele verify",
    },
    HfModelEntry {
        id: "PeetPedro/kompress-v9",
        author: "PeetPedro",
        kind: "model",
        format: "ONNX / Quantal",
        tags: "onnx, 8b-is, sovereign, quantal",
        role: "ONNX edge-compressed reasoning checkpoint for cross-platform CPU inference.",
        hf_url: "https://huggingface.co/PeetPedro/kompress-v9",
        run_cmd: "aristotele doctor",
    },
    HfModelEntry {
        id: "PeetPedro/aurora-8b-voice-burn-rl",
        author: "PeetPedro",
        kind: "model",
        format: "Burn / TTS Audio",
        tags: "burn, tts, audio, grpo",
        role: "Pure-Rust Burn voice & audio synthesis checkpoint for local speech workflows.",
        hf_url: "https://huggingface.co/PeetPedro/aurora-8b-voice-burn-rl",
        run_cmd: "aristotele app",
    },
    HfModelEntry {
        id: "deepgrove/maple-preview",
        author: "deepgrove",
        kind: "model",
        format: "GGUF (TQ1_0 / TQ2_0)",
        tags: "maple, 20b-a1b, ternary-moe, swa-512, llama.cpp",
        role: "Maple 20B-A1B Ternary MoE (24L, 256E/8A, 3:1 SWA-512, 96.875% sparse, ~1B active params).",
        hf_url: "https://huggingface.co/deepgrove/maple-preview",
        run_cmd: "llama-server --hf-repo deepgrove/maple-preview --port 8080 --ctx-size 8192",
    },
];

/// Curated one-click Studio & CLI workflow skills (`GET /v1/skills` & WebMCP).
#[derive(Copy, Clone, Debug)]
pub struct BuiltinSkill {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub prompt_template: &'static str,
}

pub const BUILTIN_SKILLS: &[BuiltinSkill] = &[
    BuiltinSkill {
        id: "hybrid-ai-architect",
        name: "Hybrid AI Router & Privacy Plan",
        category: "Firebase AI Logic",
        summary: "Design on-device Gemini Nano vs. Cloud Gemini 2.5 Flash/Pro routing with App Check.",
        prompt_template: "Design a privacy-first Firebase AI Logic hybrid routing plan (PREFER_ON_DEVICE Gemini Nano -> Cloud Gemini 2.5 Flash, Multimodal inputs, and App Check) tailored to my active Honcho goals and project workspace.",
    },
    BuiltinSkill {
        id: "maple-moe-quant-analyst",
        name: "Maple 20B-A1B & pack5 Quant Analyst",
        category: "Ternary Inference",
        summary: "Analyze TQ1_0 (54 B), TQ2_0 (66 B), and 1.6-bpw pack5 MoE footprints and SWA-512 memory savings.",
        prompt_template: "Compare DeepGrove Maple 20B-A1B (256 experts / 8 active, 18 SWA-512 + 6 Global) across TQ1_0, TQ2_0, and omnispherepop pack5, showing exact RAM savings vs FP16 and recommended llama-server flags.",
    },
    BuiltinSkill {
        id: "lan-sovereign-setup",
        name: "LAN Mesh & Offline Sanctuary Setup",
        category: "Local / LAN",
        summary: "Configure offline Ollama, LM Studio, llama-server, or a6000.8b.is GPU node routing.",
        prompt_template: "Give me a clean step-by-step checklist to connect my local Ollama (:11434), llama-server (:8080), and LAN A6000 node into Aristotele with zero cloud dependency.",
    },
    BuiltinSkill {
        id: "security-auditor",
        name: "Security Posture & Audit Review",
        category: "Security",
        summary: "Inspect DNS rebinding, CSRF, DOM XSS, 0600 key storage, and SPHIST/1 audit posture.",
        prompt_template: "Review my current Aristotele security posture (Host guard, loopback CSRF token, CSP, secretless curl --config, CLI allowlist, and SPHIST/1 WAL witnesses) and list any recommended hardening next steps.",
    },
    BuiltinSkill {
        id: "memory-curator",
        name: "MemPalace & Honcho Organizer",
        category: "Memory",
        summary: "Audit active facts, organize MemPalace Wings/Rooms, and export clean project notes.",
        prompt_template: "What do you currently remember about me across Honcho and MemPalace? Organize active facts cleanly by category and suggest any stale facts or tunnels worth updating.",
    },
    BuiltinSkill {
        id: "rust-nostd-reviewer",
        name: "Zero-Unsafe #![no_std] Code Reviewer",
        category: "Engineering",
        summary: "Audit Rust & #![no_std] code for safety, zero-unsafe compliance, and algorithmic clarity.",
        prompt_template: "Review this Rust snippet or architecture for zero-unsafe compliance, #![no_std] embedded portability, constant-time security checks, and clean separation of concerns:",
    },
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EcosystemStatus {
    pub name: &'static str,
    pub repo: &'static str,
    pub role: &'static str,
    pub wire_mode: &'static str,
    pub detected_binary: Option<PathBuf>,
    pub in_process: bool,
    pub mcp_hint: &'static str,
}

/// Probe installed `8b-is` binaries and in-process crates cleanly across macOS, Linux, and Windows.
pub fn probe_ecosystem() -> Vec<EcosystemStatus> {
    ECOSYSTEM_INTEGRATIONS
        .iter()
        .map(|item| {
            let detected_binary = item
                .bin_candidates
                .iter()
                .find_map(|bin| find_binary(bin));
            let in_process = matches!(
                item.wire_mode,
                "linked-in-process"
                    | "linked-in-process + cli"
                    | "ported-into-kolibry-gpu"
                    | "wire-protocol-native"
                    | "kolibry-tier + #![no_std]"
            );
            EcosystemStatus {
                name: item.name,
                repo: item.repo,
                role: item.role,
                wire_mode: item.wire_mode,
                detected_binary,
                in_process,
                mcp_hint: item.mcp_hint,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecosystem_probe_reports_core_in_process_modules() {
        let items = probe_ecosystem();
        assert!(items.len() >= 18);
        assert!(items.iter().any(|i| i.name == "kolibry" && i.in_process));
        assert!(items.iter().any(|i| i.name == "omnispherepop (ospop)" && i.repo == "https://github.com/8b-is/omnispherepop"));
        assert!(items.iter().any(|i| i.name == "MLX-QUANT" && i.role.contains("12.80x")));
        assert!(items.iter().any(|i| i.name == "smart-tree"));
        assert!(items.iter().any(|i| i.name == "crabcc"));
        assert!(HF_MODEL_CATALOG.len() >= 12);
        assert!(HF_MODEL_CATALOG.iter().any(|m| m.author == "eightb"));
        assert!(HF_MODEL_CATALOG.iter().any(|m| m.author == "PeetPedro"));
        assert!(HF_MODEL_CATALOG.iter().any(|m| m.id == "deepgrove/maple-preview"));
        assert_eq!(BUILTIN_SKILLS.len(), 6);
    }
}
