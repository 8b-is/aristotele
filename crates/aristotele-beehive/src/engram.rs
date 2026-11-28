//! `O(1)` hash-addressed `EngramTable` backed by `kolibry-core::EngramHasher` & `1.60-bpw` base-243 `pack5`.

use aristotele_spherepop::{ct_eq_24, hash_24, state_digest_u64};
use kolibry_core::{EngramHasher, Trit, ospop_pack5_row};

/// Normalized prompt N-gram tokenizer producing up to 16 token hashes without heap allocation.
pub fn prompt_to_token_hashes(prompt: &[u8], out: &mut [u32; 16]) -> usize {
    let mut count = 0usize;
    let mut cur = 0x811C_9DC5u32;
    let mut in_word = false;

    for &raw_b in prompt {
        let b = if raw_b.is_ascii_uppercase() {
            raw_b + 32
        } else {
            raw_b
        };
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'/' {
            cur ^= b as u32;
            cur = cur.wrapping_mul(0x0100_0193);
            in_word = true;
        } else if in_word {
            out[count] = cur;
            count += 1;
            if count == out.len() {
                return count;
            }
            cur = 0x811C_9DC5;
            in_word = false;
        }
    }
    if in_word && count < out.len() {
        out[count] = cur;
        count += 1;
    }
    if count == 0 {
        out[0] = 0x811C_9DC5;
        1
    } else {
        count
    }
}

/// Normalize prompt slice into a canonical BLAKE3-24 key hash (ASCII-lowercase trimmed).
pub fn canonical_prompt_key_24(prompt: &[u8]) -> [u8; 24] {
    let mut buf = [0u8; 512];
    let mut n = 0usize;
    let mut prev_space = true;
    for &b in prompt {
        let lower = if b.is_ascii_uppercase() { b + 32 } else { b };
        if lower.is_ascii_whitespace() {
            if !prev_space && n < buf.len() {
                buf[n] = b' ';
                n += 1;
                prev_space = true;
            }
        } else if n < buf.len() {
            buf[n] = lower;
            n += 1;
            prev_space = false;
        }
    }
    if n > 0 && buf[n - 1] == b' ' {
        n -= 1;
    }
    hash_24(&buf[..n])
}

/// Compact `#![no_std]` Engram entry carrying a base-243 `pack5` ternary fingerprint.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct EngramSlot<const FP_BYTES: usize> {
    pub occupied: bool,
    pub origin_gen: u8,
    pub key_hash: [u8; 24],
    pub bfp64_fold: u64,
    pub witness_seal: [u8; 24],
    pub pack5_fingerprint: [u8; FP_BYTES],
    pub hits: u32,
}

impl<const FP_BYTES: usize> EngramSlot<FP_BYTES> {
    const fn empty() -> Self {
        Self {
            occupied: false,
            origin_gen: 0,
            key_hash: [0u8; 24],
            bfp64_fold: 0,
            witness_seal: [0u8; 24],
            pack5_fingerprint: [0u8; FP_BYTES],
            hits: 0,
        }
    }
}

/// Two-head O(1) hash-addressed Engram lookup table (`#![no_std]` fixed array, `std` heap `Vec`).
pub struct EngramTable<const CAP: usize, const FP_BYTES: usize> {
    #[cfg(not(feature = "std"))]
    slots: [EngramSlot<FP_BYTES>; CAP],
    #[cfg(feature = "std")]
    slots: Vec<EngramSlot<FP_BYTES>>,
    head0: EngramHasher,
    head1: EngramHasher,
    entries: usize,
}

impl<const CAP: usize, const FP_BYTES: usize> Default for EngramTable<CAP, FP_BYTES> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const CAP: usize, const FP_BYTES: usize> EngramTable<CAP, FP_BYTES> {
    pub fn new() -> Self {
        assert!(CAP > 0, "EngramTable capacity must be non-zero");
        assert!(FP_BYTES > 0, "FP_BYTES must be non-zero");
        Self {
            #[cfg(not(feature = "std"))]
            slots: [EngramSlot::empty(); CAP],
            #[cfg(feature = "std")]
            slots: vec![EngramSlot::empty(); CAP],
            head0: EngramHasher {
                table_slots: CAP as u64,
                seed: 0x517C_C1B7_2722_0A95,
            },
            head1: EngramHasher {
                table_slots: CAP as u64,
                seed: 0x9E37_79B9_7F4A_7C15,
            },
            entries: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries == 0
    }

    /// Encode key hash into `FP_BYTES` of base-243 `pack5` ternary weights (`1.6 bpw`).
    pub fn encode_pack5_fingerprint(key_hash: &[u8; 24], bfp64_fold: u64) -> [u8; FP_BYTES] {
        let mut trits_buf = [Trit::Zero; 64];
        let max_trits = (FP_BYTES * 5).min(64);
        for (i, t) in trits_buf[..max_trits].iter_mut().enumerate() {
            let src = key_hash[i % 24] ^ ((bfp64_fold >> ((i & 7) * 8)) as u8);
            *t = match src % 3 {
                0 => Trit::Neg,
                1 => Trit::Zero,
                _ => Trit::Pos,
            };
        }
        let mut out = [0u8; FP_BYTES];
        ospop_pack5_row(&trits_buf[..max_trits], &mut out);
        out
    }

    /// Verify a stored canonical `pack5` fingerprint against the derived base-243 encoding.
    #[inline]
    pub fn verify_pack5_fingerprint(
        key_hash: &[u8; 24],
        bfp64_fold: u64,
        packed: &[u8; FP_BYTES],
    ) -> bool {
        let expected = Self::encode_pack5_fingerprint(key_hash, bfp64_fold);
        expected == *packed
    }

    /// Insert or update a direct-execution (`origin_gen == 0`) or witnessed Engram entry.
    pub fn insert(
        &mut self,
        prompt: &[u8],
        origin_gen: u8,
        witness_seal: [u8; 24],
    ) -> Option<usize> {
        let mut tokens = [0u32; 16];
        let n = prompt_to_token_hashes(prompt, &mut tokens);
        let key_hash = canonical_prompt_key_24(prompt);
        let h_words = [
            u64::from_le_bytes([
                key_hash[0],
                key_hash[1],
                key_hash[2],
                key_hash[3],
                key_hash[4],
                key_hash[5],
                key_hash[6],
                key_hash[7],
            ]),
            u64::from_le_bytes([
                key_hash[8],
                key_hash[9],
                key_hash[10],
                key_hash[11],
                key_hash[12],
                key_hash[13],
                key_hash[14],
                key_hash[15],
            ]),
            u64::from_le_bytes([
                key_hash[16],
                key_hash[17],
                key_hash[18],
                key_hash[19],
                key_hash[20],
                key_hash[21],
                key_hash[22],
                key_hash[23],
            ]),
        ];
        let bfp64_fold = state_digest_u64(&h_words);
        let pack5_fingerprint = Self::encode_pack5_fingerprint(&key_hash, bfp64_fold);

        let i0 = self.head0.hash_ngram(&tokens[..n], 0);
        let i1 = self.head1.hash_ngram(&tokens[..n], 1);
        for candidate in [i0, i1] {
            let slot = &mut self.slots[candidate];
            if !slot.occupied || ct_eq_24(&slot.key_hash, &key_hash) {
                let was_empty = !slot.occupied;
                *slot = EngramSlot {
                    occupied: true,
                    origin_gen,
                    key_hash,
                    bfp64_fold,
                    witness_seal,
                    pack5_fingerprint,
                    hits: if was_empty { 0 } else { slot.hits },
                };
                if was_empty {
                    self.entries += 1;
                }
                return Some(candidate);
            }
        }

        // Linear probe fallback inside bounded ring.
        for offset in 1..CAP {
            let idx = (i0 + offset) % CAP;
            let slot = &mut self.slots[idx];
            if !slot.occupied || ct_eq_24(&slot.key_hash, &key_hash) {
                let was_empty = !slot.occupied;
                *slot = EngramSlot {
                    occupied: true,
                    origin_gen,
                    key_hash,
                    bfp64_fold,
                    witness_seal,
                    pack5_fingerprint,
                    hits: if was_empty { 0 } else { slot.hits },
                };
                if was_empty {
                    self.entries += 1;
                }
                return Some(idx);
            }
        }
        None
    }

    /// Constant-time O(1) fast-path probe across both `EngramHasher` heads (plus short fallback probe).
    pub fn lookup(&mut self, prompt: &[u8]) -> Option<(usize, &EngramSlot<FP_BYTES>)> {
        let mut tokens = [0u32; 16];
        let n = prompt_to_token_hashes(prompt, &mut tokens);
        let key_hash = canonical_prompt_key_24(prompt);

        let i0 = self.head0.hash_ngram(&tokens[..n], 0);
        let i1 = self.head1.hash_ngram(&tokens[..n], 1);

        let mut matched_idx = None;
        for candidate in [i0, i1] {
            let slot = &self.slots[candidate];
            if slot.occupied
                && ct_eq_24(&slot.key_hash, &key_hash)
                && Self::verify_pack5_fingerprint(
                    &slot.key_hash,
                    slot.bfp64_fold,
                    &slot.pack5_fingerprint,
                )
            {
                matched_idx = Some(candidate);
                break;
            }
        }
        if matched_idx.is_none() {
            for offset in 1..CAP.min(16) {
                let idx = (i0 + offset) % CAP;
                let slot = &self.slots[idx];
                if !slot.occupied {
                    break;
                }
                if ct_eq_24(&slot.key_hash, &key_hash)
                    && Self::verify_pack5_fingerprint(
                        &slot.key_hash,
                        slot.bfp64_fold,
                        &slot.pack5_fingerprint,
                    )
                {
                    matched_idx = Some(idx);
                    break;
                }
            }
        }

        if let Some(idx) = matched_idx {
            self.slots[idx].hits = self.slots[idx].hits.saturating_add(1);
            Some((idx, &self.slots[idx]))
        } else {
            None
        }
    }

    pub fn remove_slot(&mut self, slot_idx: usize) -> bool {
        if slot_idx < CAP && self.slots[slot_idx].occupied {
            self.slots[slot_idx] = EngramSlot::empty();
            self.entries = self.entries.saturating_sub(1);
            true
        } else {
            false
        }
    }
}

#[cfg(feature = "std")]
pub mod store {
    use super::{EngramTable, canonical_prompt_key_24};
    use std::fs;
    use std::io;
    use std::path::Path;

    /// Settled `O(1)` Engram entry persisted alongside Hermes `SKILL.md` capsules.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct EngramRecord {
        pub slot: usize,
        pub prompt_key: String,
        pub response: String,
        pub skill_name: String,
        pub origin_gen: u8,
        pub hits: u32,
        pub witness_seal: [u8; 24],
    }

    /// Host-backed `EngramStore` combining O(1) index lookup with owned responses.
    pub struct EngramStore {
        table: EngramTable<256, 8>,
        records: Vec<Option<EngramRecord>>,
    }

    impl Default for EngramStore {
        fn default() -> Self {
            Self::new()
        }
    }

    impl EngramStore {
        pub fn new() -> Self {
            Self {
                table: EngramTable::new(),
                records: vec![None; 256],
            }
        }

        pub fn len(&self) -> usize {
            self.table.len()
        }

        pub fn is_empty(&self) -> bool {
            self.table.is_empty()
        }

        /// Promote a verified response (`origin_gen == 0` preferred) into O(1) Engram storage.
        pub fn promote(
            &mut self,
            prompt: &str,
            response: &str,
            skill_name: &str,
            origin_gen: u8,
            witness_seal: [u8; 24],
        ) -> Option<usize> {
            let slot = self.table.insert(prompt.as_bytes(), origin_gen, witness_seal)?;
            self.records[slot] = Some(EngramRecord {
                slot,
                prompt_key: prompt.trim().to_string(),
                response: response.to_string(),
                skill_name: skill_name.to_string(),
                origin_gen,
                hits: 0,
                witness_seal,
            });
            Some(slot)
        }

        /// Probe `EngramTable` in O(1) and return the settled response + slot metadata if verified.
        pub fn lookup(&mut self, prompt: &str) -> Option<EngramRecord> {
            let key_hash = canonical_prompt_key_24(prompt.as_bytes());
            let (slot_idx, slot) = self.table.lookup(prompt.as_bytes())?;
            if slot.key_hash != key_hash {
                return None;
            }
            if let Some(rec) = &mut self.records[slot_idx] {
                rec.hits = slot.hits;
                return Some(rec.clone());
            }
            None
        }

        pub fn entries(&self) -> Vec<&EngramRecord> {
            self.records.iter().flatten().collect()
        }

        /// Remove a promoted Engram by slot index and rebuild the hash table cleanly.
        pub fn remove(&mut self, slot_idx: usize) -> bool {
            if slot_idx >= self.records.len() || self.records[slot_idx].is_none() {
                return false;
            }
            self.records[slot_idx] = None;
            let kept: Vec<EngramRecord> = self.records.iter().flatten().cloned().collect();
            self.table = EngramTable::new();
            self.records = vec![None; 256];
            for mut rec in kept {
                if let Some(new_slot) = self.table.insert(
                    rec.prompt_key.as_bytes(),
                    rec.origin_gen,
                    rec.witness_seal,
                ) {
                    rec.slot = new_slot;
                    self.records[new_slot] = Some(rec);
                }
            }
            true
        }

        /// Save Engram entries in portable escaped TSV (`slot\torigin\tskill\tseal_hex\tprompt\tresponse`).
        pub fn save_tsv(&self, path: &Path) -> io::Result<()> {
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            let mut out = String::new();
            for rec in self.entries() {
                let seal_hex = hex_encode_24(&rec.witness_seal);
                out.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\n",
                    rec.origin_gen,
                    rec.hits,
                    escape_tsv(&rec.skill_name),
                    seal_hex,
                    escape_tsv(&rec.prompt_key),
                    escape_tsv(&rec.response),
                ));
            }
            fs::write(path, out)
        }

        /// Load Engram entries from escaped TSV if present.
        pub fn load_tsv(&mut self, path: &Path) -> io::Result<usize> {
            if !path.exists() {
                return Ok(0);
            }
            let raw = fs::read_to_string(path)?;
            let mut loaded = 0usize;
            for line in raw.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                let parts: Vec<&str> = line.split('\t').collect();
                if parts.len() != 6 {
                    continue;
                }
                let origin_gen = parts[0].parse::<u8>().unwrap_or(0);
                let skill = unescape_tsv(parts[2]);
                let Some(seal) = hex_decode_24(parts[3]) else {
                    continue;
                };
                let prompt = unescape_tsv(parts[4]);
                let response = unescape_tsv(parts[5]);
                if self.promote(&prompt, &response, &skill, origin_gen, seal).is_some() {
                    loaded += 1;
                }
            }
            Ok(loaded)
        }
    }

    fn escape_tsv(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for ch in s.chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '\t' => out.push_str("\\t"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                other => out.push(other),
            }
        }
        out
    }

    fn unescape_tsv(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut chars = s.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('t') => out.push('\t'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn hex_encode_24(bytes: &[u8; 24]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut s = String::with_capacity(48);
        for &b in bytes {
            s.push(HEX[(b >> 4) as usize] as char);
            s.push(HEX[(b & 0x0F) as usize] as char);
        }
        s
    }

    fn hex_decode_24(s: &str) -> Option<[u8; 24]> {
        if s.len() != 48 {
            return None;
        }
        let mut out = [0u8; 24];
        let b = s.as_bytes();
        for i in 0..24 {
            let hi = (b[i * 2] as char).to_digit(16)? as u8;
            let lo = (b[i * 2 + 1] as char).to_digit(16)? as u8;
            out[i] = (hi << 4) | lo;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engram_o1_pack5_roundtrip_and_normalization() {
        let mut table = EngramTable::<64, 8>::new();
        let slot_idx = table
            .insert(b"Check  Workspace   Status", 0, [0x1Cu8; 24])
            .unwrap();

        let (hit_idx, slot) = table.lookup(b"  check workspace status  ").unwrap();
        assert_eq!(hit_idx, slot_idx);
        assert_eq!(slot.hits, 1);
        assert_eq!(slot.origin_gen, 0);
        assert!(table.lookup(b"unrelated prompt").is_none());
    }
}
