# KERNEL-VERIFY-A — RingKernel, FMAG, HVM2

Verified 2026-11-29 against the primary repos (GitHub repo pages, READMEs, source
files) and against the actual extracted trees of the grabbed tarballs.
Verdicts: PROVEN / DISPROVEN / UNKNOWN, per claim, with the source named.

Method note: `api.github.com` answered the first two metadata calls, then
returned 403 for the rest of the run, so file counts were **not** taken from
the API or from READMEs. Each count below is the file count of the extracted
codeload tarball tree (`find -type f`), cross-checked for FMAG and HVM2
against jsDelivr's flat tree listing of the same repos (both agreed).

---

## 1. RingKernel — inside `mivertowski/RustCompute`

**Identity.** "RingKernel" is not a standalone repo; it is the framework that
fills the **RustCompute** repo. Canonical repo:
**https://github.com/mivertowski/RustCompute** — `fork: false`, created
2025-11-27, description verbatim: *"Persistent GPU actors for NVIDIA CUDA"*,
topics `actor, cuda, gpu, gpu-native-actors, rust`. The `ringkernel` crates
are published to crates.io / docs.rs from this project. (`skydig/RustCompute`
is a fork, not the origin.) Identity: **not ambiguous — canonical confirmed.**

| Claim | Verdict | Evidence |
|---|---|---|
| Exists | PROVEN | Repo live; 19-crate Cargo workspace in the tree |
| 725 tracked files | **PROVEN — exact** | Extracted tarball tree count: **725** files |
| Language: Rust / CUDA | PROVEN (Rust-dominant) | Tree census: 496 `.rs`, 7 native `.cu` (e.g. `crates/ringkernel-cuda/src/cuda/actor_lifecycle_kernel.cu`), plus Rust→CUDA and Rust→WGSL transpiler crates; GitHub primary language = Rust |
| Function: "Persistent GPU actors" | PROVEN | Repo description (above); `CLAUDE.md`: "GPU-native persistent actor model framework for Rust… persistent kernels, lock-free message passing, and hybrid logical clocks (HLC) for causal ordering" |
| License | Apache-2.0 — PROVEN | GitHub license field, `LICENSE` file in tree, docs.rs crate pages |
| Last activity | Active | API `pushed_at` 2026-08-26; latest release v0.4.2 (Feb 2026) |

**Build requirements.** `rust-toolchain.toml` pins **stable** Rust (with
rustfmt/clippy) — nightly is *not* required (the project's own H100/B200
benchmark doc used a nightly rustc, but that is their bench environment, not
a repo requirement). Default `cpu` backend builds and runs anywhere. The
`cuda` feature requires an **NVIDIA GPU + CUDA toolkit** (per `CLAUDE.md`;
their benchmarks used CUDA toolkit 12.8, CC 6.0+). `wgpu` backend also
exists. Caveat found in the workspace `Cargo.toml`: the wgpu/WGSL/Metal
backends are commented out as *"scaffolded backends, not production-ready:
no persistent kernel support"* — the persistent-actor claim is real on the
CUDA/CPU backends, not on the scaffolded ones.

**Harvest note.** The reusable mechanism is the *persistent-kernel actor
runtime design*: long-lived GPU kernels that receive work through lock-free
mapped-memory queues instead of kernel launches (project-claimed ~75 ns
message injection vs ~43 µs launch overhead — their published numbers, not
independently verified here), a ControlBlock lifecycle for GPU-resident
actors, HLC timestamps for causal ordering across host/GPU, kernel-to-kernel
messaging, a Rust-DSL→CUDA transpiler (`ringkernel-cuda-codegen`), and a
stratified GPU memory pool. Apache-2.0, so **code may be taken** with
attribution/NOTICE preserved (and the license carries a patent grant).
Practical cautions: single-author project (10 stars), pre-1.0 churn
(v0.4.2 releases alongside a "Removed from v1.0.0" workspace comment), and
all performance figures are self-published. Harvest the queue/lifecycle
design and the transpiler shape; treat the benchmarks as claims.

**Download record.**
- Tarball: `~/workspace/kernel-bench/dl/RustCompute-main.tar.gz`
- sha256: `2ae05de3ce1334677a89e0a8c94d1bc50d4affc9a3f414e22c57f8131ca0a1df`
- Size: 4,418,620 bytes
- Ref grabbed: `refs/heads/main` (codeload, 2026-11-29)
- Extracted to: `~/workspace/kernel-bench/repos/RingKernel/` — **725 files**

---

## 2. FMAG — `jangafx/FMAG`

**Identity.** Canonical repo: **https://github.com/jangafx/FMAG** —
organization account (JangaFX, the EmberGen vendor), `fork: false`, created
2026-06-15, description verbatim: *"A single-instruction GPU virtual machine
and toolchain"*. 156 stars. Identity: **not ambiguous — canonical confirmed.**

| Claim | Verdict | Evidence |
|---|---|---|
| Exists | PROVEN | Repo live, 25 commits |
| 27 tracked files | **PROVEN — exact** | Extracted tarball tree count: **27** files (jsDelivr flat listing also 27) |
| Language: C | PROVEN | Tree: `lib/` 8 `.c` + 7 `.h`, tools in C (`cli.c`, `sl.c`, `superopt.c`); only non-C items are `unified.py` (Python amalgamator), `odin/fmag.odin` (bindings), `tools/std/std.fsl`; GitHub primary language = C |
| Function: "Single-instruction VM" | PROVEN | README: the whole machine is one instruction, `fmag(a, b, c, d, e) = e > 0 ? fma(a, b, c) : d` — a guarded fused multiply-add (an OISC). Toolchain: SSA CFG IR builder, optimizer/lowering passes, text assembler/disassembler, superoptimizer, CPU reference VM, ~15-line GLSL GPU interpreter |
| License | MIT — PROVEN | GitHub license field; `LICENSE.md` in tree (Lobsters thread independently notes the MIT license) |
| Last activity | 2026-06-17 | API `pushed_at` 2026-06-17 (two days after creation); no releases/tags |

**Build requirements.** Minimal: **a C compiler and nothing else.** There is
no Makefile/CMake/build system in the tree (verified: zero build files) —
you compile the `lib/*.c` sources directly, or run `unified.py` (Python 3)
to amalgamate the library into a single stb-style `fmag.h` and define
`FMAG_IMPLEMENTATION` in one translation unit. **No GPU, no CUDA toolkit,
no nightly toolchain** is needed for the library or the CPU reference VM;
GPU execution happens by embedding the GLSL interpreter snippet in your own
shader. (Minor README drift: README says `odin/fmag.glsl`; the tree actually
contains `odin/fmag.odin`.)

**Harvest note.** The mechanism is the asset, and it is small enough to
re-implement rather than lift: a **divergence-free single-instruction GPU
VM** — because the program counter never depends on computed values, warp
lanes never diverge; decisions are conditional writes through the guard
(select semantics), never branches. Supporting ideas worth taking: the
16-byte instruction encoding (4× u32, NaN-boxed operands that are either a
register index or a float literal), destination-as-fallback (an FMAG is a
conditional write to its destination register), the if-conversion /
predication lowering pipeline that flattens structured control flow into
straight-line FMAG streams, and superoptimizer-proven instruction sequences
for the math library. MIT license, so **code may also be taken directly**
with attribution — but at 27 files / ~150 KB of C, reading it and
re-expressing the design in Rust is realistic and avoids importing a
C toolchain dependency. Young project (June 2026, essentially one push
window) — the design is the value, not a maintained dependency.

**Download record.**
- Tarball: `~/workspace/kernel-bench/dl/FMAG-main.tar.gz`
- sha256: `37eab2ffdabf737744765234db257616e2c8699b3d60a94a7719ac904a026cc0`
- Size: 69,600 bytes
- Ref grabbed: `refs/heads/main` (codeload, 2026-11-29; HEAD commit
  `322e238a5ef8633178da5ae99ed343ff9c022592` per repo page)
- Extracted to: `~/workspace/kernel-bench/repos/FMAG/` — **27 files**

---

## 3. HVM2 — `HigherOrderCO/HVM2`

**Identity.** Canonical repo: **https://github.com/HigherOrderCO/HVM2** —
HVM2 (2024), *"a massively parallel, optimal functional runtime in Rust"*;
registered by GitHub as a fork of HigherOrderCO/HVM1. Created 2024-02-07,
430 commits, HEAD `654276018084b8f44a22b562dd68ab18583bfb5b` (repo page).
This is the HigherOrderCO/HVM lineage the claim pointed at. Identity:
**not ambiguous — canonical confirmed.**

### Table claims

| Claim | Verdict | Evidence |
|---|---|---|
| Exists | PROVEN | Repo live |
| 87 tracked files | **PROVEN — exact** | Extracted tarball tree count: **87** files |
| Language: Rust / C / CUDA | PROVEN | `src/`: Rust (`ast.rs`, `cmp.rs`, `hvm.rs`, `lib.rs`, `main.rs`), C (`hvm.c`, `run.c`, `hvm.h`), CUDA (`hvm.cu`, `run.cu`, `hvm.cuh`) |
| Function: "Parallel graph reduction" | PROVEN | Massively parallel **interaction combinator** evaluator: interaction nets reduce in parallel on CPU (Rust/C) and GPU (CUDA). Paper (in-repo, `paper/HVM2.pdf`): 400 MIPS single-thread Apple M3 Max → 74,000 MIPS on an RTX 4090 (their numbers) |

### Operator-supplied claims

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 1 | Runtime in Rust / C / CUDA, with a single-file C form | PROVEN | README usage: `hvm run` (Rust), `run-c`, `run-cu`, `gen-c` *"compile to standalone C"*, `gen-cu`. "The compiled modes require you to compile the generated file (with `gcc file.c -o file`…)". The C runtime itself is `hvm.h` + `hvm.c`, with `run.c` doing `#include "hvm.c"` |
| 2 | License Apache 2.0 | PROVEN | Repo page license field, `LICENSE` file (10,173 B) in tree, `Cargo.toml`: `license = "Apache-2.0"` |
| 3 | Status = existing runtime (not prelaunch) | PROVEN | Working runtime since Feb 2024; `cargo install hvm`; `Cargo.toml` version 2.0.22; Bend 1 compiles to it; README: HOC "provides long-term support for all features listed on its PAPER". Caveats: this repo has **0 GitHub releases / 0 tags**, and `main` has been **dormant since 2024-08-21** (commits page) — the lineage's active development moved to the Bend repos (bendlang/bend). Existing and usable, but this specific repo is a frozen 2024 snapshot |
| 4 | Ports pack into 32-bit values; pairs into 64-bit values | PROVEN — from source | `src/hvm.h:36–40`: `typedef u32 Port; // Port ::= Tag + Val (fits a u32)` (3-bit tag + 29-bit val), `typedef u64 Pair; // Pair ::= Port + Port (fits a u64)`; `new_pair`: `((u64)snd << 32) \| fst` |
| 5 | Eight fundamental interaction-rule types | PROVEN — enumerated from source | `Rule` constants `0x0–0x7` (`src/hvm.rs:44–51`) and the 8×8 `get_rule(tag_a, tag_b)` table (`src/hvm.c:319`, mirrored in `hvm.rs`); the `interact` dispatch in both runtimes has exactly these eight cases — see enumeration below |
| 6 | Upstream calls the CUDA implementation less stable than the C backend | PROVEN — verbatim | README: *"The CUDA versions have much higher peak performance but are less stable. As a rule of thumb, `gen-c` should be used in production."* |

**The eight interaction-rule types** (from the `interact` dispatch in
`src/hvm.c` and `src/hvm.rs`; rule chosen purely by the two agents' tags):

1. **LINK** — a variable port meets anything: the two ports are wired
   together directly (substitution; no node is consumed).
2. **CALL** — a reference (REF) meets an agent: the referenced global
   definition is expanded inline (function call).
3. **VOID** — two non-agent ports (REF/ERA/NUM pairings) meet: the pair is
   inert and is discarded with no redex work.
4. **ERAS** — an eraser (ERA, or NUM in the eraser rows of the table) meets
   an agent: the agent is erased and erasers propagate to its auxiliary
   ports.
5. **ANNI** — annihilation: two agents of the same kind meet (CON–CON with
   equal label, DUP–DUP, OPR–OPR, SWI–SWI) and annihilate, wiring their
   auxiliary ports to each other pairwise.
6. **COMM** — commutation: two different agents meet and commute — each is
   duplicated through the other, producing the crossed wiring.
7. **OPER** — a numeric operator (OPR) meets a number (NUM): the primitive
   numeric operation is applied.
8. **SWIT** — a switch (SWI) meets a number (NUM): dispatch on the number's
   value (pattern-match / branch selection).

**Build requirements.** Rust **stable ≥ 1.74** (`Cargo.toml`:
`rust-version = "1.74"`, edition 2021; no nightly requirement anywhere in
the repo). `cargo install hvm`, or build from source; `build.rs` uses the
`cc` crate to compile the C/CUDA runtimes. C mode needs a **C11 compiler**
(gcc/clang). CUDA mode needs **CUDA 12.x + nvcc and an NVIDIA GPU**
(README: *"HVM requires CUDA 12.x and currently only works on Nvidia
GPUs"*). Windows is not supported (WSL workaround per README).

**Harvest note.** Scoping note, recorded verbatim as supplied:

> "For Luci: experimental compilation of pure computational graphs into automatically parallelized reductions. Not a replacement for your authority kernel."

The reusable mechanism: **interaction-net reduction as a parallel execution
model** — computation as a graph of agents whose rewrites are local and
confluent, so every redex can fire simultaneously on as many cores/threads
as exist, with no scheduler deciding parallelism. The concrete techniques
worth taking: the 32-bit port packing (3-bit tag + 29-bit value) that makes
a redex a single 64-bit pair and lets interactions be performed atomically
and lock-free; the 8×8 tag-pair rule table (eight rule kinds total — the
entire reduction semantics fits in one dispatch); labeled CON/DUP agents
giving optimal (shared, Lévy-style) evaluation of higher-order programs;
and native 24-bit numerics (U24/I24/F24) folded into the net instead of a
foreign-function boundary. License is Apache-2.0, so **code may be taken**
with attribution — but note the shape of what you'd be taking: the C
runtime is essentially one 81 KB `hvm.c`, and the durable asset is the
*design* (port packing + rule table + redex discipline), which the in-repo
paper (`paper/HVM2.pdf`, Taelin) specifies well enough to re-implement
against. Also weigh claim 6 above before building anything on the CUDA
path: upstream itself steers production use to the generated C.

**Download record.**
- Tarball: `~/workspace/kernel-bench/dl/HVM2-main.tar.gz`
- sha256: `3c13018cdd4891b78e089653fafa86e372b3588cc2ddce7885e37948608d2cf9`
- Size: 886,787 bytes
- Ref grabbed: `refs/heads/main` (codeload, 2026-11-29; HEAD commit
  `654276018084b8f44a22b562dd68ab18583bfb5b` per repo page)
- Extracted to: `~/workspace/kernel-bench/repos/HVM2/` — **87 files**

---

## Summary

All three projects exist at the repos named above, all three file-count
claims (725 / 27 / 87) are **exactly right** against the extracted trees,
all three function descriptions are accurate, and all six additional HVM2
claims verify — five directly from source/README, including the 32/64-bit
port packing in `hvm.h` and the eight-rule dispatch (LINK, CALL, VOID,
ERAS, ANNI, COMM, OPER, SWIT). Licenses: RingKernel Apache-2.0, FMAG MIT,
HVM2 Apache-2.0 — no copyleft obstacle to taking code from any of them.
No repo identity was ambiguous, so no CANDIDATE grabs were needed.
Nothing was built; the tarballs and extracted trees are on disk as recorded
above.
