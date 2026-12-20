// Copyright 2026 The md-5-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The digests of one line of the test file, one after the other. tests/oracle compiles this file too, against the Rust
// crate, so both programs make the same calls.

use crate::bytes;
use md5::block_api;
use md5::{Digest, Md5};

pub fn digests(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    match kind {
        b'w' => whole(&data),
        b'p' => pieces(&data, &bytes::cuts(seed, len), seed),
        b's' => small(&data, (seed % 130 + 1) as usize),
        _ => blocks(&data, seed),
    }
}

/// One message at once
fn whole(data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&Md5::digest(data)[..]);
    out.extend_from_slice(&Md5::new_with_prefix(data).finalize()[..]);
    let mut hasher = Md5::default();
    hasher.update(data);
    out.extend_from_slice(format!("{:?}", hasher).as_bytes());
    out.extend_from_slice(&hasher.finalize()[..]);
    out
}

/// The same message in pieces, by a hasher that gets others before it, and a copy that goes on in another way
fn pieces(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = Md5::new();
    let mut digest = Md5::digest(b"");
    for round in 0..3 {
        let mut from = 0;
        for (i, &to) in cuts.iter().enumerate() {
            hasher.update(&data[from..to]);
            from = to;
            if (seed >> i) % 4 == round {
                let mut other = hasher.clone();
                other.update(&data[..to / 2]);
                out.extend_from_slice(&other.chain_update("another ending").finalize()[..]);
            }
        }
        match round {
            0 => digest = hasher.finalize_reset(),
            1 => hasher.finalize_into_reset(&mut digest),
            _ => hasher.clone().finalize_into(&mut digest),
        }
        out.extend_from_slice(&digest[..]);
    }
    hasher.reset();
    out.extend_from_slice(&hasher.finalize()[..]);
    out
}

/// Pieces of one length
fn small(data: &[u8], piece: usize) -> Vec<u8> {
    let mut hasher = Md5::new();
    for chunk in data.chunks(piece) {
        hasher.update(chunk);
    }
    hasher.finalize()[..].to_vec()
}

/// The compression function alone, from any state
fn blocks(data: &[u8], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut state = [0u32; 4];
    for word in state.iter_mut() {
        *word = random.next() as u32;
    }
    let mut blocks: Vec<[u8; 64]> = Vec::new();
    for chunk in data.chunks_exact(64) {
        let mut block = [0u8; 64];
        block.copy_from_slice(chunk);
        blocks.push(block);
    }
    block_api::compress(&mut state, &blocks);
    let mut out: Vec<u8> = Vec::new();
    for word in state {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out
}
