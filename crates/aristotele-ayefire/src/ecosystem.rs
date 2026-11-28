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
        repo: "https://github.com/8b-is/kolibry",
        role: "Base-243 pack5 (1.6 bpw) weight programming & HIVE-RL diff capsules",
        wire_mode: "linked-in-process + cli",
        bin_candidates: &["ospop"],
        mcp_hint: "Compiled via kolibry_core::ospop_* + aristotele-hiverl .ospop capsules",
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
        role: "Native BitNet b1.58 Metal ternary shaders on Apple Silicon",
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
        name: "wupz",
        repo: "https://github.com/8b-is/wupz",
        role: "0x62 cache-line-aligned 64-byte Beehive Litany wire framing",
        wire_mode: "wire-protocol-native",
        bin_candidates: &["wupz"],
        mcp_hint: "BeehiveLitanyFrame64 enforced on every Sphinx/SPHIST event",
    },
    EcosystemIntegration {
        name: "kompress-ultra",
        repo: "https://github.com/peterlodri-sec/kompress-ultra",
        role: "Originist g=0 + Archivist asymmetric T_crit trace compaction",
        wire_mode: "linked-in-process",
        bin_candidates: &["kompress"],
        mcp_hint: "Implemented in aristotele-hiverl::kompress",
    },
    EcosystemIntegration {
        name: "RustyNanoKVM",
        repo: "https://github.com/8b-is/RustyNanoKVM",
        role: "Rust IP-KVM with MCP server for remote bare-metal machine control",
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
        role: "Hierarchical NVMe MoE & bare-metal kernel8 / Raspberry Pi edge runtime",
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
        assert!(items.len() >= 10);
        assert!(items.iter().any(|i| i.name == "kolibry" && i.in_process));
        assert!(items.iter().any(|i| i.name == "smart-tree"));
        assert!(items.iter().any(|i| i.name == "crabcc"));
    }
}
