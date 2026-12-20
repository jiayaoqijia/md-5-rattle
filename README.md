<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">md-5-rattle</h1>

<p align="center">
  <strong>MD5 for old protocols and formats, proved equal to RFC 1321</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/hashes/tree/master/md5"><code>md-5</code></a> of RustCrypto, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20md--5%200.11.0-26%2C140%20cases-blue" alt="tested against md-5 0.11.0: 26,140 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/MD5-broken%2C%20legacy%20use%20only-red" alt="MD5: broken, legacy use only" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/hashes/tree/master/md5"><img src="https://img.shields.io/badge/port%20of-md--5-dea584?logo=rust&amp;logoColor=white" alt="port of: md-5" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!CAUTION]
> **MD5 is broken. Don't use it for security.** An ordinary computer finds two messages with the same digest [in
> seconds](https://www.rfc-editor.org/rfc/rfc6151#section-2.1), and such attacks have worked on certificates. So an MD5
> digest doesn't show that a file or a signed text is the one you think. Use SHA-256, SHA-3 or BLAKE3 instead. The
> proofs here say that the code computes MD5, and not that MD5 is safe. [One of them](md5/proofs/Collision.antt) shows
> two different messages with the same digest.

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Old formats still need MD5: checksum files that `md5sum` wrote, the header `Content-MD5`, the function `md5` of
databases, UUIDs of version 3. This library computes it with the interface of the Rust crate, so the message may come at
once or in pieces.

```rust
use md5::{Digest, Md5};

let mut hasher = Md5::new();
hasher.update(b"message ");
hasher.update("digest");
let checksum: [u8; 16] = hasher.finalize();
assert!(checksum[..4] == [0xf9, 0x6b, 0x69, 0x7d]);

// The same at once
assert!(Md5::digest(b"message digest") == checksum);
```

| Claim | Basis |
|:--|:--|
| The digest is the one that [RFC 1321](https://www.rfc-editor.org/rfc/rfc1321) defines, for every message of whole bytes and every way to cut it into pieces | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 26,140 cases, and 10 published digests | **Tested** |
| It takes 3 to 11 % less time than the Rust crate | **Measured**, on one machine |
| It is safe to use MD5 | **No**, see above |
| The time of a call doesn't depend on the message | **No claim** |

**Related work.**
[HACL*](https://github.com/hacl-star/hacl-star/blob/f557259007db9933442dde10aa995c1b00bd3446/specs/Spec.MD5.fst) has a
verified MD5 in C, with a specification in F* that follows the same RFC, and it also takes a message in pieces. Two
projects have an MD5 in Rattle without a contract about the digest:
[johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/digest/src/legacy/md5.rt)
and
[mikolalysenko/ratnes](https://github.com/mikolalysenko/ratnes/blob/bf10ee13e8aa9abaa4133a55f4fa79dbf3a0dd59/crates/movie/src/md5.rt).
This one has the interface of the Rust crate, and proofs that its digests are those of the RFC. The parts that MD5
shares with SHA-256 come from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), by the same author.

## Features

- **The interface of `md-5` 0.11.0**: `new`, `update`, `chain_update`, `finalize`, `finalize_reset`, `reset`, `digest`
  and the others of the trait `Digest`, with the same names.
- **Proved from a short definition** that has the section numbers of the RFC, and that the proof checker runs on
  the test suite of the RFC.
- **The compression function** by itself, `block_api::compress`, also proved.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/md-5-rattle.git
cd md-5-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/md5.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/md5.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "md5_rattle")
local_path_override(module_name = "md5_rattle", path = "../md-5-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@md5_rattle//md5",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of MD5 on numbers and lists of bytes, [`md5/specs/Rfc.antt`](md5/specs/Rfc.antt). It has about a hundred
lines, with the section of RFC 1321 next to each part. These are its main ones:

```
-- 3.4: one operation, for the function `g`, the word `x`, the rotation `s` and the constant `c0`
operation g x s c0 (a ∷ b ∷ c ∷ d ∷ []) = [ d, add b (rotl s ((a + g b c d + x + c0) % 2 ^ 32)), b, c ]

operations (suc t) m from =
    operation (function t) (word_at m (get_or orders t 0)) (get_or shifts t 0) (get_or table t 0) (operations t m from)

compress abcd m = sums (operations 64 m abcd) abcd

hash abcd bytes (suc n) = compress (hash abcd bytes n) (block bytes n)

md5 message = bytes_of (hash start (pad message) (length (pad message) / 64))
```

The proof checker computes the seven digests of the RFC's [test suite](md5/proofs/Examples.antt) from this definition,
without any of the code. It also computes the 64 constants from the sine, as the RFC describes them, with a sum of 120
terms in whole numbers. And it checks that the padding ends at a whole block, and that fewer zeros wouldn't do.

```mermaid
flowchart LR
    src["<b>md5/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>md5/specs</b><br/>RFC 1321 as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>md5/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher by the message that it has got: `after message` is the hasher after that message, in whatever
pieces it came.

| Function | Promise |
|:--|:--|
| `new`, `default`, `reset` | The hasher is `after []` |
| `update`, `chain_update` | From `after message` it becomes `after (message ++ bytes)` |
| `new_with_prefix` | The hasher is `after bytes` |
| `finalize`, `finalize_into` | From `after message` they give `md5 message` |
| `finalize_reset`, `finalize_into_reset` | The same, and the hasher is `after []` again |
| `digest` | It gives `md5 bytes` |
| `clone` | The same hasher |
| `output_size` | 16 |
| `block_api::compress` | The hash value after these blocks, [`compress_all`](md5/specs/Rfc.antt) |

A length of 2^64 bits and more is taken modulo 2^64, as section 3.2 of the RFC demands.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Rfc.antt`](md5/specs/Rfc.antt) with the RFC, and read the contracts of the functions that you
  use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** The source has no branch and no table that depends on the bytes of the message,
only on its length. But no proof covers that, and the compiler behind Rattle, rustc, can add branches that the source
lacks. So don't count on it for a secret message, as in HMAC. The hasher isn't overwritten when it goes away either. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 323 | 227 | 1,188 |

The largest part is on the 64 operations: that the code's order of the variables, its constants in memory and its
shorter forms of the functions change nothing.

## Design

```mermaid
flowchart LR
    msg["pieces of<br/>the message"] --> buf["<b>buffer</b><br/>up to 63 bytes"]
    msg --> block["block<br/>64 bytes"]
    buf -- "when full" --> block
    buf -- "at the end" --> pad["<b>padding</b><br/>0x80, zeros, length"]
    pad --> block
    block --> words["<b>words</b><br/>64, each with its constant"]
    words --> rounds["<b>rounds</b><br/>4 times 16 operations"]
    state["hash value<br/>4 words"] --> rounds
    rounds --> state
    state --> out["digest<br/>16 bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class buf,pad,words,rounds step
    class out done
```

Each operation adds a word of the block and a constant, and needs the result of the one before. So the operations can't
run side by side, and the time goes into one long chain of additions and rotations. The code keeps everything else out
of that chain. First it writes the 64 words with their constants to the stack, four at a time in vectors. Then the
rounds read them from there, so each operation has one addition less.

The rounds don't move the four variables. Each operation names them in another order, and after four operations they are
back in place. The function `G` joins two parts that share no bit, so the code adds them, as the Rust crate does. Only
one of them waits for the operation before.

## API

| Part | Available |
|:--|:--|
| `Digest` | `new`, `new_with_prefix`, `update`, `chain_update`, `finalize`, `finalize_into`, `finalize_reset`, `finalize_into_reset`, `reset`, `output_size`, `digest` |
| `Md5` | `Digest`, `Default`, `Clone`, `Debug` |
| `block_api` | `compress` |
| Not in the Rust crate | `Digest::update_bytes`, which takes a `&[u8]` only |

As in the crate, the methods come from the trait, so your code has to `use md5::Digest`.

### What is missing

- The other traits of the crate `digest`: `DynDigest`, `FixedOutput`, `Update`, `Reset`, the one for HMAC, and the
  object identifier.
- `SerializableState`, and the types of `block_api` other than the function.
- The feature `zeroize`, which overwrites a hasher when it goes away.
- A `no_std` build.

### What differs

- A digest is a `[u8; 16]`. In the crate it is an `Array<u8, U16>` of the crate `hybrid-array`. Code that uses
  `&digest[..]` works with both.
- `Digest` is a trait of this library, so another library's hash function can't be put in its place.

## Use it with an AI model

[`skills/md-5-rattle`](skills/md-5-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model when not to use MD5, how to add the library to a project,
what each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/md-5-rattle
/plugin install md-5-rattle@md-5-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/md-5-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that computes a UUID of version 3 from a namespace and a name, and prove which bytes are hashed.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`md5/src`](md5/src) | The code, with its contracts |
| [`md5/specs`](md5/specs) | RFC 1321 as a definition, and the words of the contracts |
| [`md5/proofs`](md5/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 26,140 cases, and compares each with what the Rust crate 0.11.0 gives. A quarter of them
hash a message at once. A quarter hash it three times by the same hasher, in up to eight random pieces, with copies of
the hasher that go on in another way. A quarter use pieces of one length from 1 to 130 bytes, and a quarter use
`block_api::compress` from a random state. The lengths are all from 0 to 1,100, some around 64 KiB and 1 MiB, 3,000,001
and 200 random ones. The bytes are random, all 0, all 255, all high or counting up.

The same program checks ten published digests: the seven of the test suite in section A.5 of the RFC, and two sentences
and 16 MiB of pseudorandom bytes from the Rust crate's own tests. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `chain_update` adds the data twice
- `new_with_prefix` forgets the prefix
- `finalize_into_reset` gives the digest of the empty message
- a digit of the initial hash value is wrong
- the message starts as one byte long
- 56 bytes that are left get one block and not two
- the padding starts with 0x01 and not with 0x80
- the length is in bytes and not in bits
- the length has its highest byte first, as in SHA-1
- the length stands 8 bytes too early
- only the low 32 bits of a piece's length count
- a buffer that just gets full waits for the next piece
- a full buffer isn't hashed
- the bytes that filled the buffer are hashed again
- the bytes after the last block are lost
- `finalize_reset` doesn't reset
- `reset` keeps the count
- a clone has an empty buffer
- the digest has the highest byte of each word first
- `output_size` is that of SHA-1
- each step hashes the first block of the bytes
- each step hashes the first block of the list
- `F` takes `d` where `b` has a one
- `G` lacks the complement
- `H` has an "or"
- `I` lacks the complement
- a rotation of the second round is by 10
- two operations use the same word
- `b` isn't added after the rotation
- four operations are done twice
- the third round uses `G`
- two words change places at the end of four operations
- the last hash value isn't added to `d`
- a digit of one constant is wrong
- the four parts of the block overlap
- a word of the second round comes from the wrong vector
- two words of the third round change places
- the vectors of the fourth round are in another order
- four words are written to the place of others
- the constants are those of four operations later

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `md-5` 0.11.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| A message of 0 bytes | 111.5 ns | 126.0 ns | 127.5 ns |
| A message of 16 bytes | 114.3 ns | 117.7 ns | 131.3 ns |
| A message of 64 bytes | 209.5 ns | 227.8 ns | 229.6 ns |
| A message of 256 bytes | 498.7 ns | 553.1 ns | 555.2 ns |
| A message of 1,024 bytes | 1,672.1 ns | 1,872.7 ns | 1,879.7 ns |
| A message of 16,384 bytes | 24.8 µs | 27.9 µs | 27.9 µs |
| A message of 1,048,576 bytes | 1.582 ms | 1.778 ms | 1.779 ms |
| `update` with 13 bytes | 23.8 ns | 25.2 ns | 25.1 ns |
| `update` with 100 bytes | 162.8 ns | 172.0 ns | 171.9 ns |
| `finalize_reset` after 20 bytes | 114.4 ns | 121.4 ns | 123.9 ns |

For long messages, that is 0.66 GB/s here and 0.59 GB/s in Rust.

The crate has no faster code for x86-64 than the one that was timed, and the processors have no instructions for MD5.

These are the best of 9 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### What should I use instead of MD5?

SHA-256 if you have no reason for another. [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) has it in
Rattle, with proofs. For passwords, use neither: take a function made for them, such as Argon2.

### Is MD5 still fine for anything?

For formats that can't change and where nobody gains from a collision, such as finding a file that a bad disk has
changed. Nobody has published a practical way to find a message for a given digest, and [RFC
6151](https://www.rfc-editor.org/rfc/rfc6151#section-2) says that HMAC with MD5 needn't be removed from old protocols in
a hurry, but that new ones shouldn't have it.

### Does the proof protect me from collisions?

No. It says that the function is MD5, with all its faults. `md5 a ≡ md5 b` doesn't give `a ≡ b`, and
[`Collision.antt`](md5/proofs/Collision.antt) has a proof of that: two messages that differ and have the same digest.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `md-5` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //md5:md5.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

MD5 is broken, and that is no bug of this library. Nobody has audited this code. If you think
that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/md-5-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

md-5-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`md-5`](https://github.com/RustCrypto/hashes/tree/master/md5) and
[`digest`](https://github.com/RustCrypto/traits/tree/master/digest) by the RustCrypto developers, which are under the
MIT or Apache-2.0 license, as you choose. None of them has a part in this port. The buffer, the padding and their proofs
come from the SHA-256 of openssl-rattle. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
