// Copyright 2026 The md-5-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Digests that others published.

use md5::{Digest, Md5};

/// Messages, and their digests in hexadecimal
const KNOWN: [(&str, &str); 9] = [
    // The test suite of RFC 1321, section A.5
    ("", "d41d8cd98f00b204e9800998ecf8427e"),
    ("a", "0cc175b9c0f1b6a831c399e269772661"),
    ("abc", "900150983cd24fb0d6963f7d28e17f72"),
    ("message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
    ("abcdefghijklmnopqrstuvwxyz", "c3fcd3d76192e4007dfb496cca67e13b"),
    ("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789", "d174ab98d277d9f5a5611c2c9f419d9f"),
    (
        "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
        "57edf4a22be3c955ac49da2e2107b67a",
    ),
    // Two sentences of the Rust crate's tests/data/md5_kat.blb
    ("The quick brown fox jumps over the lazy dog", "9e107d9d372bb6826bd81d3542a419d6"),
    ("The quick brown fox jumps over the lazy dog.", "e4d909c290d0fb1ca068ffaddf22cbd0"),
];

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

fn same(what: &str, digest: &[u8], wanted: &str) -> usize {
    if hex(digest) == wanted {
        0
    } else {
        println!("wrong: {}", what);
        1
    }
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    for (message, digest) in KNOWN {
        wrong += same(message, &Md5::digest(message)[..], digest);
    }

    // 16 MiB of pseudorandom bytes, with the byte 42 after each 1024 (the Rust crate's tests/mod.rs, `md5_rand`)
    let mut hasher = Md5::new();
    let (mut x, mut y, mut z, mut w) = (0x0787_3b4au32, 0xfaab_8ffeu32, 0x1745_980fu32, 0xb0ad_b4f3u32);
    let mut buffer = [0u8; 1024];
    for _ in 0..16 * 1024 {
        for chunk in buffer.chunks_exact_mut(4) {
            let t = x ^ (x << 11);
            x = y;
            y = z;
            z = w;
            w = w ^ (w >> 19) ^ (t ^ (t >> 8));
            chunk.copy_from_slice(&w.to_le_bytes());
        }
        hasher.update(&buffer);
        hasher.update([42]);
    }
    wrong += same("16 MiB", &hasher.finalize()[..], "61aec26f1b909578ef638ae02dac0977");
    (wrong, KNOWN.len() + 1)
}
