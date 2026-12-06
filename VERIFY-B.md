# KERNEL-VERIFY-B — HVM4 + RustKernels (+ graph-as-app lookup)

Verified 2026-11-29 (~08:10–08:20 UTC) against primary sources: the repos themselves
(GitHub repo pages, API metadata, READMEs, bend2.dev, lib.rs/docs.rs) and, per operator
order, the actual codeload tarballs of each canonical repo, extracted and counted locally.
File counts below are counted from the extracted trees, not from READMEs.

Method note / cross-check: Zack's table lists RingKernel at 725 tracked files. The
RingKernel repo (mivertowski/RustCompute, grabbed below as the graph-as-app host) extracts
to **exactly 725 files** — the table's counts use this same tree-count method, which is
why both counts in this report match the claims to the file.

---

## 1. HVM4 — HigherOrderCO

### Verdicts

| Claim | Verdict | Evidence |
|---|---|---|
| Exists | **PROVEN** | github.com/HigherOrderCO/HVM4, public, 560 commits, 132 stars, 29 forks |
| Canonical repo | **PROVEN** | https://github.com/HigherOrderCO/HVM4 (HigherOrderCO = Victor Taelin's Higher Order Company, the Bend/HVM org) |
| 305 tracked files | **PROVEN — exact** | Extracted tarball tree count: **305**. Breakdown: `src/` 1, `devs/` 233, `docs/` 67, root 4 (.gitignore, AGENTS.md, CLAUDE.md, README.md) |
| Language: C | **PROVEN, with nuance** | The runtime is a *single* C file: `src/hvm.c`, 6,435 lines. By file count the repo is mostly HVM test/bench programs (226 `.hvm`, 5 `.hvm4`) and Markdown docs (70 `.md`), plus 1 `.ts`, 1 `.sh`. GitHub classifies the repo as C; bend2.dev calls it "Higher Order Company's C evaluator for the Interaction Calculus" |
| Function: "Interaction Calculus" | **PROVEN** | README line 1: "HVM is a high-performance runtime for the Interaction Calculus"; theory doc in-tree at `docs/theory/interaction_calculus.md` |
| License | **NONE FOUND** | No LICENSE/COPYING file anywhere in the full 305-file tree; no license grant in README/AGENTS.md/CLAUDE.md. Default copyright applies — see harvest note |
| Last activity | **PROVEN** | Repo created 2025-11-08. HEAD commit `6defdfc7dae2a3cca5dd6e74ed0612385b5646a8`; tarball file mtimes (codeload stamps commit times) put HEAD at **2026-05-30**. Issues/PRs active into 2026 (PR #58 opened 2026-05-08). Pre-launch: README says "you're here before launch. Use at your own risk." 0 releases, 1 tag |

### What HVM4 specifically is, and how it differs from HVM2

HVM4 is HigherOrderCO's current-generation, clean-slate evaluator for the **Interaction
Calculus** — lambda calculus extended with explicit duplication (DUP) and superposition
(SUP), which enables optimal lazy evaluation/sharing via interaction-net graph rewriting.
Terms are 64-bit words (8-bit tag, 24-bit extension, 32-bit payload); the four core
interactions are APP-LAM, DUP-SUP, APP-SUP, DUP-LAM. Arithmetic distributes over
superpositions (`&{1, 2} + 10` evaluates to both 11 and 12), and the default run mode
*collapses* superpositions (`-C10`).

Per bend2.dev ("Four generations", HigherOrderCO's own Bend 2 site): HVM4 follows the
HVM1, HVM2 and HVM3 runtime experiments. **HVM2 was the production generation behind
Bend 1** — a massively parallel interaction-net reducer (the table's "Parallel graph
reduction", Rust/C/CUDA, GPU-capable). HVM4 is a different line: a minimal, single-file,
CPU-only C reference evaluator with native superposition semantics that the released
Bend 2 does not expose — and released Bend 2 doesn't use HVM4 either; it runs on the
separate BendRT runtime. HVM4 has **no GPU backend**: a Metal implementation ("WNF in
Metal") exists only as open issue #30, not shipped code.

### Build requirements

Trivial: `clang -O2 -o src/hvm src/hvm.c` — one file, no build system, no dependencies.
Tests: `./devs/test/_all_.sh`. Run: `hvm devs/test/file.hvm -s -C10`.

### Harvest note

The reusable mechanism is the *design*, not the code: the Interaction Calculus evaluator
architecture (64-bit tagged terms, DUP/SUP optimal sharing, superposition + collapse
semantics, the four interaction rules) is fully documented in-tree (`docs/theory/`,
`docs/hvm/`) in 67 doc files. **License constraint is the blocker for code reuse: with no
license file or grant, the C source is all-rights-reserved by default — copying `hvm.c`
into the estate is not licensed.** The clean path is a Rust re-implementation from the
published calculus/docs (ideas and algorithms are not copyrightable; the expression is).
6,435 lines of single-file C is also a tractable re-implementation target if the
semantics prove out in the kernel benchmarks.

### Download record

- Ref grabbed: `refs/heads/main` of HigherOrderCO/HVM4 (HEAD `6defdfc…`)
- Tarball: `~/workspace/kernel-bench/tarballs/HVM4-main.tar.gz` — 87,153 bytes,
  sha256 `f5d89d69987ef714c0ab1dbd08a814d3e82b73748b4558b4bb98eced63cb8f43`
- Extracted to `~/workspace/kernel-bench/repos/HVM4/` — **305 files**

---

## 2. RustKernels — mivertowski

### Verdicts

| Claim | Verdict | Evidence |
|---|---|---|
| Exists | **PROVEN** | github.com/mivertowski/RustKernels, public, created 2026-01-12 |
| Canonical repo | **PROVEN** | https://github.com/mivertowski/RustKernels — exact name match, Rust, domain-crate structure (see candidates below) |
| 247 tracked files | **PROVEN — exact** | Extracted tarball tree count: **247**. Breakdown: root 7, `.github/` 4, `scripts/` 2, `docs/` 33, `crates/` 201 |
| Language: Rust | **PROVEN** | 155 of 247 files are `.rs` (rest: 52 `.md`, 23 `.toml`, 5 `.py`, 4 `.yml`, 2 `.sh`, misc). GitHub API primary language: Rust. Workspace `edition = "2024"`, `rust-version = "1.85"` |
| Function: "Domain-specific compute kernels" | **PROVEN — and understated** | README/docs.rs: **106 kernels across 14 domain-specific crates**, built on RingKernel. 'GPU-accelerated' is the author's label: no GPU code exists in the tree (SOURCE-AUDIT §2). Workspace actually holds 20 crates: 14 domain crates (graph, ml, compliance, temporal, risk, banking, behavioral, orderbook, procint, clearing, treasury, accounting, payments, audit) + core, derive, ecosystem, cli, python, and the `rustkernels` facade. Dual execution modes: Batch (10–50 µs) and Ring / persistent-actor (100–500 ns) — author-reported figures, not independently verified here |
| License | **PROVEN: Apache-2.0** | LICENSE file in tree (11,357 B, Apache-2.0 header confirmed) and `license = "Apache-2.0"` in workspace Cargo.toml |
| Last activity | **PROVEN** | API `pushed_at` 2026-06-12 (any ref). Main-branch content is older: newest tarball file mtime **2026-02-07**, corroborated by PyPI `rustkernels` release Feb 7, 2026. Workspace version 0.4.0. 5 stars, 0 forks, 3 open issues |

### Candidates considered and rejected

- **NiekAukes/rust-kernels** (hyphenated): a small CUDA support library for a University
  of Twente hybrid-compiler research project. Name/language only; function does not
  match "domain-specific compute kernels". Rejected.
- **aubreygjh/RustGraph**, **maheshwarLigade/rustygraph**, **deargen/rust-graph**, etc.:
  different authors, different projects, different names. Rejected.
- mivertowski/RustKernels is the unambiguous match: exact name, Rust, domain crates,
  and the file count matches to the file (247).

### Build requirements

Rust 1.85+ (Edition 2024). The workspace is self-contained for its internal crates (path
dependencies inside `crates/`). GPU execution routes through the RingKernel framework
(RustCompute, published on crates.io as `ringkernel`; README lists it as a path
dependency in the original layout) and CUDA for GPU backends. `rustkernel-python` is
excluded from default workspace members (needs Python dev headers + maturin).

### Harvest note

**License is permissive: Apache-2.0 — code may be taken, with attribution and NOTICE
preservation.** No re-implementation needed on legal grounds.

The novel/reusable layer is the kernel catalog + the `rustkernel-core` registry/traits/
K2K message machinery over RingKernel. Most relevant to Zack's graph-kernel table:
**`rustkernel-graph` (15 files)** — `centrality.rs` (PageRank), `community.rs` (Louvain),
`cycles.rs` (cycle detection), plus `gnn.rs`, `motif.rs`, `paths.rs`, `similarity.rs`,
`topology.rs`, `metrics.rs`. That is a direct, licensed implementation of three of the
six rows in the graph-kernel applicability table (PageRank → Mneme, Louvain → concept
clustering, cycle detection → workflow validation), in Rust, in the estate's language.
Caveats: (1) harvest value is *chained* — GPU paths depend on RingKernel/RustCompute
(VERIFY-A's subject; also Apache-2.0, also grabbed below); (2) all performance figures
in the README are the author's own claims and were not benchmarked in this lane.

### Download record

- Ref grabbed: `refs/heads/main` of mivertowski/RustKernels
- Tarball: `~/workspace/kernel-bench/tarballs/RustKernels-main.tar.gz` — 897,996 bytes,
  sha256 `5ac0f43ee6ba78b7a8c4e3e808f6b27f0b793b6c5f2bf433ac309002f45ff522`
- Extracted to `~/workspace/kernel-bench/repos/RustKernels/` — **247 files**

---

## 3. "Graph as app" by the RustKernels author

Author identification: **PROVEN** — RustKernels' workspace Cargo.toml lists
`authors = ["Michael Ivertowski"]`; GitHub profile `mivertowski` = Michael Ivertowski.
His other projects: DotCompute (C#/.NET compute framework), RustCompute (RingKernel),
Orleans.GpuBridge.Core, DataSynth / VynFi / VynCo (synthetic financial data, commercial).

### Standalone "graph-as-app" project: NOT FOUND

No repo by this author named or described as "graph-as-app", "GraphApp", "graph app",
or "app-graph" was located. This is a statement about the searches below, not about the
author's full body of work (private repos, if any, are invisible to this method).
Searches run (2026-11-29):

1. `mivertowski github repositories graph app`
2. `mivertowski RustGraph github`
3. `"VynGraph" mivertowski github`
4. `"mivertowski" RustGraph repository graph application`
5. `github mivertowski "graph-app" OR "GraphApp" OR "graph as an app"`
6. `mivertowski repositories DotCompute RustCompute RingKernel full list`
7. `"mivertowski/RustGraph" OR "mivertowski" "RustGraph" GPU application repository`
8. `mivertowski.github.io graph app AccNet showcase application`
9. GitHub profile page fetch (pinned repos only surfaced: DotCompute, Orleans.StateMachine
   fork, Orleans.GpuBridge.Core, RustCompute, RustKernels)

### Nearest candidates — verified

**(a) AccNet (`ringkernel-accnet`, inside mivertowski/RustCompute) — strongest match.**
A *showcase application* whose entire subject is a graph: it "transforms traditional
double-entry bookkeeping into a graph representation" (lib.rs crate page) and ships as a
runnable GUI application — in the grabbed tree its `src/` contains `gui/`, `bin/`,
`actors/`, `analytics/`, `kernels/`, `fabric/`, `models/` (45 files in the crate).
Features: force-directed network visualization, fraud detection (circular flows,
threshold clustering, Benford's Law), GAAP compliance checking, PageRank kernel.
Published on crates.io (1.1.0, 2026-04-20), **Apache-2.0**. Run:
`cargo run -p ringkernel-accnet --release [--features cuda]`.
Sibling showcase app: **ProcInt** (`ringkernel-procint`) — process intelligence via
Directly-Follows Graph mining from event streams.
If "graph as app" meant "his graph, packaged as a deployable application", AccNet is it —
but it is a crate inside RustCompute, not a standalone repo.

**(b) RustGraph — named predecessor, no public repo located.** RustCompute's CHANGELOG
(0.4.0, 2026-01-25) and release notes state ~7,000+ lines of proven GPU infrastructure
were *extracted from RustGraph into RingKernel*. Every search for a RustGraph repo by
this author returned unrelated projects (an anomaly-detection paper's code, a code-nav
tool, etc.). Verdict: existence as a named internal predecessor **PROVEN** (his own
changelog); existence as a public repo **UNKNOWN** — likely private, deleted, or renamed
into RustCompute.

**(c) VynGraph — spec name only.** RustCompute 1.1.0 (2026-04-20) adds "VynGraph NSAI
integration points": PROV-O provenance headers on K2K envelopes, per-tenant K2K
isolation, hot rule reload. No standalone repo or product page located; appears to be an
integration target/spec inside RustCompute, under his "Vyn" commercial brand (VynFi,
VynCo). Verdict: **UNKNOWN** as a standalone project.

### Download record (host repo of candidate (a))

- Ref grabbed: `refs/heads/main` of mivertowski/RustCompute
- Tarball: `~/workspace/kernel-bench/tarballs/RustCompute-main.tar.gz` — 4,418,620 bytes,
  sha256 `2ae05de3ce1334677a89e0a8c94d1bc50d4affc9a3f414e22c57f8131ca0a1df`
- Extracted to `~/workspace/kernel-bench/repos/RustCompute/` — **725 files**
  (ringkernel-accnet: 45; ringkernel-graph: 13). LICENSE: Apache-2.0. Newest file
  mtime 2026-08-26 — this is his most recently active Rust repo.

---

## Summary table

| Project | Repo | Files (claimed → counted) | Language | License | Function claim |
|---|---|---|---|---|---|
| HVM4 | HigherOrderCO/HVM4 | 305 → **305** ✓ | C (single-file runtime; repo mostly .hvm tests + docs) | **None** — re-implement, don't copy | Interaction Calculus — PROVEN |
| RustKernels | mivertowski/RustKernels | 247 → **247** ✓ | Rust | Apache-2.0 — code takeable | Domain-specific kernels — PROVEN (106 kernels, 14 domain crates) |
| Graph-as-app | not found standalone; AccNet inside mivertowski/RustCompute | RustCompute 725 total (accnet 45) | Rust | Apache-2.0 | AccNet = bookkeeping-as-graph GUI app — PROVEN as candidate, not as a standalone repo |

All three tarballs + extracted trees are banked under `~/workspace/kernel-bench/`
(`tarballs/`, `repos/`). Nothing was built, per the original mission constraint.
