# KERNEL-BENCH — Graph Kernel Benchmark Programme (PLAN)

Status: DESIGN ONLY. No code, no builds yet. Written 2026-11-29.
Scope: six existing graph kernels, applied to six estate surfaces (Zack's mapping):

| Kernel | Estate application |
|---|---|
| PageRank | Mneme knowledge graph |
| Louvain | Concept clustering |
| Connected components | Entity reconciliation |
| Cycle detection | Workflow validation |
| Topological sort | Forge DAG compilation |
| Shortest path | Shambhala routing |

## 0. Rules of the programme (binding)

1. **Run all configs.** Where a config option exists, the sweep is the deliverable.
   No cell is picked, dropped, or "representatively sampled" because it looks
   slow, redundant, or unfashionable. A cell that hits a cap records the cap as
   its measured outcome (TIMEOUT-CAP / OOM-CAP) — that is a result, not a skip.
   Pruning is allowed on exactly one axis: dataset size at the scale waves
   (§9), never on the config axes.
2. **Standardized benchmarks with known answers first.** No kernel touches
   estate data until it reproduces published answers on the standard sets
   (§2) inside its stated tolerance. Estate runs are Wave 4, gated on Wave 1.
3. **Measure three things per cell:** wall time, peak memory (RSS), and
   correctness against the known answer. A fast wrong answer is a failed cell.
4. **Ternary verdicts** per cell: PROVEN (answer inside tolerance) /
   DISPROVEN (outside tolerance, or crash) / UNKNOWN (not expressible in that
   implementation — e.g. a crate with no resolution parameter; recorded as a
   sourcing finding, never silently skipped).
5. **Ordinary Rust Test sourcing** (§8): bind an existing crate per kernel;
   bespoke kernel code only with demonstrated necessity, stated in writing.
6. **Measurement disclosure** (OBCS §16): release builds only; hardware,
   dataset, and config stated per result; load/build time reported separately
   from kernel time; 3 repeats per cell, median wall reported, and the
   canonical result file's sha256 must be identical across repeats for
   deterministic kernels (a determinism failure is a finding, not noise).

## 1. Execution environment (honest ceiling)

- Box: 1.5 shared CPU, 6 GB RAM total. All runs single-threaded
  (parallelism would measure the hypervisor, not the kernel).
- **All builds and runs execute under systemd** (`systemd-run --unit=… --collect
  /bin/bash <script>` with `HOME=/home/hatch` and cargo on PATH) — the
  agent-ancestry exec fault kills fresh binaries from agent sessions; the
  systemd pattern is the proven workaround from the luci2ota cycle.
- Per-cell caps: wall 900 s, RSS 5 GB. Build sandboxes under
  `~/workspace/kernel-bench/` (never `/tmp` — 512 MB tmpfs).
- Peak RSS via `/usr/bin/time -v`; wall via monotonic clock in the harness;
  kernel-only time and load+build time are separate columns.
- Result record per cell (JSONL): dataset id + sha256 of the canonical edge
  list, kernel, implementation + crate version, full config, wall ms
  (3 repeats), peak RSS, correctness verdict + the numeric error, output
  sha256. Results are data, not prose.

Dataset size honesty: the largest full standard set run end-to-end is
roadNet-PA (1.09 M nodes / 1.54 M edges) and RMAT scale 17 (131 k / ~2.1 M).
web-Google runs as a deterministic 1 M-edge prefix plus a stretch full run on
the CSR arm only. Nothing larger is claimed.

## 2. Standardized datasets and known answers

| ID | Dataset | Size | Known answers used as gates |
|---|---|---|---|
| KARATE | Zachary karate club (bundled with igraph/NetworkX references) | 34 n / 78 e undirected | 2 ground-truth factions; Louvain γ=1.0 modularity Q ≈ 0.4188 (published igraph reference), typically 4 communities; WCC = 1 component of 34; PageRank rank #1 = node 34 ("John A"), #2 = node 1 ("Mr. Hi") |
| LANGVILLE | 11-node web graph, Langville & Meyer, *Google's PageRank and Beyond* | 11 n | Published PageRank vector at d=0.85; gate: max abs error ≤ 5e-3 at tol 1e-8; ranks sum to 1 ± 1e-9 |
| EUCORE | SNAP email-Eu-core + department labels | 1,005 n / 25,571 e directed | Ingest counts exact (SNAP header); largest WCC = 986 nodes (SNAP-published); 42 department ground-truth communities → Louvain NMI reported; SCC counts gated on kosaraju ≡ tarjan agreement |
| RMAT | Kronecker/RMAT, Graph500 initiator (0.57, 0.19, 0.19, 0.05), edgefactor 16, seed 2501 (SplitMix64, harness-generated, spec frozen in the harness manifest) | scale 10 / 14 / 17 → 1 k / 16 k / 131 k nodes, ~16·2^S raw edges | Raw edge count exact by construction; post-dedup counts recorded; cross-implementation agreement is the gate (no published vector exists — stated, not papered over) |
| BA | Barabási–Albert, seed 2501 (harness-generated) | n ∈ {1k, 10k, 100k}, m ∈ {1, 3, 5} (m is a config axis) | Edge count exact by generator construction; m ≥ 1 ⇒ exactly 1 weak component (hard known answer); degree-distribution sanity (max degree grows ~√n for m=1) |
| ROADNET | SNAP roadNet-PA | 1,088,092 n / 1,541,898 e undirected | Ingest counts exact; distance gates are cross-algorithm agreement on sampled pairs (no published per-pair answers — stated); WCC census reported |
| WEBG | SNAP web-Google, deterministic prefix (first 1,000,000 edges in file order) + full as stretch | 875,713 n / 5,105,039 e full | Ingest counts exact; PageRank sum-to-1; cross-implementation top-100 overlap |
| GRID | Synthetic festival grids, harness-generated | 10×10, 100×100, 500×500, with/without obstacles, one-way edges injected | Analytic Manhattan distances on obstacle-free grids (exact known answers); BFS oracle on obstacle variants |

Every dataset enters the programme as a canonical edge-list file
(`u v w` lines, sorted, sha256 in the manifest). Ingest-count mismatch against
the published header = STOP for that dataset, before any kernel runs.

## 3. Kernel 1 — PageRank → Mneme knowledge graph

**Implementations (config axis):** petgraph `algo::page_rank` ·
oxgraph-algo PageRank (zero-copy CSR over snapshot) · rustworkx-core
`centrality::pagerank`. Three independent implementations agreeing is strong
correctness evidence short of a published vector.

**Config matrix (every cell runs):**
- damping ∈ {0.5, 0.85, 0.95}
- tolerance ∈ {1e-4, 1e-6, 1e-8} (max-iterations cap 10,000; iterations used recorded)
- directed handling ∈ {as-is, symmetrized}
- implementation ∈ {petgraph, oxgraph-algo, rustworkx-core}

= 54 cells per dataset. Datasets: LANGVILLE, KARATE, EUCORE (gate sets),
RMAT-10/14/17, BA-100k, WEBG-prefix; WEBG-full on the CSR arm as stretch.

**Correctness gates:** LANGVILLE published vector (above); KARATE top-2 order;
EUCORE/RMAT/WEBG: pairwise implementation agreement — max abs rank difference
≤ 10× the loosest tolerance in the cell, and top-100 Jaccard ≥ 0.99 at
tol 1e-8; ranks sum to 1 ± 1e-6 in every cell.

**Estate extract (Mneme).** DB:
`~/workspace/drive-archive-embed/work/state-2026-11-18.sqlite`, read-only.
Verified schema: `graph_nodes(id, graph, type, source_id, properties, status)`,
`graph_edges(id, graph, subject, predicate, object, source_id, evidence,
method, confidence, status)`.

```sql
-- nodes: the knowledge graph is 78,817 nodes, ALL status='verified'
SELECT id FROM graph_nodes WHERE graph='knowledge';
-- edges: verified, both endpoints resolvable
SELECT e.subject, e.object, e.predicate, e.confidence
FROM graph_edges e
WHERE e.graph='knowledge' AND e.status='verified'
  AND EXISTS (SELECT 1 FROM graph_nodes n WHERE n.id = e.subject)
  AND EXISTS (SELECT 1 FROM graph_nodes n WHERE n.id = e.object);
```
Verified counts (queried 2026-11-29): knowledge edges 119,279 total =
95,276 verified + 24,003 unverified; the 24,003 unverified coincide exactly
with the 24,003 object-dangling edges (0 subject-dangling, 0 self-loops), so
the verified extract is the complete resolvable graph. Edge-set is a config
axis on estate data: {all verified} × {per-predicate arms: listed_in 48,013 ·
parent 30,377 · quarantined_contains_link 19,806 · contains 17,147 ·
lexical_link 3,860 · contains_link 76}. Note the asymmetry the ranks must
surface honestly: 61,142 distinct subjects vs 26,909 distinct objects.

**Acceptance (application):** top-100 node lists per config published as data;
damping sensitivity reported (Spearman ρ between d=0.5 and d=0.95 rankings);
the symmetrized-vs-directed delta quantified. No "best damping" is picked —
the sweep is the deliverable; a consumer picks later with the table in hand.

## 4. Kernel 2 — Louvain → concept clustering

**Sourcing reality:** petgraph has NO Louvain. Candidates (§8): rust-igraph
(pure-Rust igraph port — igraph is the reference implementation behind the
karate ground truth), scirs2-graph (petgraph-native Louvain +
`calculate_modularity`), trueno-graph (CSR, stretch arm), sheaf
(Leiden/Louvain, tiebreak arm). Fallback in §8.

**Config matrix (every cell runs):**
- resolution γ ∈ {0.5, 1.0, 1.5, 2.0} — a cell whose implementation exposes
  no resolution parameter records UNKNOWN/NOT-EXPRESSIBLE (sourcing finding)
- node visit order ∈ {node-id order, shuffled (seed 2501)} — Louvain is
  order-sensitive; the order axis is mandatory, not optional
- edge weights ∈ {unweighted, weighted} (estate: weight = `confidence`)
- implementation ∈ {rust-igraph, scirs2-graph} (+ trueno-graph, sheaf arms
  on the gate sets)

= 32 cells per dataset (2 impls). Datasets: KARATE, EUCORE (gate sets),
BA-10k (scale/modularity only — BA has no planted communities, stated),
RMAT-14, estate extract.

**Correctness gates:** KARATE γ=1.0: modularity within ±0.005 of 0.4188 and
community count ∈ {3,4,5} for every implementation claiming igraph parity;
EUCORE: NMI against the 42 department labels reported per cell (published
Louvain results sit ~0.5–0.6 — reported, not gated; the gate is that both
implementations' NMI agree within 0.05 at matched configs); modularity
recomputed independently in the harness (one shared modularity function,
itself validated on the karate factions partition) so implementations are
scored by the same ruler.

**Estate extract (concept clustering):** the §3 knowledge extract,
symmetrized, in two edge-set arms: {all verified predicates} and
{lexical_link + contains + contains_link} (the link-predicate arm, 21,083
edges). **Acceptance:** per-cell modularity + community-size distribution;
coherence metric = fraction of intra-community edges carrying `lexical_link`
vs its base rate in the whole graph (lift reported per cell); stability =
NMI between the two node-order runs at matched config (instability is a
reported property of the method on this data, not a failure to hide).
This is discovery, not confirmation: clusters are leads, labelled as such.

## 5. Kernel 3 — Connected components → entity reconciliation

**Config matrix (every cell runs):**
- variant ∈ {weak via union-find, weak via DFS/BFS labelling, strong via
  Kosaraju, strong via Tarjan}
- implementation ∈ {petgraph (`connected_components`, `kosaraju_scc`,
  `tarjan_scc`), heapless_graphs (`connected_components`, `tarjan_scc`) —
  heapless arm only on datasets ≤ 10 k nodes: it is a fixed-capacity
  embedded structure, and running it past its design scale would measure
  the wrong thing; the cap is stated in the cell record}
- directed handling follows the variant (weak ⇒ symmetrized; strong ⇒ as-is)

Datasets: KARATE (WCC=1 gate), EUCORE (largest WCC=986 gate; SCC
kosaraju≡tarjan gate), BA all (n, m) cells (exactly-1-component gate),
RMAT-14/17, estate extracts.

**Estate extracts (entity reconciliation) — two concrete targets:**
1. **Duplicate-source merge graph.** 547 (source_id, type) groups in the
   knowledge graph hold more than one node — 16,621 extra nodes
   (verified by query). Build the union graph: identity edges plus
   same-(source_id,type) cliques:
   ```sql
   SELECT a.id, b.id FROM graph_nodes a
   JOIN graph_nodes b ON a.source_id = b.source_id AND a.type = b.type
                     AND a.id < b.id
   WHERE a.graph = 'knowledge';
   ```
   **Acceptance (exact known answer):** weak CC must return exactly 547
   non-singleton components covering exactly 17,168 nodes, and the merged
   canonical node count must be 78,817 − 16,621 = **62,196**. Any deviation
   is a data finding, reported with the offending groups listed.
2. **Dangling-edge census.** The 24,003 unverified knowledge edges all dangle
   on the object side. CC + degree census per predicate over the full
   (unfiltered) edge extract quantifies which predicates produce
   unresolvable objects (expected concentration in
   quarantined_contains_link, 19,806) — acceptance = census table whose
   totals reconcile exactly to 119,279 edges / 24,003 dangling.

## 6. Kernel 4 — Cycle detection → workflow validation

**Surfaces, stated honestly:**
- `luci2ota-layer2/src/workflow.rs` (125 lines): `WorkflowSpec` is a flat
  `Vec<WorkflowStep>` — **it has no dependency edges**. `validate()` checks
  the 95/5 AI ratio and proposal-gating only (finding W1 stands). Cycle
  detection has no native workflow graph to run on today.
- `luci2ota-layer2/src/graph.rs`: `ProvenanceGraph` IS a live directed
  graph (`KnowledgeEdge { from, to, kind }`, kinds Supports / Contradicts /
  DerivedFrom / Supersedes / RelatesTo). Supersedes and DerivedFrom cycles
  are provenance defects by construction — this is the live surface.
- The bench therefore also defines the **dependency-extended workflow
  fixture format** (steps + `depends_on`) that a DAG-ified WorkflowSpec
  would validate — the benchmark measures the kernel on the format the
  estate needs, and says so, instead of pretending the field exists.

**Config matrix (every cell runs):**
- method ∈ {boolean `is_cyclic_directed`, toposort-with-witness (the
  `Cycle` error node), SCC census (Tarjan; SCC > 1 or self-loop = cycle),
  elementary-cycle enumeration (rustworkx-core `johnson_simple_cycles`,
  enumeration cap 10,000 cycles, cap recorded)}
- implementation ∈ {petgraph, rustworkx-core (enumeration arm),
  heapless_graphs (fixture-scale arm)}

**Datasets/fixtures:** planted-cycle fixtures (deterministic generator:
DAGs of 10 / 100 / 1,000 steps with k ∈ {0, 1, 5} injected cycles, including
self-loops and cycles through Supersedes edges in provenance fixtures);
acyclic controls must pass 100%.
**Estate extracts:** per-predicate subgraphs of the knowledge graph
(`parent` is expected to be a forest — any SCC > 1 or cycle in `parent` is
a hierarchy defect, listed node-by-node); the code graph
(`graph='code'`, 74,240 nodes / 91,206 edges, predicates defines / imports /
…) for an import-cycle census.

**Acceptance:** planted cycles detected 100% by every method, with a
witness cycle produced by the witness/enumeration methods (a boolean-only
"yes" is the weakest cell and is labelled as such); acyclic fixtures
produce zero false positives; estate censuses reconcile to the extract
counts. The deliverable for workflow validation is the measured cost of
adding real cycle validation to `WorkflowSpec::validate()` per workflow
size — evidence for the W1 fix, not the fix itself.

## 7. Kernel 5 — Topological sort → Forge DAG compilation

**Surface, stated honestly:** `luci2ota-forge/src/model.rs` —
`FleetSpec { nodes: Vec<NodeDeploymentSpec> }`, and `NodeDeploymentSpec`
has **no name and no `depends_on` field**; forge emits per-node spines in
iteration order into a BTreeMap-canonical bundle. The only edge list forge
produces is `DeploymentBundle.mesh_sync_peers: Vec<(String, String)>`.
Toposort therefore applies to: (a) the mesh-peer graph, (b) the §6
dependency-extended workflow fixtures (compilation order = execution
order), (c) a capability-pack prerequisite fixture (packs from the
`CapabilityPack` enum + a stated prerequisite table — fixture data, owned
by the bench, not smuggled into forge).

**Config matrix (every cell runs):**
- algorithm ∈ {petgraph `toposort` (DFS-based), heapless `kahns`,
  heapless `topological_sort_dfs`}
- tie-breaking ∈ {insertion order, node-id lexicographic} — forge output
  must be deterministic, so tie-breaking is a correctness property here,
  not a style choice
- input order ∈ {as-authored, reversed, shuffled (seed 2501)} — a correct
  compilation order must be input-order-invariant up to tie-breaking

**Acceptance:** every output verified as a valid linear extension by an
independent checker in the harness (edge-by-edge); per-config determinism
= identical output sha256 across 3 repeats AND across the 3 input orders
after tie-break canonicalization; cyclic inputs rejected with witness by
every algorithm (cross-check with §6 cells); **forge bundle invariance:**
emitting the tri-spine fixture bundle in toposort order vs current order
must produce the identical `bundle_digest` (BTreeMap canonicalization
predicts invariance — the cell proves or refutes it).

## 8. Kernel 6 — Shortest path → Shambhala routing

**What exists, and what is missing (verified by inspection):**
- `~/workspace/shambhala/crates/sham_routing` (the rewrite): a real
  `RoadGraph` (nodes with `GeoCoord`, edges with `len_m`, `width_cm`,
  `one_way`) and a hand-rolled A* (`BinaryHeap`) with constraint checks.
  Its tests are toy line graphs built in code. **This A\* is the estate
  incumbent — it is benchmarked, not depended on.**
- `~/workspace/shambhala-original/crates/shambhala-routing` is a lane /
  priority dispatcher for festival vehicle flow — **not** geographic
  shortest path. The name collision is recorded so nobody benchmarks the
  wrong crate.
- **No road-network dataset exists locally.** `fs_Roads_Web.json`
  (7,916 B) is ArcGIS REST *service metadata* for a "2024 SMF roads"
  layer — zero features. `fs_Facilities.json` is a 72-byte stub.
  `drone_tiles_manifest.json` is imagery tiles, not a network.
  **Missing extract (named, not faked):** paginated download of that
  ArcGIS layer's features (service maxRecordCount = 2,000) or an OSM
  extract of the site, converted to `RoadGraph` shape. Until that data
  lands, the bench runs on standard + synthetic networks in the same
  shape, and the estate cell records DATA-MISSING as its outcome.

**Config matrix (every cell runs):**
- algorithm ∈ {Dijkstra, bidirectional Dijkstra, A* (euclidean heuristic,
  where coordinates exist), A* with zero heuristic (= Dijkstra control —
  must match Dijkstra exactly), BFS (hop metric, unweighted arm),
  Bellman-Ford (correctness oracle, small datasets only)}
- implementation ∈ {petgraph (`dijkstra`, `bidirectional_dijkstra`,
  `astar`, `bellman_ford`), heapless_graphs (`dijkstra`, `astar`;
  small-scale arm), sham_routing A* (incumbent arm, RoadGraph datasets)}
- query set: 256 source→destination pairs per dataset, fixed seed 2501,
  plus all-pairs on the small sets; unreachable pairs are first-class
  results (must agree on None)

Datasets: GRID (analytic answers), EUCORE unweighted (BFS arm), ROADNET
(sampled pairs), synthetic festival networks in RoadGraph shape (grids +
one-way + width constraints mirroring sham_routing's own test fixtures,
scaled 100 / 10 k / 100 k edges).

**Acceptance:** per-pair distance agreement across ALL algorithms —
exact for integer weights, relative error ≤ 1e-9 for float lengths;
A*-euclidean never returns a worse distance than Dijkstra (a worse
distance = heuristic inadmissibility finding against the incumbent);
one-way fixtures: no returned path traverses a one-way edge backwards;
disconnected pairs return None in every implementation.

## 9. Implementation sourcing (Ordinary Rust Test)

| Kernel | Primary | Cross-check arms | Verdict |
|---|---|---|---|
| PageRank | petgraph `algo::page_rank` | oxgraph-algo (CSR zero-copy), rustworkx-core `pagerank` | Bind. Three independent implementations exist; no bespoke code justified. |
| Louvain | rust-igraph (`louvain`) | scirs2-graph (`louvain_communities` + `calculate_modularity`), trueno-graph, sheaf | Bind, with a gate: the primary must reproduce karate Q ≈ 0.4188. **Fallback, only if every candidate fails its gates** (correctness, license, dependency weight): a deterministic Louvain reimplementation (~150 lines, Blondel et al. 2008, node-id visit order, no RNG) validated against the same karate/EUCORE gates — bespoke *with demonstrated necessity*, documented at decision time, never before. |
| Connected components | petgraph (`connected_components`, `kosaraju_scc`, `tarjan_scc`) | heapless_graphs (compact/embedded arm) | Bind. |
| Cycle detection | petgraph (`is_cyclic_directed`, `toposort`, SCC) | rustworkx-core `johnson_simple_cycles` (enumeration), heapless_graphs | Bind. |
| Topological sort | petgraph `toposort` | heapless_graphs `kahns`, `topological_sort_dfs` | Bind. |
| Shortest path | petgraph (`dijkstra`, `bidirectional_dijkstra`, `astar`, `bellman_ford`) | heapless_graphs (small arm); sham_routing A* as incumbent-under-test | Bind. |

Notes and cautions, recorded before any dependency is taken:
- **oxgraph-algo** (0.4.0 family) is real but pre-1.0 with unstable
  traits; it covers BFS + PageRank only. Its zero-copy CSR is the
  interesting arm for the Mneme graph (traverse without rebuilding), not
  a general replacement. License MIT (per crates.io listing — re-verify
  at lock time).
- **heapless_graphs** (0.2.3) describes its own algorithms as "sample
  implementations, not necessarily efficient, nor thoroughly tested."
  It is in the programme as the compact-organelle arm (the TETRIS
  question: what do kernels cost at fixed-capacity scale?) — never as
  the correctness reference.
- **rust-igraph** claims a pure-Rust igraph port (v0.7.0, 1,297 APIs);
  the claim is unverified until the karate gate runs. License and
  dependency weight verified at lock time; a 1,297-API dependency for
  one algorithm is a stated cost in the sourcing decision.
- **scirs2-graph** pulls the SciRS2 stack; dependency weight recorded
  the same way.
- petgraph is already in the estate (shambhala-original's Cargo.lock)
  and is MIT/Apache-2.0. rustworkx-core is Apache-2.0.
- Every candidate passes a `cargo about` / license + transitive-closure
  check at vendoring time (step 0 of Wave 0), per the harvest gate.

## 10. Waves and deliverables

- **Wave 0 — harness + data.** One bench crate (`kernel-bench/`),
  canonical edge-list builders for §2 datasets, ingest-count gates,
  RMAT/BA/GRID generators (seed 2501, generator spec frozen in the
  manifest), license/dependency audit of §8 candidates. Exit gate: every
  dataset's counts reconcile to its published header or construction.
- **Wave 1 — correctness gates.** Gate sets only (LANGVILLE, KARATE,
  EUCORE, GRID, planted fixtures). No timing is published from Wave 1.
  Exit gate: every implementation PROVEN on its kernel's gate sets, or
  its failure recorded and the sourcing decision revisited (§8 fallback
  rule for Louvain).
- **Wave 2 — full config sweeps** on primary datasets. Every cell in
  §3–§8 matrices. Exit gate: results JSONL complete — a missing cell is
  a failed wave, not a footnote.
- **Wave 3 — scale arms.** RMAT-17, BA-100k, WEBG prefix/full-CSR,
  ROADNET, festival 100 k-edge networks. Caps recorded as outcomes.
- **Wave 4 — estate applications.** §3–§8 extracts run; acceptance
  metrics computed (62,196 merge target, dangling census, parent-forest
  cycle census, code import-cycle census, forge bundle-digest
  invariance, Shambhala DATA-MISSING record + incumbent A* scoring on
  synthetic networks).
- **Wave 5 — report.** Results as queryable JSONL/CSV + a summary that
  states, per kernel: the full sweep table, which implementations are
  PROVEN/DISPROVEN/UNKNOWN per config, and the sourcing recommendation
  that survives the evidence. No config is "recommended" without its
  full sweep beside it.

## Appendix A — estate numbers verified first-hand for this plan (2026-11-29)

- Hypertimeline DB: graph_nodes 153,057 (knowledge 78,817 — all
  verified; code 74,240); graph_edges 210,485 (knowledge 119,279;
  code 91,206).
- Knowledge edges by predicate: listed_in 48,013 · parent 30,377 ·
  quarantined_contains_link 19,806 · contains 17,147 · lexical_link
  3,860 · contains_link 76. By status: verified 95,276 · unverified
  24,003. Dangling: object-side 24,003, subject-side 0, self-loops 0.
  Distinct subjects 61,142, distinct objects 26,909.
- Duplicate (source_id, type) groups in knowledge graph: 547 groups,
  16,621 extra nodes → merged canonical target 62,196.
- luci2ota: `WorkflowSpec` has no dependency edges (workflow.rs);
  `ProvenanceGraph` is the live directed graph (graph.rs);
  `NodeDeploymentSpec` has no name/depends_on; forge's only emitted
  edge list is `DeploymentBundle.mesh_sync_peers` (model.rs).
- Shambhala: rewrite's `sham_routing` = RoadGraph + hand-rolled A*
  (toy tests only); original's `shambhala-routing` = lane dispatcher,
  not geographic routing; no road-network dataset on disk
  (`fs_Roads_Web.json` = ArcGIS service metadata, 7,916 B;
  `fs_Facilities.json` = 72 B stub).
