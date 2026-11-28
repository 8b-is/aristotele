//! Maple 20B-A1B Ternary MoE (`ggml-org/llama.cpp#27000`) architecture specification,
//! pure-Rust `TQ1_0`/`TQ2_0` block codecs, zero-copy GGUF ternary scanner, and top-8/256 MoE probe.

use crate::portable_io::PortableFileReader;
use kolibry_asm::{pack5_ternary_gemv, ternary_2bit_gemv};
use kolibry_core::{
    Trit, ospop_pack5_gemv_scalar, ospop_pack5_row, pack_mlx_ternary_row, ratio::splitmix64,
};
use kolibry_gguf::ReadAt;
use std::time::Instant;

/// GGML block size (`QK_K`) used by `TQ1_0` and `TQ2_0`.
pub const GGML_TQ_BLOCK_ELEMS: usize = 256;
/// GGML tensor type ID for `TQ1_0` (240 base-243 pack5 + 16 2-bit tail + fp16 scale = 54 B).
pub const GGML_TYPE_TQ1_0: u32 = 34;
/// GGML tensor type ID for `TQ2_0` (256 2-bit packed + fp16 scale = 66 B).
pub const GGML_TYPE_TQ2_0: u32 = 35;

pub const TQ1_0_BLOCK_BYTES: usize = 54;
pub const TQ2_0_BLOCK_BYTES: usize = 66;

const POW3: [u16; 5] = [1, 3, 9, 27, 81];

/// DeepGrove Maple 20B-A1B architectural hyperparameters (`llama.cpp` PR #27000).
#[derive(Clone, Debug, PartialEq)]
pub struct MapleArchConfig {
    pub arch: &'static str,
    pub model_id: &'static str,
    pub n_layers: usize,
    pub n_experts: usize,
    pub n_active_experts: usize,
    pub n_shared_experts: usize,
    pub swa_window: usize,
    pub swa_global_ratio: (usize, usize),
    pub swiglu_clamp_exp: f32,
    pub norm_topk_prob: bool,
    pub qk_norm: bool,
    pub total_params_b: f32,
    pub active_params_b: f32,
}

impl MapleArchConfig {
    /// Canonical DeepGrove `MapleForCausalLM` 20B-A1B configuration.
    pub const fn maple_20b_a1b() -> Self {
        Self {
            arch: "maple",
            model_id: "deepgrove/maple-preview",
            n_layers: 24,
            n_experts: 256,
            n_active_experts: 8,
            n_shared_experts: 0,
            swa_window: 512,
            swa_global_ratio: (3, 1),
            swiglu_clamp_exp: 7.0,
            norm_topk_prob: true,
            qk_norm: true,
            total_params_b: 20.0,
            active_params_b: 1.0,
        }
    }

    /// Returns `true` for SWA-512 layers (3 SWA layers per 1 Global attention layer).
    #[inline]
    pub const fn layer_is_swa(&self, layer_idx: usize) -> bool {
        let cycle = self.swa_global_ratio.0 + self.swa_global_ratio.1;
        if cycle == 0 {
            return false;
        }
        (layer_idx % cycle) < self.swa_global_ratio.0
    }

    /// Count `(swa_layers, global_layers)` across `self.n_layers`.
    pub const fn swa_and_global_counts(&self) -> (usize, usize) {
        let mut swa = 0usize;
        let mut global = 0usize;
        let mut i = 0usize;
        while i < self.n_layers {
            if self.layer_is_swa(i) {
                swa += 1;
            } else {
                global += 1;
            }
            i += 1;
        }
        (swa, global)
    }
}

/// Maple 20B-A1B sparse ternary MoE benchmark & parity summary.
#[derive(Clone, Debug)]
pub struct MapleMoeBenchResult {
    pub hidden_dim: usize,
    pub expert_ffn: usize,
    pub total_experts: usize,
    pub active_experts: usize,
    pub swa_layers: usize,
    pub global_layers: usize,
    pub sparsity_pct: f32,
    pub tq1_0_bytes: usize,
    pub tq2_0_bytes: usize,
    pub pack5_bytes: usize,
    pub fp16_bytes: usize,
    pub cpu_pack5_us: f64,
    pub cpu_2bit_us: f64,
    pub parity_max_err: f32,
    pub top1_prob: f32,
    pub moe_checksum: f32,
}

#[inline]
fn trit_to_digit(t: Trit) -> u8 {
    match t {
        Trit::Neg => 0,
        Trit::Zero => 1,
        Trit::Pos => 2,
    }
}

#[inline]
fn digit_to_trit(d: u8) -> Trit {
    match d {
        0 => Trit::Neg,
        1 => Trit::Zero,
        _ => Trit::Pos,
    }
}

/// Clamped SwiGLU activation (`modeling_maple.py` / `llama.cpp#27000`: gate & up clamped to `[-7.0, 7.0]`).
#[inline]
pub fn clamp_swiglu(gate: f32, up: f32, clamp: f32) -> f32 {
    let g = gate.clamp(-clamp, clamp);
    let u = up.clamp(-clamp, clamp);
    let silu = g / (1.0 + (-g).exp());
    silu * u
}

/// Convert `f32` to IEEE-754 binary16 bits (OS-agnostic, zero-`unsafe`).
pub fn f32_to_f16_bits(val: f32) -> u16 {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x007F_FFFF;

    if exp == 255 {
        return sign | if mant == 0 { 0x7C00 } else { 0x7E00 };
    }
    let exp16 = exp - 127 + 15;
    if exp16 >= 31 {
        return sign | 0x7C00;
    }
    if exp16 <= 0 {
        if exp16 < -10 {
            return sign;
        }
        let shifted = (mant | 0x0080_0000) >> (14 - exp16);
        return sign | (shifted as u16);
    }
    sign | ((exp16 as u16) << 10) | ((mant >> 13) as u16)
}

/// Convert IEEE-754 binary16 bits to `f32` (OS-agnostic, zero-`unsafe`).
pub fn f16_bits_to_f32(bits: u16) -> f32 {
    let sign = ((bits & 0x8000) as u32) << 16;
    let exp = ((bits >> 10) & 0x1F) as u32;
    let mant = (bits & 0x03FF) as u32;

    let out_bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let mut m = mant;
            let mut e = 127 - 14;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | ((e as u32) << 23) | ((m & 0x03FF) << 13)
        }
    } else if exp == 31 {
        sign | 0x7F80_0000 | (mant << 13)
    } else {
        sign | ((exp + 127 - 15) << 23) | (mant << 13)
    };
    f32::from_bits(out_bits)
}

/// Encode 256 balanced trits + f16 scale into one `54`-byte `GGML_TYPE_TQ1_0` block.
pub fn encode_tq1_0_block(trits: &[Trit; GGML_TQ_BLOCK_ELEMS], scale: f32) -> [u8; TQ1_0_BLOCK_BYTES] {
    let mut out = [0u8; TQ1_0_BLOCK_BYTES];
    // 48 base-243 bytes holding 240 trits
    for (b, slot) in out[..48].iter_mut().enumerate() {
        let base = b * 5;
        let mut acc = 0u16;
        for i in 0..5 {
            acc += (trit_to_digit(trits[base + i]) as u16) * POW3[i];
        }
        *slot = acc as u8;
    }
    // 4 bytes holding remaining 16 trits (4 x 2-bit per byte)
    for (b, slot) in out[48..52].iter_mut().enumerate() {
        let base = 240 + b * 4;
        let mut packed = 0u8;
        for i in 0..4 {
            packed |= (trit_to_digit(trits[base + i]) & 0x03) << (i * 2);
        }
        *slot = packed;
    }
    out[52..54].copy_from_slice(&f32_to_f16_bits(scale).to_le_bytes());
    out
}

/// Decode one `54`-byte `GGML_TYPE_TQ1_0` block back into 256 trits and its f16 scale.
pub fn decode_tq1_0_block(block: &[u8; TQ1_0_BLOCK_BYTES]) -> Result<([Trit; GGML_TQ_BLOCK_ELEMS], f32), String> {
    let mut trits = [Trit::Zero; GGML_TQ_BLOCK_ELEMS];
    for (b, &byte) in block[..48].iter().enumerate() {
        if byte >= 243 {
            return Err(format!("invalid TQ1_0 base-243 byte {byte} at offset {b}"));
        }
        let mut v = byte as u16;
        let base = b * 5;
        for i in 0..5 {
            trits[base + i] = digit_to_trit((v % 3) as u8);
            v /= 3;
        }
    }
    for (b, &byte) in block[48..52].iter().enumerate() {
        let base = 240 + b * 4;
        for i in 0..4 {
            let d = (byte >> (i * 2)) & 0x03;
            trits[base + i] = digit_to_trit(d.min(2));
        }
    }
    let scale = f16_bits_to_f32(u16::from_le_bytes([block[52], block[53]]));
    Ok((trits, scale))
}

/// Convert `TQ1_0` row blocks directly into canonical `ospop` 5-trit/byte `pack5` weights.
pub fn tq1_0_to_pack5_row(
    blocks: &[[u8; TQ1_0_BLOCK_BYTES]],
    cols: usize,
    out_pack5: &mut [u8],
) -> Result<usize, String> {
    if blocks.len() * GGML_TQ_BLOCK_ELEMS < cols {
        return Err("insufficient TQ1_0 blocks for row width".to_string());
    }
    let needed = cols.div_ceil(5);
    if out_pack5.len() < needed {
        return Err("pack5 output buffer too small".to_string());
    }
    let mut row_trits = Vec::with_capacity(cols);
    for blk in blocks {
        let (trits, _) = decode_tq1_0_block(blk)?;
        let take = (cols - row_trits.len()).min(GGML_TQ_BLOCK_ELEMS);
        row_trits.extend_from_slice(&trits[..take]);
        if row_trits.len() >= cols {
            break;
        }
    }
    Ok(ospop_pack5_row(&row_trits, &mut out_pack5[..needed]))
}

/// Encode 256 balanced trits + f16 scale into one `66`-byte `GGML_TYPE_TQ2_0` block.
pub fn encode_tq2_0_block(trits: &[Trit; GGML_TQ_BLOCK_ELEMS], scale: f32) -> [u8; TQ2_0_BLOCK_BYTES] {
    let mut out = [0u8; TQ2_0_BLOCK_BYTES];
    for (b, slot) in out[..64].iter_mut().enumerate() {
        let base = b * 4;
        let mut packed = 0u8;
        for i in 0..4 {
            packed |= (trit_to_digit(trits[base + i]) & 0x03) << (i * 2);
        }
        *slot = packed;
    }
    out[64..66].copy_from_slice(&f32_to_f16_bits(scale).to_le_bytes());
    out
}

/// Decode one `66`-byte `GGML_TYPE_TQ2_0` block back into 256 trits and its f16 scale.
pub fn decode_tq2_0_block(block: &[u8; TQ2_0_BLOCK_BYTES]) -> ([Trit; GGML_TQ_BLOCK_ELEMS], f32) {
    let mut trits = [Trit::Zero; GGML_TQ_BLOCK_ELEMS];
    for (b, &byte) in block[..64].iter().enumerate() {
        let base = b * 4;
        for i in 0..4 {
            let d = (byte >> (i * 2)) & 0x03;
            trits[base + i] = digit_to_trit(d.min(2));
        }
    }
    let scale = f16_bits_to_f32(u16::from_le_bytes([block[64], block[65]]));
    (trits, scale)
}

/// Convert `TQ2_0` row blocks into `kolibry` 2-bit MLX-QUANT weights.
pub fn tq2_0_to_2bit_row(
    blocks: &[[u8; TQ2_0_BLOCK_BYTES]],
    cols: usize,
    out_2bit: &mut [u8],
) -> Result<usize, String> {
    if blocks.len() * GGML_TQ_BLOCK_ELEMS < cols {
        return Err("insufficient TQ2_0 blocks for row width".to_string());
    }
    let needed = cols.div_ceil(4);
    if out_2bit.len() < needed {
        return Err("2-bit output buffer too small".to_string());
    }
    let mut row_trits = Vec::with_capacity(cols);
    for blk in blocks {
        let (trits, _) = decode_tq2_0_block(blk);
        let take = (cols - row_trits.len()).min(GGML_TQ_BLOCK_ELEMS);
        row_trits.extend_from_slice(&trits[..take]);
        if row_trits.len() >= cols {
            break;
        }
    }
    pack_mlx_ternary_row(&row_trits, &mut out_2bit[..needed]);
    Ok(needed)
}

/// Execute Maple 20B-A1B top-8/256 MoE probe over `pack5` and 2-bit kernels with `TQ1_0`/`TQ2_0` codec parity.
pub fn eval_maple_moe_probe(
    hidden_dim: usize,
    expert_ffn: usize,
    seed: u64,
) -> Result<MapleMoeBenchResult, String> {
    if hidden_dim == 0 || expert_ffn == 0 || hidden_dim > 16384 || expert_ffn > 16384 {
        return Err("hidden_dim and expert_ffn must be in 1..=16384".to_string());
    }
    let cfg = MapleArchConfig::maple_20b_a1b();
    let (swa_layers, global_layers) = cfg.swa_and_global_counts();
    let cols = hidden_dim;
    let rows = expert_ffn;

    // 1. Router scoring across 256 experts -> top-8 normalized softmax weights (`norm_topk_prob = true`).
    let mut logits = Vec::with_capacity(cfg.n_experts);
    for e in 0..cfg.n_experts {
        let v = ((splitmix64(seed ^ (e as u64).wrapping_mul(0x9E37_79B9)) % 1000) as f32) / 250.0 - 2.0;
        logits.push((e, v));
    }
    logits.sort_by(|a, b| b.1.total_cmp(&a.1));
    let topk = &logits[..cfg.n_active_experts];
    let max_l = topk[0].1;
    let mut exps = Vec::with_capacity(cfg.n_active_experts);
    let mut sum_exp = 0.0f32;
    for &(eid, l) in topk {
        let w = (l - max_l).exp();
        sum_exp += w;
        exps.push((eid, w));
    }
    let inv_sum = if sum_exp > 0.0 { 1.0 / sum_exp } else { 1.0 };
    let top_weights: Vec<(usize, f32)> = exps.into_iter().map(|(id, w)| (id, w * inv_sum)).collect();

    // 2. Verify GGML TQ1_0 & TQ2_0 256-trit roundtrip before executing active expert GEMVs.
    let stride_2bit = cols.div_ceil(4);
    let stride_p5 = cols.div_ceil(5);
    let blocks_per_row = cols.div_ceil(GGML_TQ_BLOCK_ELEMS);
    let mut x_i8 = vec![0i8; cols];
    for (c, xv) in x_i8.iter_mut().enumerate() {
        *xv = ((splitmix64(seed.wrapping_add(c as u64)) % 13) as i8) - 6;
    }

    let mut block_trits = [Trit::Zero; GGML_TQ_BLOCK_ELEMS];
    for (i, t) in block_trits.iter_mut().enumerate() {
        *t = match splitmix64(seed ^ (i as u64).wrapping_mul(31)) % 3 {
            0 => Trit::Neg,
            1 => Trit::Zero,
            _ => Trit::Pos,
        };
    }
    let tq1 = encode_tq1_0_block(&block_trits, 0.25);
    let (dec1, sc1) = decode_tq1_0_block(&tq1)?;
    if dec1 != block_trits || (sc1 - 0.25).abs() > 1e-4 {
        return Err("TQ1_0 256-trit codec roundtrip failed".to_string());
    }
    let tq2 = encode_tq2_0_block(&block_trits, 0.5);
    let (dec2, sc2) = decode_tq2_0_block(&tq2);
    if dec2 != block_trits || (sc2 - 0.5).abs() > 1e-4 {
        return Err("TQ2_0 256-trit codec roundtrip failed".to_string());
    }

    // 3. Build deterministic weight table for probed expert slice & execute 8 active expert passes.
    let mut w_2bit = vec![0u8; rows * stride_2bit];
    let mut w_p5 = vec![0u8; rows * stride_p5];
    let mut trits = vec![Trit::Zero; cols];
    for r in 0..rows {
        for (c, t) in trits.iter_mut().enumerate() {
            *t = match splitmix64(seed ^ ((r * cols + c) as u64)) % 3 {
                0 => Trit::Neg,
                1 => Trit::Zero,
                _ => Trit::Pos,
            };
        }
        pack_mlx_ternary_row(&trits, &mut w_2bit[r * stride_2bit..(r + 1) * stride_2bit]);
        ospop_pack5_row(&trits, &mut w_p5[r * stride_p5..(r + 1) * stride_p5]);
    }

    let mut y_oracle = vec![0i32; rows];
    ospop_pack5_gemv_scalar(&w_p5, &x_i8, &mut y_oracle, rows, cols);

    let mut y_p5 = vec![0i32; rows];
    let mut y_2bit = vec![0i32; rows];
    let mut moe_acc = vec![0.0f32; rows];
    let mut oracle_acc = vec![0.0f32; rows];

    let t_p5 = Instant::now();
    for &(_eid, _) in &top_weights {
        pack5_ternary_gemv(&w_p5, &x_i8, &mut y_p5, rows, cols);
    }
    let cpu_pack5_us = t_p5.elapsed().as_secs_f64() * 1e6;

    let t_2b = Instant::now();
    for &(_eid, _) in &top_weights {
        ternary_2bit_gemv(&w_2bit, &x_i8, &mut y_2bit, rows, cols);
    }
    let cpu_2bit_us = t_2b.elapsed().as_secs_f64() * 1e6;

    if y_p5 != y_oracle || y_2bit != y_oracle {
        return Err("Maple MoE expert kernel mismatched scalar oracle".to_string());
    }

    for &(eid, weight) in &top_weights {
        let sign_flip = if eid & 1 == 0 { 1.0f32 } else { 0.9f32 };
        for r in 0..rows {
            let g = (y_p5[r] as f32) * 0.015625 * sign_flip;
            let u = (y_2bit[r] as f32) * 0.015625;
            let val = clamp_swiglu(g, u, cfg.swiglu_clamp_exp);
            moe_acc[r] += weight * val;

            let og = (y_oracle[r] as f32) * 0.015625 * sign_flip;
            let ou = (y_oracle[r] as f32) * 0.015625;
            oracle_acc[r] += weight * clamp_swiglu(og, ou, cfg.swiglu_clamp_exp);
        }
    }

    let mut max_err = 0.0f32;
    let mut checksum = 0.0f32;
    for r in 0..rows {
        let err = (moe_acc[r] - oracle_acc[r]).abs();
        if err > max_err {
            max_err = err;
        }
        checksum += moe_acc[r];
    }

    let active_mats = cfg.n_active_experts;
    Ok(MapleMoeBenchResult {
        hidden_dim,
        expert_ffn,
        total_experts: cfg.n_experts,
        active_experts: cfg.n_active_experts,
        swa_layers,
        global_layers,
        sparsity_pct: ((cfg.n_experts - cfg.n_active_experts) as f32 / cfg.n_experts as f32) * 100.0,
        tq1_0_bytes: active_mats * rows * blocks_per_row * TQ1_0_BLOCK_BYTES,
        tq2_0_bytes: active_mats * rows * blocks_per_row * TQ2_0_BLOCK_BYTES,
        pack5_bytes: active_mats * rows * stride_p5,
        fp16_bytes: active_mats * rows * cols * 2,
        cpu_pack5_us,
        cpu_2bit_us,
        parity_max_err: max_err,
        top1_prob: top_weights[0].1,
        moe_checksum: checksum,
    })
}

/// Zero-copy GGUF header scan returning `(tq1_0_tensor_count, tq2_0_tensor_count)`.
pub fn scan_gguf_tq_counts(reader: &PortableFileReader) -> (usize, usize) {
    scan_gguf_tq_counts_inner(reader).unwrap_or((0, 0))
}

fn scan_gguf_tq_counts_inner(reader: &PortableFileReader) -> Option<(usize, usize)> {
    let mut pos = 0u64;
    let file_len = reader.file_len();
    let rd_u32 = |p: &mut u64| -> Option<u32> {
        let mut b = [0u8; 4];
        if *p + 4 > file_len || reader.read_at(*p, &mut b).is_err() {
            return None;
        }
        *p += 4;
        Some(u32::from_le_bytes(b))
    };
    let rd_u64 = |p: &mut u64| -> Option<u64> {
        let mut b = [0u8; 8];
        if *p + 8 > file_len || reader.read_at(*p, &mut b).is_err() {
            return None;
        }
        *p += 8;
        Some(u64::from_le_bytes(b))
    };

    let mut magic = [0u8; 4];
    if file_len < 24 || reader.read_at(0, &mut magic).is_err() || &magic != b"GGUF" {
        return None;
    }
    pos += 4;
    let version = rd_u32(&mut pos)?;
    if !(2..=3).contains(&version) {
        return None;
    }
    let tensor_count = rd_u64(&mut pos)?.min(131_072);
    let kv_count = rd_u64(&mut pos)?.min(65_536);

    fn skip_gguf_str(r: &PortableFileReader, flen: u64, pos: &mut u64) -> Option<()> {
        let mut b = [0u8; 8];
        if *pos + 8 > flen || r.read_at(*pos, &mut b).is_err() {
            return None;
        }
        *pos += 8;
        let n = u64::from_le_bytes(b);
        *pos = pos.checked_add(n).filter(|&p| p <= flen)?;
        Some(())
    }

    fn skip_gguf_val(r: &PortableFileReader, flen: u64, pos: &mut u64, vtype: u32, depth: usize) -> Option<()> {
        if depth > 8 {
            return None;
        }
        let scalar_sz = match vtype {
            0 | 1 | 7 => Some(1u64),
            2 | 3 => Some(2u64),
            4..=6 => Some(4u64),
            10..=12 => Some(8u64),
            _ => None,
        };
        if let Some(sz) = scalar_sz {
            *pos = pos.checked_add(sz).filter(|&p| p <= flen)?;
            return Some(());
        }
        match vtype {
            8 => skip_gguf_str(r, flen, pos),
            9 => {
                let mut eb = [0u8; 4];
                let mut cb = [0u8; 8];
                if *pos + 12 > flen || r.read_at(*pos, &mut eb).is_err() || r.read_at(*pos + 4, &mut cb).is_err() {
                    return None;
                }
                *pos += 12;
                let etype = u32::from_le_bytes(eb);
                let cnt = u64::from_le_bytes(cb);
                let esz = match etype {
                    0 | 1 | 7 => Some(1u64),
                    2 | 3 => Some(2u64),
                    4..=6 => Some(4u64),
                    10..=12 => Some(8u64),
                    _ => None,
                };
                if let Some(sz) = esz {
                    let tot = cnt.checked_mul(sz)?;
                    *pos = pos.checked_add(tot).filter(|&p| p <= flen)?;
                } else {
                    for _ in 0..cnt.min(65_536) {
                        skip_gguf_val(r, flen, pos, etype, depth + 1)?;
                    }
                }
                Some(())
            }
            _ => None,
        }
    }

    for _ in 0..kv_count {
        skip_gguf_str(reader, file_len, &mut pos)?;
        let vtype = rd_u32(&mut pos)?;
        skip_gguf_val(reader, file_len, &mut pos, vtype, 0)?;
    }

    let mut tq1 = 0usize;
    let mut tq2 = 0usize;
    for _ in 0..tensor_count {
        skip_gguf_str(reader, file_len, &mut pos)?;
        let n_dims = rd_u32(&mut pos)?;
        if n_dims == 0 || n_dims > 4 {
            return None;
        }
        let skip_dims = (n_dims as u64) * 8;
        pos = pos.checked_add(skip_dims).filter(|&p| p <= file_len)?;
        let raw_type = rd_u32(&mut pos)?;
        let _offset = rd_u64(&mut pos)?;
        if raw_type == GGML_TYPE_TQ1_0 {
            tq1 += 1;
        } else if raw_type == GGML_TYPE_TQ2_0 {
            tq2 += 1;
        }
    }
    Some((tq1, tq2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maple_config_and_swa_3_to_1_ratio() {
        let cfg = MapleArchConfig::maple_20b_a1b();
        assert_eq!(cfg.arch, "maple");
        assert_eq!(cfg.n_layers, 24);
        assert_eq!(cfg.n_experts, 256);
        assert_eq!(cfg.n_active_experts, 8);
        assert_eq!(cfg.swa_window, 512);
        assert_eq!(cfg.swiglu_clamp_exp, 7.0);
        assert_eq!(cfg.swa_and_global_counts(), (18, 6));
        assert!(cfg.layer_is_swa(0));
        assert!(cfg.layer_is_swa(1));
        assert!(cfg.layer_is_swa(2));
        assert!(!cfg.layer_is_swa(3));
        assert!(clamp_swiglu(20.0, 1.0, cfg.swiglu_clamp_exp) <= 7.01);
    }

    #[test]
    fn tq1_0_and_tq2_0_roundtrip_parity() {
        let mut trits = [Trit::Zero; GGML_TQ_BLOCK_ELEMS];
        for (i, slot) in trits.iter_mut().enumerate() {
            *slot = match (i * 7 + 3) % 3 {
                0 => Trit::Neg,
                1 => Trit::Zero,
                _ => Trit::Pos,
            };
        }
        let b1 = encode_tq1_0_block(&trits, 0.375);
        assert_eq!(b1.len(), 54);
        let (d1, s1) = decode_tq1_0_block(&b1).unwrap();
        assert_eq!(d1, trits);
        assert!((s1 - 0.375).abs() < 1e-3);

        let b2 = encode_tq2_0_block(&trits, 0.625);
        assert_eq!(b2.len(), 66);
        let (d2, s2) = decode_tq2_0_block(&b2);
        assert_eq!(d2, trits);
        assert!((s2 - 0.625).abs() < 1e-3);

        let mut p5 = vec![0u8; 256usize.div_ceil(5)];
        tq1_0_to_pack5_row(&[b1], 256, &mut p5).unwrap();
        let mut ref_p5 = vec![0u8; 256usize.div_ceil(5)];
        ospop_pack5_row(&trits, &mut ref_p5);
        assert_eq!(p5, ref_p5);

        let mut b2_row = vec![0u8; 256usize.div_ceil(4)];
        tq2_0_to_2bit_row(&[b2], 256, &mut b2_row).unwrap();
        let mut ref_2b = vec![0u8; 256usize.div_ceil(4)];
        pack_mlx_ternary_row(&trits, &mut ref_2b);
        assert_eq!(b2_row, ref_2b);
    }

    #[test]
    fn maple_moe_probe_top8_of_256_parity() {
        let res = eval_maple_moe_probe(256, 128, 0x27000).unwrap();
        assert_eq!(res.total_experts, 256);
        assert_eq!(res.active_experts, 8);
        assert_eq!(res.swa_layers, 18);
        assert_eq!(res.global_layers, 6);
        assert!((res.sparsity_pct - 96.875).abs() < 1e-4);
        assert_eq!(res.parity_max_err, 0.0);
        assert!(res.pack5_bytes < res.tq1_0_bytes);
        assert!(res.tq1_0_bytes < res.tq2_0_bytes);
        assert!(res.tq2_0_bytes < res.fp16_bytes);
    }
}
