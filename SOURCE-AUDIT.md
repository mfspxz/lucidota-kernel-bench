# SOURCE-AUDIT — code judgement of the six grabbed projects

Audited 2026-11-29 from the extracted trees in `~/workspace/kernel-bench/repos/`.
This is code judgement, not claim checking (claims: VERIFY-A.md, VERIFY-B.md,
GRAPH-AS-APP.md). Every judgement below cites file:line.

**Housekeeping:** `repos/RingKernel/` and `repos/RustCompute/` are byte-identical
copies of the same grab (`diff -rq` clean) — audited once as RustCompute/RingKernel.

**Coverage, stated plainly:** FMAG (5.4k lines) and HVM4 (6.4k lines) read
near-fully. HVM2's runtimes and test harness read. RustCompute (205k lines of
Rust in `src/` alone) and RustKernels (81k) were censused exhaustively
(stub/unsafe/test/unwrap counts per crate) and deep-read at every
claim-carrying file — queues, mapped buffers, HLC, the CUDA kernels, the
graph crates — with tests sampled per crate. Judgements about those two rest
on the census plus the sampled files named below, not on a line-by-line read
of all 286k lines.

---

## 1. RustCompute / RingKernel (Ivertowski) — Apache-2.0

### Implemented vs scaffold

**Genuinely implemented:**
- The persistent-kernel mechanism exists in native CUDA. The GPU side polls a
  volatile mapped SPSC queue in a permanent loop
  (`crates/ringkernel-cuda/src/cuda/actor_lifecycle_kernel.cu:116–151, 192–223`),
  with the queue header layout shared with the Rust side.
- Host side: `CudaMappedBuffer` + `PersistentControlBlock`
  (`crates/ringkernel-cuda/src/persistent.rs:81–302`), a real lock-free
  SPSC/MPSC queue family with cache-padded atomics
  (`crates/ringkernel-core/src/queue.rs:37, 107–311`), and an HLC whose
  tick/update use proper compare-exchange loops
  (`crates/ringkernel-core/src/hlc.rs:263, 321`).
- 2,681 lines of native `.cu` across 7 files; the CUDA crate carries the FFI
  surface (133 `unsafe` sites there, 427 workspace-wide — proportionate to
  mapped-memory/FFI work; host core has only 24).

**Scaffold / decorative:**
- The wgpu/Metal backends are scaffolded by the author's own admission
  (workspace `Cargo.toml`, per VERIFY-A). The `unimplemented!` calls in
  `crates/ringkernel-wgpu-codegen/src/dsl.rs:128–403` are *documented
  transpiler markers* ("must not be called directly") — a legitimate pattern,
  not hidden stubs, but the backend behind them has no persistent-kernel
  support.
- The cuda-codegen **work-stealing scheduler is partially decorative**:
  generated code selects a victim and counts a steal request, while the steal
  itself is emitted as a comment —
  `// TODO(scheduler): implement atomic steal from best_victim's queue`
  (`crates/ringkernel-cuda-codegen/src/ring_kernel.rs:1449`, siblings at
  1484, 1500, 1526). Generated kernels compile; that scheduler feature
  doesn't exist.
- `backend_stub.rs` is an honest feature-off stub macro (errors, never fake
  success) — the right way to stub.

**Sprawl:** `ringkernel-core` is 58k lines and contains S3 cloud checkpoint
storage (`cloud_storage.rs:1–25`), `auth.rs` (35 pub fns), `security.rs`
(64 pub fns), alerting, and a 3,338-line observability module. This is an
ringkernel-core is 58k lines; the GPU mechanism (queues, HLC, mapped buffers, CUDA kernels) is a small part of it. The rest
is cloud storage, auth, alerting, and observability that no GPU claim depends on.

### Quality and soundness

- **Testing is far above solo-project norm:** 2,168 `#[test]` in 301
  `#[cfg(test)]` modules; sampled tests are behavioural, not filler —
  lifecycle, restart policies, pool exhaustion, exact struct-size assertions
  for GPU cache efficiency (`crates/ringkernel-core/src/actor.rs:769–917`).
- **Five cargo-fuzz targets** (transpilers, HLC, IR builder, message queue —
  `fuzz/fuzz_targets/`) and **TLA+ specifications** for actor lifecycle, HLC,
  K2K delivery, migration, tenant isolation (`docs/verification/*.tla`).
  Almost nobody ships either; he ships both.
- Counterweight: **1,428 `unwrap`/`expect`/`panic!` sites in non-test code**
  — high for a runtime library other people would embed.

### Performance claims

The mechanism is physically plausible: host-side injection is a volatile
write to mapped memory, and tens of nanoseconds is the right order of
magnitude (`docs/benchmarks/ACADEMIC_PROOF.md:133–135` reports p50 70 ns).
But the numbers discipline is poor:

- The same quantity is **30 ns** in `docs/05-gpu-backends.md:328` and
  `docs/10-performance.md:315`, **55 ns** in
  `docs/01-architecture-overview.md:11, 29`, and **75 ns** in
  `ACADEMIC_PROOF.md:15`.
- The headline **"11,327×"** compares injection against a **317 µs**
  "traditional" baseline while the same documents put `cudaLaunchKernel` at
  **10–30 µs** (`docs/10-performance.md:325`). The multiplier is measured
  against a framework round-trip, not a kernel launch — a straw baseline.
- The raw data (`target/criterion/`, `benchmark_results/h100_20260416/`) is
  **not in the tree**, so none of it is independently checkable from the repo.

**Verdict:** mechanism real and implemented as described; magnitude
plausible; multipliers are marketing. Take the design, discount the tables.

---

## 2. RustKernels (Ivertowski) — Apache-2.0

### Implemented vs scaffold

The central fact: **zero `unsafe` in 81k lines of Rust — nothing in this
repo touches a GPU.** A "kernel" here is an async host-Rust trait
implementation (`crates/rustkernel-core/src/traits.rs:308–322`
`BatchKernel::execute`, `:396–411` `RingKernelHandler::handle`), executed
in-process on CPU. GPU deployment is intended via RingKernel transpilation,
but handler bodies use `RwLock`, `Vec`, and std throughout — not the
restricted DSL the transpiler consumes. It depends on the *published*
ringkernel 0.4.2 (`Cargo.toml:80–84`), not on any GPU code of its own.

As shipped, RustKernels is a **CPU kernel/actor framework with a GPU
vocabulary**. The domain logic itself is real working code (e.g. accounting
chart-of-accounts mapping, `crates/rustkernel-accounting/src/coa_mapping.rs`).

### A proven algorithm defect

`rustkernel-graph`'s PageRank computes the **transposed** ranking.
`CsrGraph::from_edges` keys CSR rows by source
(`crates/rustkernel-graph/src/types.rs:37–61`), so `neighbors(i)` returns
*out*-edges (`types.rs:78–86`). `iterate_step` then sums
`prev_scores[neighbor] / out_degree(neighbor)` over node *i*'s out-neighbours
(`crates/rustkernel-graph/src/centrality.rs:131–145`) — rank flows backwards
along every edge. It also leaks dangling-node mass (no redistribution;
teleport is `(1-d)/n`, `centrality.rs:125`), so scores don't sum to 1.

The tests cannot catch this: the convergence test's fixture is a 4-node
cycle, where in-edges equal out-edges (`centrality.rs:1044–1056`). Louvain
is better — real modularity and delta-modularity math
(`crates/rustkernel-graph/src/community.rs:18, 74–75`, greedy loop at
206–222) — but it was not verified against a reference implementation here.

### Quality and soundness

- 878 `#[test]`, but the count is inflated: every kernel carries a metadata
  test asserting its id/domain strings (`coa_mapping.rs:385–390` is the
  type specimen). Behavioural tests exist and are genuine but small-fixture
  (`coa_mapping.rs:392–410`).
- Clean error discipline (thiserror), no unsafe, uniform structure across
  20 crates — uniform to the point of templated: 14 domain crates of near-
  identical shape reads as generated breadth.
- `crates/rustkernel-core/src/license.rs:1–10` is an **enterprise
  license-enforcement / feature-gating module**, ported from his commercial
  .NET Orleans licensing system, sitting inside the Apache-2.0 core. Inert
  without keys, but it reveals the tree's origin: a commercial product port,
  not a clean-room open-source design.

**Verdict:** harvest the domain logic selectively; fix PageRank before any
use on a directed graph (Mneme's is directed); ignore the "GPU-accelerated"
label as shipped.

---

## 3. FMAG (JangaFX) — MIT

The tightest code in the set.

- The VM is 24 lines and exactly implements the spec
  (`lib/fmag_vm.c:10–23`), using `fmaf` deliberately so CPU results agree
  with GPU bit-for-bit (`fmag_vm.c:18–20`).
- The **superoptimizer is real**: candidate sequences are verified
  *exhaustively over the domain* for arity-1 targets
  (`tools/superopt.c:139–157`; `verify_samples = 0` means exhaustive),
  against double-precision references (`tools/superopt.c:30–42`).
- Its output is documented like a numerics paper: `tools/std/std.fsl:1–30`
  tabulates every math function's instruction count and worst-case ULP
  error for both build modes.
- Lowering performs true if-conversion into a single predicated block
  (`lib/fmag_lower.c:2, 211–212`) — the divergence-free claim has code
  behind it.
- Weaknesses: **no test suite anywhere in the tree** (zero asserts in the
  library); correctness rests on the superoptimizer's exhaustive checks of
  stdlib sequences, not on tests of the IR/optimizer/lowering passes.
  Allocation results are used unchecked throughout
  (`lib/fmag_ir.c:7, 29, 42`; wrappers at `lib/fmag_util.c:49–51`) — an
  infallible-arena-allocator contract, idiomatic for a game-engine vendor,
  but a robustness flag for the assembler parsing untrusted input.

**Verdict:** take it. The mechanism, the encoding, and the verified math
library are the asset; at 5.4k lines, re-expression in Rust is equally
viable.

---

## 4. HVM2 (HigherOrderCO) — Apache-2.0

- **Best testing pattern in the set:** `tests/run.rs` executes every test
  program through the Rust, C, and (feature-gated) CUDA binaries and asserts
  byte-equal output (`tests/run.rs:53–64`) — true differential testing
  across three implementations of one semantics, plus insta snapshot tests.
- The lock-free redex machinery is as designed: redexes are claimed by
  atomic swap on `APair(AtomicU64)` (`src/hvm.rs:24, 490–494`), ports pack
  tag+value into 32 bits (`src/hvm.h:36–40`), and the eight-rule dispatch
  is a single tag-pair table (VERIFY-A §3).
- **74,000 MIPS, judged:** the paper itself scopes it — "74,000 MIPS in a
  shader-like functional program (i.e., a 'tree-map' operation)"
  (`paper/HVM2.typst:973`; progression at `:13`). That is the
  embarrassingly-parallel best case. The honest general anchor is the
  single-thread 400 MIPS figure. The code that would have to carry the
  claim — `src/hvm.cu` (2,404 lines) plus the swap-based redex discipline —
  is real and the claim is plausible *for that workload class*; it is not a
  general-programme rate, and upstream itself steers production to `gen-c`
  (CUDA "less stable", README via VERIFY-A).
- Only 3 `#[test]` in the Rust code — testing lives in the program corpus
  and the differential harness, which fits an evaluator. The repo is a
  frozen 2024 snapshot; judge it as a finished artifact.

**Verdict:** take the design (port packing, rule table, redex discipline)
and the differential-testing pattern. The durable asset is the design; the
paper specifies it well enough to re-implement against.

---

## 5. HVM4 (HigherOrderCO) — NO LICENSE: re-implementation difficulty only

No code is quoted or taken; this section judges only how hard a clean-room
Rust port would be.

- **Bounded target:** one file, 6,435 lines, depending only on libc and
  `sys/mman` (`src/hvm.c:7–14`). No threading anywhere — a sequential
  evaluator, which removes the hardest porting risk entirely.
- **Clean internal decomposition:** term/tag layer (~lines 40–630),
  interning (~899), parser (~1762–3648), the WNF evaluator with one
  function per interaction family (`wnf_app_lam` at 3732, `wnf_app_sup`,
  `wnf_dup_*`, ~3648–5552), CLI/runtime shell (~5552–6435). The evaluator
  core is roughly **1,900 of the 6,435 lines**; the rest is parser, printer,
  and CLI.
- **A port has three independent legs to stand on:** the semantics are
  specified in prose (`docs/theory/interaction_calculus.md`, `docs/hvm/` —
  67 doc files); the behaviour is pinned by **219 golden tests** whose
  expected outputs are embedded as comments in each file
  (`devs/test/_all_.sh` header documents the format); and the C original
  can be compiled in seconds as a differential oracle during development
  (without copying it).
- **Fiddly parts:** the auto-duplication machinery (the
  `devs/test/autodup_*.hvm` test cluster) and the parser/printer surface.
  The interaction rules themselves are the easy part.

**Difficulty verdict: moderate-low.** This is the most tractable large
re-implementation in the set — a spec, a conformance corpus, and an oracle
all exist.

---

## 6. graph-as-app (Ivertowski) — CC BY 4.0 artifacts, proprietary subject

What the artifacts actually prove, and no more:

- **The logs are genuine output of a real, large codebase.** They are
  cargo-test transcripts of a proprietary `rustgraph_engine` crate
  (`docs/evaluation/h100_2026-04-23/dataflow_m0/audit_variance.log` shows
  its build warnings, including `ringkernel-cuda@1.1.0`), whose test binary
  held 1,974 tests (`scale_sweep.log`, tail: "1973 filtered out").
- **The headline numbers are in the logs verbatim:** 5501.2 Mmsg/s at 1M
  actors (`scale_sweep.log:511–512`); audit posting ≈5,447 Mpost/s at
  500K accounts (`audit_scale_sweep.log:25`). But the workload is a
  fixed-fanout flood — 5 messages per actor, uniform shape — the
  friendliest possible workload for a dataflow substrate. No irregular or
  adversarial workload appears anywhere in the set.
- **"Multi-GPU PageRank 134 GB/s" is a bandwidth figure wearing a PageRank
  label:** the log records NVLink byte throughput during 20 iterations
  over a synthetic 1M-node graph, total 4.769 ms
  (`docs/evaluation/h100_2026-04-23_mgpu/mgpu_pagerank_e2e.log:24–25`).
- **Reproducibility is nominal.** The manifest honestly records
  `git_dirty_files: 31` and a skipped build step
  (`docs/evaluation/h100_2026-04-23/manifest.json`), and the producing code
  is closed — so the artifacts prove "a real ~2,000-test proprietary
  codebase produced these outputs on an H100 on 2026-04-23", and nothing
  stronger. Nobody can re-run the experiment from what is published.
- `pseudocode/tick_loop.cu` is 59 lines of commented skeleton
  (`:31–57`) — it documents the Drain→Process→Emit→Commit design; it is
  not evidence about the substrate's implementation.
- One unresolvable wrinkle: the Apr-20 session's README repeats
  `gpu_ms 0.909` with 5500.5 Mmsg/s where Apr-23 logs 5501.2
  (`docs/evaluation/h100_2026_04_20/dataflow_m0/README.md:38`) — consistent
  with deterministic GPU timing, and equally consistent with a carried-over
  table. The artifacts cannot distinguish the two.

**Verdict:** the paper's *design* (one fixed tick loop; apps as actor
classes) is the takeaway. The empirical claims are plausible-but-sealed:
real logs, friendly workloads, closed code, dirty tree.

---

## Ranked harvest list

**Take as code (licenses permit):**
1. **FMAG** (MIT) — VM semantics, 16-byte NaN-boxed encoding, and the
   superoptimizer-verified math library. Highest value per line in the set.
2. **HVM2** (Apache-2.0) — as a reference implementation for experimental
   graph-reduction work; more importantly its *pattern*: three
   implementations differentially tested against each other.
3. **RustCompute mechanisms, not the platform** (Apache-2.0) — the lock-free
   queues (`queue.rs`), HLC (`hlc.rs`), and mapped-buffer/ControlBlock
   design (`persistent.rs`, `actor_lifecycle_kernel.cu`). Do not import the
   58k-line core wholesale; the S3/auth/observability mass comes with it.
4. **RustKernels domain kernels, selectively** (Apache-2.0) — the
   accounting/compliance/banking bodies are real working domain code.
   The graph crate only after fixing PageRank's direction and dangling
   mass (centrality.rs:131–145).

**Re-implement (design is the asset):**
5. **HVM4 evaluator** — from `docs/theory/` + the 219 golden tests, with
   the C binary as a development oracle. Unlicensed: nothing copied.
6. **Graph-as-app tick-loop substrate** — Drain→Process→Emit→Commit over
   persistent actors; a design pattern, re-expressible on RingKernel's
   open substrate. The proprietary RustGraph itself is untouchable and
   unverifiable.

**Ignore / vapour:**
7. RustCompute's wgpu/Metal backends (author-admitted scaffold), its
   generated work-stealing scheduler (TODO comments where the steal should
   be), and the "11,327×" comparison tables (straw baseline).
8. RustKernels' "GPU-accelerated" framing as shipped — zero GPU code —
   and its license-gating module.
9. graph-as-app's "134 GB/s PageRank" framing — an NVLink bandwidth
   number, not a graph-analytics result.

---

## Overall judgement

**Ivertowski (RustCompute, RustKernels, graph-as-app)** is a genuinely
capable systems programmer, and the core mechanism of his stack is real:
persistent GPU kernels polling mapped lock-free queues exist in CUDA,
are tested at a scale (2,168 tests, fuzz targets, TLA+ specs) far above
solo-project norms, and the graph-as-app logs show the same discipline
applied to measurement capture. Two systematic weaknesses recur across
everything he ships:

1. **Breadth outruns depth.** ~286k lines of Rust across two repos in
   under a year. The centre (queues, actors, CUDA kernels) is solid; the
   perimeter (S3 storage, licensing, auth, 14 templated domain crates, a
   decorative generated scheduler) is breadth-first scaffolding, and at
   least one shipped algorithm (PageRank) is wrong in a way his test
   fixtures structurally cannot detect.
2. **Numbers discipline lags engineering discipline.** Headline figures
   drift between his own documents (30/55/75 ns for one quantity),
   comparison tables use straw baselines (317 µs vs his own 10–30 µs
   launch figure), and his strongest empirical work (graph-as-app) is
   sealed behind proprietary code — careful logs of an experiment nobody
   can re-run.

Apply a discount factor to his prose; not to his code's existence. The
code is real, the centre holds, the marketing layer inflates it.

**The other two authors, for contrast:** HigherOrderCO's HVM2/HVM4 are
the most rigorous artefacts in the set — paper-specified semantics,
differential testing across implementations, golden-test corpora; HVM4's
only defect for our purposes is legal, not technical. JangaFX's FMAG is
the most craftsmanlike per line — a 24-line VM, an exhaustive
superoptimizer, ULP-documented numerics — with the opposite testing
posture (verification by construction instead of a test suite).
