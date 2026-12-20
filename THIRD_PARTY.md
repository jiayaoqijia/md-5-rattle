# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## openssl-rattle

By the same author, under the GNU General Public License, version 3.
[Its SHA-256](https://github.com/jiayaoqijia/openssl-rattle/tree/main/crypto/sha256) has the same padding and the same
buffer, so these files are adapted from it, and have its copyright line:

| Files | Follow |
|:--|:--|
| `md5/specs/Rfc.antt`, `md5/specs/Internal.antt` | The form of the definition, the padding and the words of the contracts in `crypto/sha256/specs` |
| `md5/src/hasher.rt` | The buffer and the padding in `crypto/sha256/src` |
| `md5/proofs/Chain.antt`, `md5/proofs/Update.antt`, `md5/proofs/Final.antt`, `md5/proofs/Lib.antt`, `md5/proofs/Invariants.antt` | The proofs on these in `crypto/sha256/proofs` |

`md5/proofs/Rounds.antt` and the tests are adapted from [sha1-rattle](https://github.com/jiayaoqijia/sha1-rattle), also
by the same author and under the same license. Some of it goes back to openssl-rattle.

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The buffer in
`md5/src/hasher.rt` comes from openssl-rattle, where its structure follows `include/crypto/md32_common.h`. It is a
modified port, and says so at its top. No other file here follows one of OpenSSL's.

## The Rust crates `md-5` and `digest`

By the RustCrypto developers, under the [MIT](licenses/md-5/LICENSE-MIT) or
[Apache-2.0](licenses/md-5/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `md5/src/digest.rt` | The names and signatures of the trait `Digest` in `digest` 0.11.3 |
| `md5/src/hasher.rt`, `md5/src/block_api.rt` | The names and signatures of `Md5` and `block_api::compress` in `md-5` 0.11.0 |
| `tests/vector_test/src/published.rs` | Two sentences of the tests of `md-5`, and the test with 16 MiB |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## RFC 1321

`md5/specs/Rfc.antt` was written from the text of [RFC 1321](https://www.rfc-editor.org/rfc/rfc1321) by Ronald Rivest.
`tests/vector_test/src/published.rs` and `md5/proofs/Examples.antt` have the test suite of its section A.5. Nothing
comes from the C program in the RFC, which is under a license of RSA Data Security.

## The collision

The two messages in `md5/proofs/Collision.antt` are the pair on [Peter Selinger's
page](https://www.mscs.dal.ca/~selinger/md5collision/) about MD5 collisions, byte for byte. He gives it as an example
for the method of Xiaoyun Wang and Hongbo Yu.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
