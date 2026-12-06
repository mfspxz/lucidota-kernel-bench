# kernel-bench — artifact index (2026-11-29)

Programme: ~/workspace/kernel-bench/PROGRAMME.md (operator framing:
deployments tiny↔huge, permanent↔temporary; config options are sweeps;
standardized benchmarks first).

## Reports
- VERIFY-A.md — RingKernel/FMAG/HVM2 claims vs repos: file counts exact; remaining claims graded per claim
- VERIFY-B.md — HVM4/RustKernels claims + graph-as-app hunt
- GRAPH-AS-APP.md — Ivertowski's "Graph as App" paper: summary + quotes
- GRAPH-AS-APP-ARTICLE-TEXT.md — paper-derived text, per-file sha256
- SOURCE-AUDIT.md — code judgement of all six trees (PageRank defect in
  RustKernels' graph crate; RingKernel scheduler decorative)
- RUSTGRAPH-RE.md — RustGraph architecture reconstruction (build spec)
- PLAN.md — graph-kernel benchmark plan: config matrices, known-answer
  gates, estate extracts
- INVENTORY.md — prior (Nov 28) graph work reuse inventory

## Grabbed source (tarballs/ carries sha256-named provenance)
- repos/RustCompute — mivertowski/RustCompute (RingKernel inside);
  repos/RingKernel is a SYMLINK to it (byte-identical duplicate removed
  2026-11-29)
- repos/RustKernels — mivertowski/RustKernels (Apache-2.0)
- repos/FMAG — jangafx/FMAG (MIT)
- repos/HVM2 — HigherOrderCO/HVM2 (Apache-2.0)
- repos/HVM4 — HigherOrderCO/HVM4 (NO LICENSE — re-implement only)
- repos/graph-as-app — mivertowski/graph-as-app (CC BY 4.0 artifacts)

## Ours
- graphapp/ — our RustGraph-architecture implementation (CPU reference)
