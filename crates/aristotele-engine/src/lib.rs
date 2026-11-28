//! `aristotele-engine`: OS-agnostic bridge into `kolibry` bare-metal ASM, Metal/PM4 GPU,
//! zero-copy GGUF/Safetensors inspection, and `omnispherepop` `pack5` evaluation.

pub mod maple;
pub mod portable_io;

pub use maple::{MapleArchConfig, MapleMoeBenchResult};

use kolibry_asm::{active_isa_name, pack5_ternary_gemv, ternary_2bit_gemv};
use kolibry_core::{
    Trit, ospop_pack5_gemv_scalar, ospop_pack5_row, pack_mlx_ternary_row, ratio::splitmix64,
};
use kolibry_gguf::{
    GgufTensorMeta, ReadAt, SafetensorsTensorMeta, inspect_gguf, inspect_safetensors_header,
};
use kolibry_gpu::active_gpu_backend;
use portable_io::PortableFileReader;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

/// OS and hardware accelerator telemetry discovered at runtime.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HardwareProfile {
    pub os: &'static str,
    pub arch: &'static str,
    pub cpu_isa: &'static str,
    pub gpu_backend: &'static str,
    pub metal_active: bool,
    pub cpu_threads: usize,
}

/// Zero-copy model inspection summary (`GGUF` v2/v3 or `Safetensors`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelInspection {
    pub format: &'static str,
    pub arch: String,
    pub tensor_count: usize,
    pub metadata_kv_count: usize,
    pub file_bytes: u64,
    pub total_tensor_bytes: u64,
    pub tq1_0_tensors: usize,
    pub tq2_0_tensors: usize,
    pub is_maple_moe: bool,
    pub sample_tensors: Vec<String>,
}

/// CPU ASM vs GPU Metal parity and latency telemetry for MLX-QUANT 2-bit & `ospop` `pack5`.
#[derive(Clone, Debug)]
pub struct ComputeBenchResult {
    pub rows: usize,
    pub cols: usize,
    pub cpu_ternary_us: f64,
    pub cpu_pack5_us: f64,
    pub gpu_pack5_us: Option<f64>,
    pub parity_max_err: f32,
    pub pack5_bytes: usize,
    pub scalar_checksum: i64,
}

/// Stateless facade over `kolibry-*` inference and container inspection primitives.
pub struct KolibryEngine;

static HW_PROFILE_CACHE: OnceLock<HardwareProfile> = OnceLock::new();

impl KolibryEngine {
    pub fn hardware_profile() -> HardwareProfile {
        HW_PROFILE_CACHE
            .get_or_init(|| {
                let cpu_threads = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1);
                let gpu_backend = active_gpu_backend();
                #[cfg(target_os = "macos")]
                let metal_active = kolibry_gpu::metal::MetalContext::new().is_ok();
                #[cfg(not(target_os = "macos"))]
                let metal_active = false;

                HardwareProfile {
                    os: std::env::consts::OS,
                    arch: std::env::consts::ARCH,
                    cpu_isa: active_isa_name(),
                    gpu_backend,
                    metal_active,
                    cpu_threads,
                }
            })
            .clone()
    }

    /// Inspect a `GGUF` or `Safetensors` model container without loading weights into RAM.
    pub fn inspect_model_file(path: &Path) -> Result<ModelInspection, String> {
        let reader = PortableFileReader::open(path)
            .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
        let file_bytes = reader.file_len();
        if file_bytes < 8 {
            return Err("file smaller than 8 bytes".to_string());
        }

        let mut magic = [0u8; 8];
        reader
            .read_at(0, &mut magic)
            .map_err(|e| format!("failed to read header: {e}"))?;

        if &magic[..4] == b"GGUF" {
            let mut sample_tensors = Vec::new();
            let sum = inspect_gguf(&reader, Some(|meta: &GgufTensorMeta| {
                if sample_tensors.len() < 8 {
                    let name = String::from_utf8_lossy(&meta.name[..meta.name_len]).into_owned();
                    sample_tensors.push(format!("{name} ({:?}, {} B)", meta.ggml_type, meta.byte_len));
                }
            }))
            .map_err(|e| format!("GGUF parse error: {e}"))?;

            let arch = if sum.arch_len > 0 {
                String::from_utf8_lossy(&sum.arch[..sum.arch_len]).into_owned()
            } else {
                "unknown".to_string()
            };
            let (tq1_0_tensors, tq2_0_tensors) = maple::scan_gguf_tq_counts(&reader);
            let is_maple_moe = arch.eq_ignore_ascii_case("maple")
                || ((tq1_0_tensors > 0 || tq2_0_tensors > 0) && sum.expert_count >= 128);

            return Ok(ModelInspection {
                format: "GGUF",
                arch,
                tensor_count: sum.tensor_count as usize,
                metadata_kv_count: sum.kv_count as usize,
                file_bytes,
                total_tensor_bytes: sum.total_tensor_bytes,
                tq1_0_tensors,
                tq2_0_tensors,
                is_maple_moe,
                sample_tensors,
            });
        }

        // Otherwise attempt Safetensors header inspection (8-byte LE header length + JSON header).
        let hdr_len = u64::from_le_bytes(magic);
        if hdr_len == 0 || hdr_len > 64 * 1024 * 1024 || 8 + hdr_len > file_bytes {
            return Err("unrecognized container: neither GGUF nor valid Safetensors header".to_string());
        }
        let mut hdr_buf = vec![0u8; hdr_len as usize];
        reader
            .read_at(8, &mut hdr_buf)
            .map_err(|e| format!("failed reading safetensors header: {e}"))?;

        let mut sample_tensors = Vec::new();
        let sum = inspect_safetensors_header(
            &hdr_buf,
            hdr_len,
            file_bytes,
            Some(|meta: &SafetensorsTensorMeta| {
                if sample_tensors.len() < 8 {
                    let end = meta.name_start + meta.name_len;
                    let name = String::from_utf8_lossy(&hdr_buf[meta.name_start..end]).into_owned();
                    let bytes = meta.data_end.saturating_sub(meta.data_start);
                    sample_tensors.push(format!(
                        "{name} ({:?}, {} B)",
                        &meta.shape[..meta.rank.min(4)],
                        bytes
                    ));
                }
            }),
        )
        .map_err(|e| format!("Safetensors parse error: {e}"))?;

        Ok(ModelInspection {
            format: "Safetensors",
            arch: "safetensors".to_string(),
            tensor_count: sum.tensor_count,
            metadata_kv_count: 1,
            file_bytes,
            total_tensor_bytes: sum.total_tensor_bytes,
            tq1_0_tensors: 0,
            tq2_0_tensors: 0,
            is_maple_moe: false,
            sample_tensors,
        })
    }

    /// Execute Maple 20B-A1B top-8/256 sparse ternary MoE benchmark with `TQ1_0`/`TQ2_0` parity.
    pub fn eval_maple_moe_probe(
        hidden_dim: usize,
        expert_ffn: usize,
        seed: u64,
    ) -> Result<MapleMoeBenchResult, String> {
        maple::eval_maple_moe_probe(hidden_dim, expert_ffn, seed)
    }

    /// Execute deterministic MLX-QUANT 2-bit + `omnispherepop` `pack5` ternary compute probe,
    /// cross-checking Metal GPU ALU against exact integer scalar oracle on macOS.
    pub fn eval_ternary_pack5_probe(
        rows: usize,
        cols: usize,
        seed: u64,
    ) -> Result<ComputeBenchResult, String> {
        if rows == 0 || cols == 0 || rows > 16384 || cols > 16384 {
            return Err("rows and cols must be in 1..=16384".to_string());
        }
        let stride_2bit = cols.div_ceil(4);
        let stride_p5 = cols.div_ceil(5);

        let mut w_2bit = vec![0u8; rows * stride_2bit];
        let mut w_p5 = vec![0u8; rows * stride_p5];
        let mut trits = vec![Trit::Zero; cols];
        let mut x_i8 = vec![0i8; cols];

        for (c, xv) in x_i8.iter_mut().enumerate() {
            *xv = ((splitmix64(seed ^ (c as u64)) % 13) as i8) - 6;
        }
        for r in 0..rows {
            for (c, t) in trits.iter_mut().enumerate() {
                *t = match splitmix64(seed.wrapping_add((r * cols + c) as u64)) % 3 {
                    0 => Trit::Neg,
                    1 => Trit::Zero,
                    _ => Trit::Pos,
                };
            }
            pack_mlx_ternary_row(&trits, &mut w_2bit[r * stride_2bit..(r + 1) * stride_2bit]);
            ospop_pack5_row(&trits, &mut w_p5[r * stride_p5..(r + 1) * stride_p5]);
        }

        let mut y_2bit = vec![0i32; rows];
        let mut y_p5 = vec![0i32; rows];
        let mut y_oracle = vec![0i32; rows];

        ospop_pack5_gemv_scalar(&w_p5, &x_i8, &mut y_oracle, rows, cols);

        let t0 = Instant::now();
        ternary_2bit_gemv(&w_2bit, &x_i8, &mut y_2bit, rows, cols);
        let cpu_ternary_us = t0.elapsed().as_secs_f64() * 1e6;

        let t1 = Instant::now();
        pack5_ternary_gemv(&w_p5, &x_i8, &mut y_p5, rows, cols);
        let cpu_pack5_us = t1.elapsed().as_secs_f64() * 1e6;

        if y_p5 != y_oracle {
            return Err("pack5 ASM kernel mismatched scalar oracle".to_string());
        }
        if y_2bit != y_oracle {
            return Err("2-bit ASM kernel mismatched pack5 scalar oracle".to_string());
        }

        #[cfg(target_os = "macos")]
        let (gpu_pack5_us, parity_max_err) = {
            let mut max_err = 0.0f32;
            let gpu_us = if let Ok(ctx) = kolibry_gpu::metal::MetalContext::new() {
                let x_h16: Vec<u16> = x_i8
                    .iter()
                    .map(|&v| kolibry_gpu::metal::f32_to_f16_bits(v as f32))
                    .collect();
                let mut scratch = ctx
                    .create_gemv_scratch(w_p5.len(), cols * 2, rows * 4)
                    .map_err(|e| format!("Metal scratch error: {e}"))?;
                scratch
                    .upload_weights(&w_p5)
                    .map_err(|e| format!("Metal weight upload error: {e}"))?;
                scratch
                    .upload_x_f16(&x_h16)
                    .map_err(|e| format!("Metal x upload error: {e}"))?;
                let mut y_gpu = vec![0.0f32; rows];
                let tg = Instant::now();
                scratch
                    .gemv_pack5_f32(&ctx, rows, cols, 0.25, 1, Some(&mut y_gpu))
                    .map_err(|e| format!("Metal pack5 GEMV error: {e}"))?;
                let elapsed = tg.elapsed().as_secs_f64() * 1e6;
                for r in 0..rows {
                    let expected = (y_oracle[r] as f32) * 0.25;
                    let diff = (y_gpu[r] - expected).abs();
                    if diff > max_err {
                        max_err = diff;
                    }
                }
                Some(elapsed)
            } else {
                None
            };
            (gpu_us, max_err)
        };

        #[cfg(not(target_os = "macos"))]
        let (gpu_pack5_us, parity_max_err): (Option<f64>, f32) = (None, 0.0);

        let checksum = y_oracle.iter().map(|&v| v as i64).sum();

        Ok(ComputeBenchResult {
            rows,
            cols,
            cpu_ternary_us,
            cpu_pack5_us,
            gpu_pack5_us,
            parity_max_err,
            pack5_bytes: w_p5.len(),
            scalar_checksum: checksum,
        })
    }

    /// Generate a warm local response when no external LLM endpoint is attached.
    pub fn synthesize_local_reply(
        prompt: &str,
        _band_label: &str,
        _worker_summary: &str,
        _hw: &HardwareProfile,
    ) -> String {
        let p = prompt.trim();
        let low = p.to_ascii_lowercase();
        if matches!(
            low.as_str(),
            "hi" | "hello" | "hey" | "hola" | "yo" | "good morning" | "good afternoon" | "good evening"
        ) || low.starts_with("hi ")
            || low.starts_with("hello ")
            || low.starts_with("hey ")
        {
            return "Hello! I'm **Aristotele**, running right now in private **Offline Mode** on your device.\n\n\
No cloud account is active yet, so full open-ended AI replies aren't connected — but I can still remember facts in **MemPalace + Honcho**, save notes, and run built-in tools.\n\n\
Click **Auto-Detect Local AI** (for Ollama / LM Studio) or choose a provider in **AI Models** whenever you'd like conversational AI."
                .to_string();
        }
        format!(
            "I received your message in **Offline Mode** (\"{}\").\n\n\
To generate rich conversational AI responses, connect Ollama or add an API key in **AI Models**.",
            p
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack5_probe_and_safetensors_inspection() {
        let hw = KolibryEngine::hardware_profile();
        assert!(!hw.os.is_empty());
        assert!(!hw.cpu_isa.is_empty());

        let probe = KolibryEngine::eval_ternary_pack5_probe(64, 256, 0xBEEF).unwrap();
        assert_eq!(probe.pack5_bytes, 64 * 256usize.div_ceil(5));
        assert!(probe.parity_max_err < 0.05);

        // Synthetic minimal Safetensors file in temp dir.
        let json = br#"{"layer0.o_proj.weight":{"dtype":"F32","shape":[4,8],"data_offsets":[0,128]}}"#;
        let mut file_bytes = Vec::new();
        file_bytes.extend_from_slice(&(json.len() as u64).to_le_bytes());
        file_bytes.extend_from_slice(json);
        file_bytes.resize(file_bytes.len() + 128, 0);

        let tmp = std::env::temp_dir().join(format!("aristotele_st_test_{}.safetensors", std::process::id()));
        std::fs::write(&tmp, &file_bytes).unwrap();
        let insp = KolibryEngine::inspect_model_file(&tmp).unwrap();
        assert_eq!(insp.format, "Safetensors");
        assert_eq!(insp.tensor_count, 1);
        assert_eq!(insp.total_tensor_bytes, 128);
        let _ = std::fs::remove_file(&tmp);
    }
}
