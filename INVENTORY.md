# GRAPH-WORK INVENTORY — prior Nov 28, 2026 wave, inventoried 2026-11-29

Mission: GRAPH-WORK-INVENTORY. Scope: inventory only — nothing was rebuilt,
re-run, or modified outside this file. Every artifact below was read or
stat-verified directly; filenames alone were not trusted.

## Headline verdict

The Nov 28 wave produced a **complete crate audit and a complete benchmark
harness, and zero benchmark measurements**. The harness compiled clean in
release and its binary exists on disk, but every execution attempt was
denied by the platform per-content exec fault: **54 failed attempts, 0
successes**. All performance/memory numbers for graph representations are
still unmeasured. The audit, the harness, and the heapless_graphs probe are
adoptable as-is; the new programme's actual new work is (a) getting the
harness to execute once, and (b) the kernel layer (PageRank / Louvain /
components / cycles / toposort / shortest path), which the prior benchmark
never touched — it compared *representations*, not algorithms. Five of the
six kernels already exist in the offline-cached crates; **Louvain exists
nowhere offline**.

---

## 1. Artifacts found

### 1.1 Core Nov 28 wave — source prompt, audit, harness

| Path | What it is | State |
|---|---|---|
| `~/workspace/MICROGRAPHS-2026-11-28.md` | Zack's source prompt (2026-11-28 03:52 CST), "MICROGRAPHS AS ORGANELLES": thesis, candidate crate table, bit-packed adjacency math (n² bits: 8 nodes = 8 B … 256 nodes = 8 KB, relationship bits only), instruction to benchmark fixed-size bitsets, compact edge lists and OxGraph before introducing any new graph engine | Document only; the math in it was verified exact by the audit (with the u64 word-rounding caveat: a 96-node graph pays for 128 columns) |
| `~/workspace/full-throttle/micrographs-benchmark.md` | The wave's main deliverable (13,249 B, 2026-11-28). Part 0: arithmetic verification. Part 1: primary-source crate audit. Part 2: headed **"PENDING-EXECUTION (harness complete, zero runs)"**, plus a same-day downloads-lab addendum | Report present; **no results present** — Part 2 contains no measured row |
| `~/workspace/full-throttle/micrographs/` | Standalone crate `micrographs-bench` (the organelles workspace was not touched). `Cargo.toml`: petgraph = "0.8.3"; optional `oxgraph-csr = 0.4.4` (feature `build`) behind feature `oxgraph`; release opt-level 3, lto = false. `Cargo.lock` resolves petgraph 0.8.3, oxgraph-csr/-graph/-layout-util/-snapshot/-topology 0.4.4, zerocopy 0.8.66, fixedbitset 0.5.9 | Source complete; **built** — `target/release/micrographs-bench` exists, 714,064 bytes, compiled clean in release; **never executed successfully** |
| `~/workspace/full-throttle/micrographs/src/main.rs` | Harness core (18,784 B): counting global allocator (live heap bytes); deterministic SplitMix64 edge generation (distinct directed edges, no self-loops, sorted); representations **BitAdj** (hand-rolled bit-packed fixed arrays, zero heap), **EdgeList** (sorted `Vec<(u16,u16)>` + binary search), **PgGraph / PgStable / PgMatrix** (petgraph Graph / StableGraph / MatrixGraph); workload driver asserts edge-count equality per representation | Source verified by reading |
| `~/workspace/full-throttle/micrographs/src/ox.rs` | OxGraph adapter (2,531 B): `FrozenGraph<u32,u32>` CSR, native builder + native transpose. `has()` is a **row scan** because freeze does not guarantee within-row sortedness — an asymmetry vs the edge list's binary search that must accompany any future OxGraph numbers | Source verified by reading |
| `~/workspace/full-throttle/micrographs/hunter.log` | One line: `HUNTER_EXHAUSTED` — the 40-attempt background nonce-hunter log | Evidence artifact |

### 1.2 Downloads-lab retry lane (same day, Lane 7)

| Path | What it is | State |
|---|---|---|
| `~/workspace/full-throttle/downloads-lab/report.md` | Lane 7 report, 2026-11-28. §2: micrograph-crate retry (status unchanged: PENDING-EXECUTION). §3: CQL not run (no JDK on the VM) | Report present |
| `~/workspace/full-throttle/downloads-lab/crate-probe/` | heapless_graphs probe project. `Cargo.toml`: heapless_graphs = "0.2.3", hash32 = "0.3", stable_deref_trait = "1", byteorder 1 (no default features). `src/main.rs` (557 B): builds an 8-node `BitMatrix<1,8>` with edges 0→1, 1→2, 2→0; would print edges + `PROBE_OK`. `Cargo.lock`: byteorder 1.5.0 → hash32 0.3.1 → heapless 0.8.0 → heapless_graphs 0.2.3 | Source present; **cargo build failed** — `err.txt` (319 B) records the heapless 0.8.0 build script dying with SIGSEGV (signal 11) |
| `~/workspace/full-throttle/downloads-lab/rlibs/hg-main.rs` | Direct-rustc probe variant (same BitMatrix test, plus `outgoing_edges(0)` and 8 nonce statics) | Source present |
| `~/workspace/full-throttle/downloads-lab/rlibs/libheapless.rlib`, `~/workspace/full-throttle/downloads-lab/rlibs/libheapless_graphs.rlib` | The manual rlib chain output: byteorder → hash32 → heapless → heapless_graphs, **all compiled clean via direct rustc**; heapless's own build script, rustc-compiled and run with proper env, exits 0 | Built artifacts present |
| `~/workspace/full-throttle/downloads-lab/rlibs/hg-probe` (4,542,888 B), `~/workspace/full-throttle/downloads-lab/heapless-bs-probe` (4,605,904 B), `~/workspace/full-throttle/downloads-lab/hw-probe` (4,536,400 B) | Probe / control binaries from the manual-compile route | Built; **all denied at exec** — 8/8 nonce variants of the graph probe exited 126 |
| `~/workspace/full-throttle/downloads-lab/mg-hunter2.log` | Six full release rebuilds of micrographs-bench (each "Finished release profile" in ~23–31 s; two warnings: unused `petgraph::Directed` import, unused `EdgeList::payload_bytes`), each followed by `attemptN exit=126` with no output | Evidence artifact |
| `~/workspace/full-throttle/downloads-lab/mg-run-core.txt` | One line: `./target/release/micrographs-bench: Permission denied` | Evidence artifact |

### 1.3 Downstream adoption of the audit (Nov 28, same wave family)

| Path | What it is | State |
|---|---|---|
| `~/workspace/full-throttle/recursive-repr/` + `~/workspace/full-throttle/recursive-repr-spec.md` | Zero-dependency crate implementing the audit's recommended substrate: `MicroGraph` with bit-packed multi-relation adjacency (`rels[rel][src]` = u64-word bitset rows), content-addressed graph/pattern ids (SHA-256 of canonical bytes), pattern store, subgraph matching, bounded projections | **IMPLEMENTED + BUILD-VERIFIED + TEST-VERIFIED per its spec note: 31 passed / 0 failed via the direct-rustc route** (the cargo-born test binary was killed by the same exec fault). Timings explicitly unmeasured. This is a working reusable implementation of the audit's recommendation — not a benchmark |

### 1.4 Adjacent estate graph work (not part of the Nov 28 crate wave)

| Path | What it is | State |
|---|---|---|
| `~/workspace/organelles/crates/ref-graph-store/` , `~/workspace/organelles/crates/ref-code-graph-parse/` | Estate graph organelles: typed triple store with ternary state/provenance (serde + sha2, optional rusqlite backend) and a syn-based Rust-source→code-graph parser over it | Source present; **neither depends on petgraph, OxGraph, or heapless_graphs** — hand-rolled estate implementations, not benchmarked by the Nov 28 wave |
| `~/workspace/full-throttle/hypertimeline/slot4-graph-integrity.md` | Deterministic-SQL integrity audit of the Hypertimeline estate graph (153,057 nodes / 210,652 edges; 24,003 orphan-object edges, all `status='unverified'`) | Results present. Data-quality context for any future kernel run over estate data: kernels will meet dangling object references unless the input is filtered |
| `~/workspace/ledger-graph/BENCHMARK.md` | Older (Oct 2026) ledger→graph-views benchmark with real measured numbers (100k entries parsed+indexed in 3,930 ms; full pipeline 7,359 ms) | Results present, but it is a different system (ledger view materialization, JSON-serialization-bound), **not** a graph-representation or kernel benchmark. Read as text only in this pass |

### 1.5 Blocked tree — do not touch

`~/workspace/full-throttle/downloads-lab/catcolab/` (CatColab/catlog clone)
failed a platform execution-risk check during the Nov 28 lane. Per the lane
report it **may be read as text but must not be built, tested, or executed
without Zack's explicit approval after explanation**. Its source-inspection
verdict stands (USABLE WITH LIMITS for the theory-morphism/retyping
skeleton of view transforms; data-level transforms stay hand-rolled;
build/test UNEXECUTED). This inventory did not run anything in that tree.

### 1.6 Cargo projects depending on the audited crates

Method: direct-manifest scan of every `Cargo.toml` under `~/workspace`
(excluding `target/` and `.git/`) for dependency declarations of petgraph,
the OxGraph family, heapless_graphs, rbitset, pathfinding, heapless_topo,
graphalgs, louvain. **63 manifests matched.** Lockfile-only (transitive)
hits were not counted as dependencies. Duplicated
treatment/backup/extract copies collapse into families:

| Family | Direct dep | Copies | Representative paths |
|---|---|---|---|
| micrographs-bench (the benchmark) | petgraph 0.8.3 + oxgraph-csr 0.4.4 (optional) | 1 | `~/workspace/full-throttle/micrographs/Cargo.toml` |
| crate-probe (the probe) | heapless_graphs 0.2.3 | 1 | `~/workspace/full-throttle/downloads-lab/crate-probe/Cargo.toml` |
| Shambhala `shambhala-graph` | petgraph "0.6" | 9 | `~/workspace/shambhala-original/crates/shambhala-graph/`, `~/workspace/restored/shambhala/crates/shambhala-graph/`, plus ingest/extract/review/factory-scratch copies |
| AKV `akv-graph` | petgraph "0.8" | 2 | `~/workspace/exocortex/akv/crates/akv-graph/`, plus a factory-takeover scratch copy |
| Pattern work | petgraph "0.8" | 2 | `~/workspace/pattern-analysis-10x/waves/w1/`, `~/workspace/pattern-organelle-programme/landings/3hop-integration/w1-retired/` |
| PalanTour / pt family (`pt-analyzer`, `pt-krampus`, `pt-truecrypto` v1_deepseek_c + v1_hy3_c) | petgraph "0.6" | 46 | `~/workspace/full-send/projects/palantour/recovered-pack/`, treatments batches 1–8, `~/workspace/full-send/projects/pt-coin/`, `~/workspace/pt-crypto-dive/resurrected/`, plus backup staging |
| Current programme downloads — **not prior work** | petgraph "0.7" (`ringkernel-ir`) | 2 | `~/workspace/kernel-bench/repos/RingKernel/`, `~/workspace/kernel-bench/repos/RustCompute/` |

No workspace manifest directly depends on rbitset, pathfinding,
heapless_topo, graphalgs, or louvain.

---

## 2. Offline crate availability (local Cargo registry)

Registry checked directly:
`~/.cargo/registry/{cache,src}/index.crates.io-1949cf8c6b5b557f/`.
"Available" = the `.crate` archive and/or extracted source is on disk
locally. It does **not** by itself prove a build will execute on this VM
(see §3 — the exec fault and build-script SIGSEGVs are the standing caveat).

### Available offline

| Crate | Versions on disk | Notes |
|---|---|---|
| petgraph | 0.5.1, 0.6.5, 0.7.1, 0.8.3 (archive + source); 0.8.1 (archive only) | 0.8.3 is the harness version |
| OxGraph family — **complete at 0.4.4** | oxgraph (umbrella), oxgraph-algo, oxgraph-csr, oxgraph-graph, oxgraph-hyper, oxgraph-layout-util, oxgraph-snapshot, oxgraph-topology — all archive + source | The harness lockfile used only the csr/graph/layout-util/snapshot/topology subset; **oxgraph-algo was cached but never used by the prior wave** |
| heapless_graphs | 0.2.3 (archive + source) | Underscore name on crates.io |
| Key dependencies of the above | fixedbitset 0.2.0 / 0.4.2 / 0.5.7 / 0.5.9; heapless 0.6.1 / 0.7.17 / 0.8.0; hash32 0.1.1 / 0.2.1 / 0.3.1; byteorder 1.5.0; stable_deref_trait 1.2.1; zerocopy + zerocopy-derive (multiple 0.8.x, incl. 0.8.66); proc-macro2; quote; indexmap / hashbrown / foldhash lines as resolved in the lockfiles | All present with source |

### Not in the local cache — would need download

| Crate | Status |
|---|---|
| graphalgs | Absent — no archive, no source |
| louvain | Absent — no crate by that name cached. Directly relevant: **no offline Louvain implementation is on hand** for the concept-clustering kernel |
| rbitset | Absent — despite being audited from public sources on Nov 28 |
| pathfinding | Absent — same |
| heapless_topo | Absent — same |

---

## 3. What the prior benchmark measured — and what it never ran

### Verified / measured (the only quantitative content that exists)

- The paste's bit-packed adjacency arithmetic: exact for relationship bits
  alone (n²/8 bytes), with the word-rounding caveat.
- Derived (explicitly **not** measured) multi-relation scaling: bit
  adjacency scales linearly in relations — n=256 × 8 relations = 64 KB,
  × ~9 organelle graph kinds = 72 KB, before identities/metadata/evidence.
  Edge lists scale with total edges (relation-tagged `(u16,u16,u8)` =
  6 B/edge as written). The sparse/dense crossover is a measurement that
  has not happened.
- Compile results: the harness builds clean in release (binary 714,064 B);
  the heapless_graphs dependency chain compiles clean via direct rustc.
- recursive-repr's 31/31 tests (a different artifact; correctness, not
  performance).

### Designed but never executed — the harness workload as coded

- Sizes n ∈ {8, 32, 64, 128, 256}; sparse = 2n edges, dense = n²/8 edges;
  identical SplitMix64 edge sets across all representations.
- Representations: BitAdj, EdgeList, petgraph Graph / StableGraph /
  MatrixGraph, and (feature-gated) OxGraph FrozenGraph CSR.
- Operations per representation/size/density: build time; edge-exists
  lookup (full n² sweep, ns/lookup); out-neighbour full pass (ns/node);
  materialized transpose; **STITCH merge** (union of two 64-node graphs,
  second offset +32 onto a shared 96-node frame); **multi-relation**
  (8 relations at n ∈ {64, 256}: bitadj ×8, relation-tagged edgelist,
  petgraph with u8 edge weights).
- Memory method: live-heap-byte delta across build (counting allocator,
  median of 5 builds, graph kept alive) + `size_of::<T>()` inline bytes +
  capacity accounting where exposed. Timing: median of 7 rounds of
  per-call averages; release build on a shared 1.5-CPU VM — figures would
  be comparative only.

### Never ran — exhaustive

- **No run of the harness ever produced output.** No `results-core.csv`
  exists anywhere in the harness or downloads-lab trees. Every cell —
  bytes and ns/op, all representations, all n, both densities, merge,
  multi-relation — is PENDING-EXECUTION.
- The OxGraph feature build was additionally blocked earlier in the
  pipeline by build-script SIGSEGVs (zerocopy / proc-macro2, later quote),
  so the OxGraph adapter has never even been part of a completed
  `--features oxgraph` run.
- Why: the platform per-content exec fault. Documented attempts: cargo
  binary → exit 126; loader route → "failed to map segment"; plain copies,
  reflink copies, direct-rustc rebuilds → SIGSEGV; strace
  `execve = -1 EACCES`. **54 failed execution attempts on Nov 28, 0
  successes** = 40 background nonce-hunter attempts + 6 nonce-rebuilt
  bench variants + 8 heapless_graphs probe variants. Controls
  (hello-world, /bin/true copies, heapless's own build script) ran fine in
  the same windows — the prior report's verdict stands: not a code defect,
  not a universal outage.
- Also never run by the prior wave: **any of the six kernels** in the new
  programme's mapping (PageRank, Louvain, connected components, cycle
  detection, topological sort, shortest path). The prior benchmark
  compared representations on build/lookup/neighbour/transpose/merge
  only.

### Kernel coverage already sitting in the offline cache (source-inspected)

| Kernel (estate use) | petgraph 0.8.3 | oxgraph-algo 0.4.4 | heapless_graphs 0.2.3 |
|---|---|---|---|
| PageRank (Mneme knowledge graph) | `algo::page_rank` | `pagerank` module — graph + hypergraph, scratch/workspace variants | — |
| Louvain (concept clustering) | — | — | — |
| Connected components (entity reconciliation) | `algo::connected_components` returns a **count only**; `tarjan_scc` / `kosaraju_scc` return groups | `connected_components` — weakly connected, returns the groups | Tarjan SCC per the audit |
| Cycle detection (workflow validation) | `is_cyclic_directed` | Via `topological_sort` → `ToposortError::Cycle`, and via SCC | Per the audit's algorithm set |
| Topological sort (Forge DAG compilation) | `algo::toposort` | `topological_sort` (Kahn, deterministic, cycle error) | Per the audit |
| Shortest path (Shambhala routing) | `dijkstra` (weighted), A*, Bellman-Ford, Floyd-Warshall, Johnson | `shortest_path_lengths` — **unweighted hop distances only**; weighted Dijkstra is noted in its source as a future entry point | Dijkstra, A* per the audit |

Net: five of six kernels are already implemented in cached crates. Louvain
is the sole gap, and it is also absent from the registry cache — it is
either a download decision or a hand-roll.

---

## 4. Reuse verdict — what the new programme adopts as-is

**Adopt as-is, do not rebuild:**

1. **The audit** — `~/workspace/full-throttle/micrographs-benchmark.md`
   Part 1, and the source prompt `~/workspace/MICROGRAPHS-2026-11-28.md`.
   Verdicts: heapless_graphs 0.2.3 REAL-AS-DESCRIBED (author's own "raw
   draft / learning exercise" warning stands — adopt the *design*, not
   necessarily the dependency); OxGraph 0.4.4 REAL-AS-DESCRIBED (pre-1.0,
   snapshot byte format not a stable interchange ABI); petgraph 0.8.3
   REAL-AS-DESCRIBED (mature general baseline); heapless_topo 0.1.4
   REAL-BUT-DIFFERS (a ~157-line toposort utility, not a representation);
   rbitset 1.0.0 REAL-AS-DESCRIBED (a *row* primitive, not a graph crate);
   pathfinding 4.15.0 REAL-AS-DESCRIBED (algorithm layer over
   caller-supplied successor closures, never storage).
2. **The harness source** — `~/workspace/full-throttle/micrographs/`
   (workload, all representations, OxGraph adapter, counting-allocator
   memory method, median-of-7 timing method, edge-count cross-assertions).
   It is complete and compiles clean; it needs an execution window, not a
   rewrite. Carry the OxGraph `has()` row-scan asymmetry caveat into any
   results table.
3. **The provisional substrate recommendations** (audit-grounded, pending
   measurement): hand-rolled bit-packed adjacency with fixed-size bitset
   rows as the default micrograph substrate; heapless_graphs'
   storage-pluggable design as the shape to borrow; OxGraph for portable
   zero-copy views/hypergraphs and bounded-view exchange (not the
   tiny-graph default until its per-graph floor is measured); petgraph as
   the general fallback.
4. **The heapless_graphs probe + manual-rlib compile path** —
   `~/workspace/full-throttle/downloads-lab/crate-probe/` and
   `~/workspace/full-throttle/downloads-lab/rlibs/`: proof that the crate
   compiles against its real API, and a working fallback build route when
   cargo build scripts die.
5. **recursive-repr's `MicroGraph`** — a tested (31/31, direct-rustc)
   zero-dependency implementation of the recommended substrate, with
   content addressing and bounded projections. Candidate production
   substrate; keep it distinct from the harness's fixed-array `BitAdj`
   (benchmark subject) — they are two implementations of the same design,
   not one artifact.

**Genuinely new work for the new programme (not duplication):**

- The kernel layer on top of the adopted harness/substrate, using the
  cached implementations tabulated in §3 wherever they exist.
- Louvain: no offline crate, no cached implementation — download or
  hand-roll; this is the one real build/download decision.
- Estate-data adapters: the Hypertimeline graph carries 24,003
  orphan-object edges (slot4 audit), so kernel inputs need a stated
  filtering rule before any estate run.

**The single blocking unknown carried forward:** the harness has never
executed. Its first successful run is the gate for every measured claim
about representations. The systemd-ancestry execution route proven
elsewhere on this VM (Nov 29) is the current candidate workaround, but it
has not yet been tried on this harness — that is an execution task for
the programme, not an inventory finding.
