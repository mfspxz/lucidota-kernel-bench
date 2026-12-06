# Kernel programme — operator framing (Zack, 2026-11-29)

Stand up all these tiny compute things and get Luci deployments down to
tiny or huge and permanent or temporary — whatever, whenever.

## Design axis

Every kernel/organelle in this programme is evaluated against a
deployment spectrum, not a single target shape:

- **Size:** tiny (single-file, minimal) ↔ huge (full estate composition)
- **Lifetime:** temporary (ephemeral, spun up for one job) ↔ permanent
  (long-running deployment)

This is OPERATION TETRIS packing applied to compute kernels: the same
capability, packed at whatever size and lifetime the job needs.

## Candidate kernels (operator table, 2026-11-29)

| Project | Tracked files | Language | Function |
|---|---|---|---|
| RingKernel | 725 | Rust / CUDA | Persistent GPU actors |
| FMAG | 27 | C | Single-instruction VM |
| HVM2 | 87 | Rust / C / CUDA | Parallel graph reduction |
| HVM4 | 305 | C | Interaction Calculus |
| RustKernels | 247 | Rust | Domain-specific compute kernels |

## Graph kernels (operator table, 2026-11-29)

| Kernel | Estate use |
|---|---|
| PageRank | Mneme knowledge graph |
| Louvain | Concept clustering |
| Connected components | Entity reconciliation |
| Cycle detection | Workflow validation |
| Topological sort | Forge DAG compilation |
| Shortest path | Shambhala routing |

## Rules (operator, 2026-11-29)

- A config option is a sweep: run ALL configs, never one picked config.
- Standardized benchmarks with known answers before estate data.
- HVM2 scoping (operator): experimental compilation of pure
  computational graphs into automatically parallelized reductions —
  NOT a replacement for the authority kernel.

## Status

- VERIFY-A.md / VERIFY-B.md — claim verification, in flight.
- INVENTORY.md — prior graph work (Nov 28) reuse inventory, in flight.
- PLAN.md — graph benchmark plan + config matrices, in flight.
