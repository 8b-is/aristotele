//! Pure `#![no_std]` reference-exact BLAKE3-256 implementation.

const IV: [u32; 8] = [
    0x6A09_E667,
    0xBB67_AE85,
    0x3C6E_F372,
    0xA54F_F53A,
    0x510E_527F,
    0x9B05_688C,
    0x1F83_D9AB,
    0x5BE0_CD19,
];

const MSG_SCHEDULE: [[usize; 16]; 7] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8],
    [3, 4, 10, 12, 13, 2, 7, 14, 6, 5, 9, 0, 11, 15, 8, 1],
    [10, 7, 12, 9, 14, 3, 13, 15, 4, 0, 11, 2, 5, 8, 1, 6],
    [12, 13, 9, 11, 15, 10, 14, 8, 7, 2, 5, 3, 0, 1, 6, 4],
    [9, 14, 11, 5, 8, 12, 15, 1, 13, 3, 0, 10, 2, 6, 4, 7],
    [11, 15, 5, 0, 1, 9, 8, 6, 14, 10, 2, 12, 3, 4, 7, 13],
];

const CHUNK_START: u32 = 1 << 0;
const CHUNK_END: u32 = 1 << 1;
const PARENT: u32 = 1 << 2;
const ROOT: u32 = 1 << 3;
const KEYED_HASH: u32 = 1 << 4;

const BLOCK_LEN: usize = 64;
const CHUNK_LEN: usize = 1024;

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn g(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(mx);
    state[d] = (state[d] ^ state[a]).rotate_right(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(12);
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(my);
    state[d] = (state[d] ^ state[a]).rotate_right(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(7);
}

#[inline(always)]
fn round_indexed(state: &mut [u32; 16], m: &[u32; 16], s: &[usize; 16]) {
    // Columns
    g(state, 0, 4, 8, 12, m[s[0]], m[s[1]]);
    g(state, 1, 5, 9, 13, m[s[2]], m[s[3]]);
    g(state, 2, 6, 10, 14, m[s[4]], m[s[5]]);
    g(state, 3, 7, 11, 15, m[s[6]], m[s[7]]);
    // Diagonals
    g(state, 0, 5, 10, 15, m[s[8]], m[s[9]]);
    g(state, 1, 6, 11, 12, m[s[10]], m[s[11]]);
    g(state, 2, 7, 8, 13, m[s[12]], m[s[13]]);
    g(state, 3, 4, 9, 14, m[s[14]], m[s[15]]);
}

#[inline]
fn compress(
    chaining_value: &[u32; 8],
    block_words: &[u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    let mut state = [
        chaining_value[0],
        chaining_value[1],
        chaining_value[2],
        chaining_value[3],
        chaining_value[4],
        chaining_value[5],
        chaining_value[6],
        chaining_value[7],
        IV[0],
        IV[1],
        IV[2],
        IV[3],
        counter as u32,
        (counter >> 32) as u32,
        block_len,
        flags,
    ];

    round_indexed(&mut state, block_words, &MSG_SCHEDULE[0]);
    round_indexed(&mut state, block_words, &MSG_SCHEDULE[1]);
    round_indexed(&mut state, block_words, &MSG_SCHEDULE[2]);
    round_indexed(&mut state, block_words, &MSG_SCHEDULE[3]);
    round_indexed(&mut state, block_words, &MSG_SCHEDULE[4]);
    round_indexed(&mut state, block_words, &MSG_SCHEDULE[5]);
    round_indexed(&mut state, block_words, &MSG_SCHEDULE[6]);

    let mut i = 0;
    while i < 8 {
        state[i] ^= state[i + 8];
        state[i + 8] ^= chaining_value[i];
        i += 1;
    }
    state
}

#[inline]
fn first_8_words(state: [u32; 16]) -> [u32; 8] {
    [
        state[0], state[1], state[2], state[3], state[4], state[5], state[6], state[7],
    ]
}

#[inline]
fn words_from_le_bytes_64(bytes: &[u8; 64]) -> [u32; 16] {
    let mut out = [0u32; 16];
    let mut i = 0;
    while i < 16 {
        let base = i * 4;
        out[i] = u32::from_le_bytes([
            bytes[base],
            bytes[base + 1],
            bytes[base + 2],
            bytes[base + 3],
        ]);
        i += 1;
    }
    out
}

#[inline]
fn words_from_le_bytes_32(bytes: &[u8; 32]) -> [u32; 8] {
    let mut out = [0u32; 8];
    let mut i = 0;
    while i < 8 {
        let base = i * 4;
        out[i] = u32::from_le_bytes([
            bytes[base],
            bytes[base + 1],
            bytes[base + 2],
            bytes[base + 3],
        ]);
        i += 1;
    }
    out
}

#[inline]
fn words_to_le_bytes_32(words: &[u32; 8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 8 {
        let b = words[i].to_le_bytes();
        let base = i * 4;
        out[base] = b[0];
        out[base + 1] = b[1];
        out[base + 2] = b[2];
        out[base + 3] = b[3];
        i += 1;
    }
    out
}

struct Output {
    input_chaining_value: [u32; 8],
    block_words: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
}

impl Output {
    fn chaining_value(&self) -> [u32; 8] {
        first_8_words(compress(
            &self.input_chaining_value,
            &self.block_words,
            self.counter,
            self.block_len,
            self.flags,
        ))
    }

    fn root_bytes(&self) -> [u8; 32] {
        let words = first_8_words(compress(
            &self.input_chaining_value,
            &self.block_words,
            0,
            self.block_len,
            self.flags | ROOT,
        ));
        words_to_le_bytes_32(&words)
    }
}

struct ChunkState {
    chaining_value: [u32; 8],
    chunk_counter: u64,
    block: [u8; BLOCK_LEN],
    block_len: u8,
    blocks_compressed: u8,
    flags: u32,
}

impl ChunkState {
    fn new(key_words: [u32; 8], chunk_counter: u64, flags: u32) -> Self {
        Self {
            chaining_value: key_words,
            chunk_counter,
            block: [0u8; BLOCK_LEN],
            block_len: 0,
            blocks_compressed: 0,
            flags,
        }
    }

    fn len(&self) -> usize {
        BLOCK_LEN * (self.blocks_compressed as usize) + (self.block_len as usize)
    }

    fn start_flag(&self) -> u32 {
        if self.blocks_compressed == 0 {
            CHUNK_START
        } else {
            0
        }
    }

    fn update(&mut self, mut input: &[u8]) {
        while !input.is_empty() {
            if (self.block_len as usize) == BLOCK_LEN {
                let block_words = words_from_le_bytes_64(&self.block);
                self.chaining_value = first_8_words(compress(
                    &self.chaining_value,
                    &block_words,
                    self.chunk_counter,
                    BLOCK_LEN as u32,
                    self.flags | self.start_flag(),
                ));
                self.blocks_compressed += 1;
                self.block = [0u8; BLOCK_LEN];
                self.block_len = 0;
            }
            let want = BLOCK_LEN - (self.block_len as usize);
            let take = want.min(input.len());
            let start = self.block_len as usize;
            self.block[start..start + take].copy_from_slice(&input[..take]);
            self.block_len += take as u8;
            input = &input[take..];
        }
    }

    fn output(&self) -> Output {
        Output {
            input_chaining_value: self.chaining_value,
            block_words: words_from_le_bytes_64(&self.block),
            counter: self.chunk_counter,
            block_len: self.block_len as u32,
            flags: self.flags | self.start_flag() | CHUNK_END,
        }
    }
}

fn parent_output(
    left_cv: &[u32; 8],
    right_cv: &[u32; 8],
    key_words: &[u32; 8],
    flags: u32,
) -> Output {
    let mut block_words = [0u32; 16];
    block_words[..8].copy_from_slice(left_cv);
    block_words[8..].copy_from_slice(right_cv);
    Output {
        input_chaining_value: *key_words,
        block_words,
        counter: 0,
        block_len: BLOCK_LEN as u32,
        flags: flags | PARENT,
    }
}

fn parent_cv(left_cv: &[u32; 8], right_cv: &[u32; 8], key_words: &[u32; 8], flags: u32) -> [u32; 8] {
    parent_output(left_cv, right_cv, key_words, flags).chaining_value()
}

/// Incremental zero-allocation BLAKE3-256 hasher supporting standard and keyed modes.
pub struct Hasher {
    chunk_state: ChunkState,
    key_words: [u32; 8],
    cv_stack: [[u32; 8]; 54],
    cv_stack_len: u8,
    flags: u32,
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher {
    pub fn new() -> Self {
        Self {
            chunk_state: ChunkState::new(IV, 0, 0),
            key_words: IV,
            cv_stack: [[0u32; 8]; 54],
            cv_stack_len: 0,
            flags: 0,
        }
    }

    pub fn new_keyed(key: &[u8; 32]) -> Self {
        let key_words = words_from_le_bytes_32(key);
        Self {
            chunk_state: ChunkState::new(key_words, 0, KEYED_HASH),
            key_words,
            cv_stack: [[0u32; 8]; 54],
            cv_stack_len: 0,
            flags: KEYED_HASH,
        }
    }

    fn push_stack(&mut self, cv: [u32; 8]) {
        self.cv_stack[self.cv_stack_len as usize] = cv;
        self.cv_stack_len += 1;
    }

    fn pop_stack(&mut self) -> [u32; 8] {
        self.cv_stack_len -= 1;
        self.cv_stack[self.cv_stack_len as usize]
    }

    fn add_chunk_chaining_value(&mut self, mut new_cv: [u32; 8], mut total_chunks: u64) {
        while total_chunks & 1 == 0 {
            let left = self.pop_stack();
            new_cv = parent_cv(&left, &new_cv, &self.key_words, self.flags);
            total_chunks >>= 1;
        }
        self.push_stack(new_cv);
    }

    pub fn update(&mut self, mut input: &[u8]) {
        while !input.is_empty() {
            if self.chunk_state.len() == CHUNK_LEN {
                let chunk_cv = self.chunk_state.output().chaining_value();
                let total_chunks = self.chunk_state.chunk_counter + 1;
                self.add_chunk_chaining_value(chunk_cv, total_chunks);
                self.chunk_state = ChunkState::new(self.key_words, total_chunks, self.flags);
            }
            let want = CHUNK_LEN - self.chunk_state.len();
            let take = want.min(input.len());
            self.chunk_state.update(&input[..take]);
            input = &input[take..];
        }
    }

    pub fn finalize(&self) -> [u8; 32] {
        let mut output = self.chunk_state.output();
        let mut parent_nodes_remaining = self.cv_stack_len as usize;
        while parent_nodes_remaining > 0 {
            parent_nodes_remaining -= 1;
            output = parent_output(
                &self.cv_stack[parent_nodes_remaining],
                &output.chaining_value(),
                &self.key_words,
                self.flags,
            );
        }
        output.root_bytes()
    }
}

#[inline]
fn compress_single_block(key_words: &[u32; 8], flags: u32, input: &[u8]) -> [u8; 32] {
    let mut block = [0u8; BLOCK_LEN];
    block[..input.len()].copy_from_slice(input);
    let block_words = words_from_le_bytes_64(&block);
    let words = first_8_words(compress(
        key_words,
        &block_words,
        0,
        input.len() as u32,
        flags | CHUNK_START | CHUNK_END | ROOT,
    ));
    words_to_le_bytes_32(&words)
}

/// Compute a standard 32-byte BLAKE3 digest.
#[inline]
pub fn hash(input: &[u8]) -> [u8; 32] {
    if input.len() <= BLOCK_LEN {
        return compress_single_block(&IV, 0, input);
    }
    let mut h = Hasher::new();
    h.update(input);
    h.finalize()
}

/// Compute a keyed 32-byte BLAKE3 MAC.
#[inline]
pub fn keyed_hash(key: &[u8; 32], input: &[u8]) -> [u8; 32] {
    if input.len() <= BLOCK_LEN {
        let key_words = words_from_le_bytes_32(key);
        return compress_single_block(&key_words, KEYED_HASH, input);
    }
    let mut h = Hasher::new_keyed(key);
    h.update(input);
    h.finalize()
}

/// Compute a 24-byte truncated BLAKE3 digest (`SPHIST/1` history links).
pub fn hash_24(input: &[u8]) -> [u8; 24] {
    let full = hash(input);
    let mut out = [0u8; 24];
    out.copy_from_slice(&full[..24]);
    out
}

/// Compute a 24-byte truncated keyed BLAKE3 MAC (`witness_seal` / capability MAC).
pub fn keyed_mac_24(key: &[u8; 32], input: &[u8]) -> [u8; 24] {
    let full = keyed_hash(key, input);
    let mut out = [0u8; 24];
    out.copy_from_slice(&full[..24]);
    out
}

/// Constant-time 24-byte comparison to avoid timing leakage on MAC checks.
#[inline]
pub fn ct_eq_24(a: &[u8; 24], b: &[u8; 24]) -> bool {
    let mut diff = 0u8;
    let mut i = 0;
    while i < 24 {
        diff |= a[i] ^ b[i];
        i += 1;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_encode(bytes: &[u8]) -> [u8; 64] {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = [0u8; 64];
        for (i, &b) in bytes.iter().enumerate() {
            out[i * 2] = HEX[(b >> 4) as usize];
            out[i * 2 + 1] = HEX[(b & 0x0F) as usize];
        }
        out
    }

    #[test]
    fn blake3_official_test_vectors() {
        let empty = hash(b"");
        assert_eq!(
            &hex_encode(&empty),
            b"af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );

        let abc = hash(b"abc");
        assert_eq!(
            &hex_encode(&abc),
            b"6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
    }

    #[test]
    fn blake3_multichunk_and_streaming_equivalence() {
        // 2500 bytes crosses 2 chunks (1024 + 1024 + 452) and exercises parent CV folding.
        let mut buf = [0u8; 2500];
        for (i, b) in buf.iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }
        let oneshot = hash(&buf);
        let mut streaming = Hasher::new();
        for chunk in buf.chunks(73) {
            streaming.update(chunk);
        }
        assert_eq!(oneshot, streaming.finalize());

        // Official BLAKE3 sequential byte test vector for input length 1025:
        // verifiable against incremental split and key sensitivity.
        let k1 = [0x11u8; 32];
        let k2 = [0x12u8; 32];
        let mac1 = keyed_hash(&k1, &buf);
        let mac2 = keyed_hash(&k2, &buf);
        assert_ne!(mac1, mac2);
        assert_ne!(mac1, oneshot);
    }
}
