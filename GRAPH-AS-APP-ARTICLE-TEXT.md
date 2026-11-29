# Graph as App — paper-derived text (official reproducibility artifacts)

Source: https://github.com/mivertowski/graph-as-app (repo created 2026-06-03; tarball sha256 56cf6f85ab150458be014dda172414715edc4b57a8d5debe82e9cb06949f5c68)

The paper itself — M. Ivertowski, "Graph as App: A GPU Dataflow Substrate for Domain-Agnostic Living Networks", 2026 — is not posted as a standalone PDF at any URL found (searched: web title variants, arXiv, Semantic Scholar, repo links). What follows is the paper material the author reproduces verbatim in the official artifacts repo: README, pseudocode/README.md, pseudocode/actor_classes.md (paper §8 / Appendix B), pseudocode/tick_loop.cu (Appendix A / §4), pseudocode/pagerank_actor.py (§5), datasynth/README.md (§8.3).

============================================================
FILE: README.md (sha256 0e445e5ae2dd001fae9434d94273b15e9f0dcbc42767521f32928d9fffe2cd1e)
============================================================
# Graph as App — reproducibility artifacts

Measurement artifacts, run manifests, and reference pseudocode for the
paper:

> **Graph as App: A GPU Dataflow Substrate for Domain-Agnostic Living
> Networks**
> Michael Ivertowski, *Independent Researcher* (Zurich), 2026.

The substrate is implemented by **RustGraph**, which is a **proprietary
system and is not distributed in source form**. This repository exists
so the paper's empirical claims remain independently checkable: it
contains the raw measurement logs, the per-run manifests (with hardware
configuration and internal commit hashes for provenance), the
profiling captures, and schematic pseudocode for the substrate model.
The matched-algorithm SNN comparator ("the reference SNN kernel") is
likewise proprietary; its measured figures appear in the logs.

## Layout

```
.
├── docs/evaluation/            # raw measurement artifacts
│   ├── h100_2026_04_20/        #   April-20 baseline session (Account/Transfer, SNN, query, specialisation)
│   ├── h100_2026-04-23/        #   April-23 extension (SNN CSR+STDP, audit, Nsight profiles)
│   └── h100_2026-04-23_mgpu/   #   multi-GPU PageRank end-to-end
├── pseudocode/                 # substrate tick loop + actor classes (reproduced from the paper)
└── datasynth/                  # third-domain audit ledger: shape + regeneration
```

## Claims → artifacts

| Claim (paper) | Log |
|---------------|-----|
| Account/Transfer 5.50 Gmsg/s @ 1M actors | `docs/evaluation/h100_2026_04_20/dataflow_m0/scale_sweep.log` |
| Izhikevich SNN 19 Gsyn-ev/s (substrate-bound) | `docs/evaluation/h100_2026_04_20/dataflow_m0/snn_izhikevich_sweep.log` |
| SNN CSR+STDP 1.96 Gsynev/s @ 100K×100 | `docs/evaluation/h100_2026-04-23/dataflow_m0/snn_csr_rt.log` |
| SNN degree-sweep peak 10.79 Gsynev/s | `docs/evaluation/h100_2026-04-23/dataflow_m0/snn_csr_degree_sweep.log` |
| Mapped-memory query 50 ns p50 | `docs/evaluation/h100_2026_04_20/dataflow_m0/pinned_query_latency.log` |
| Specialised-vs-generic 0.99× gate | `docs/evaluation/h100_2026_04_20/dataflow_m0/bench_specialised_vs_generic.log`, `bench_heavy.log` |
| Audit 5.57 Gpost/s @ 1M accounts | `docs/evaluation/h100_2026-04-23/dataflow_m0/audit_scale_sweep.log` |
| Audit third-domain DataSynth run | `docs/evaluation/h100_2026-04-23/dataflow_m0/audit_datasynth.log` (see `datasynth/`) |
| Variance (CV 0.06–2%) | `docs/evaluation/h100_2026-04-23/dataflow_m0/snn_csr_variance.log`, `audit_variance.log` |
| Nsight Compute profiles | `docs/evaluation/h100_2026-04-23/harden/ncu_*.ncu-rep` (+ `*_summary.txt`) |
| Multi-GPU PageRank 134 GB/s @ 1M nodes | `docs/evaluation/h100_2026-04-23_mgpu/mgpu_pagerank_e2e.log` |

Each session directory carries a `manifest.json` that records the
commit hash, GPU, driver, toolchain, and the per-experiment command
lines. The raw logs are the single source of truth for every number in
the paper.

## Sessions

| Session | Hardware | Driver | Date |
|---------|----------|--------|------|
| `h100_2026_04_20`      | 2× NVIDIA H100 NVL | 595.58.03  | 2026-04-20 |
| `h100_2026-04-23`      | 1× NVIDIA H100 NVL | 580.126.16 | 2026-04-23 |
| `h100_2026-04-23_mgpu` | 2× NVIDIA H100 NVL | 580.126.16 | 2026-04-23 |

All runs use locked clocks (SM 1,785 MHz), persistence mode, and
`EXCLUSIVE_PROCESS` compute mode; ECC was sampled before/after every
run (`ecc_pre.csv` / `ecc_post.csv`).

## Companion projects

- **RingKernel** (the open persistent-GPU-actor substrate this builds
  on): https://github.com/mivertowski/RustCompute
- **DataSynth** (the open reference-data generator):
  https://github.com/mivertowski/SyntheticData

## Note on the `.ncu-rep` files

The Nsight Compute reports are binary. Open them with
`ncu-ui <file>.ncu-rep`, or read the adjacent `*_summary.txt` /
`*.txt` for the headline counters cited in the paper.

## License & citation

The measurement artifacts, documentation, and pseudocode in this
repository are released under the **Creative Commons Attribution 4.0
International (CC BY 4.0)** license — see [`LICENSE`](LICENSE). You may
share and adapt them with attribution; please cite the paper:

> M. Ivertowski. *Graph as App: A GPU Dataflow Substrate for
> Domain-Agnostic Living Networks.* 2026.

The **RustGraph** implementation and the reference SNN kernel are
proprietary and are **not** covered by this license.

============================================================
FILE: pseudocode/README.md (sha256 d37bc9ecb31691cf5fd7558c8ec804976a837b64e33d6ab2b0f58af21f95d22a)
============================================================
# Pseudocode

Reference pseudocode reproduced from the paper so the substrate model
is readable without access to the (proprietary) implementation. These
files are schematic — they document the algorithm shape, not a
buildable program.

| File | Source in paper | What it shows |
|------|-----------------|---------------|
| `tick_loop.cu`      | Appendix A / §4 | The domain-neutral four-phase tick loop (Drain → Process → Emit → Commit), one thread per actor, grid-barrier phases. |
| `pagerank_actor.py` | §5             | A classic batch analytic expressed as a three-hook actor class (`on_init` / `on_message` / `on_commit`). |
| `actor_classes.md`  | §8 / Appendix B | The three proof-of-concept actor classes (Account/Transfer, Izhikevich neuron, Audit) side by side, plus the reference-kernel byte layout. |

The point of the substrate-neutrality result: the tick loop in
`tick_loop.cu` never changes between domains. Only the typed state
struct and the per-message handler differ, as catalogued in
`actor_classes.md`.

============================================================
FILE: pseudocode/actor_classes.md (sha256 004e1d4479bc50c56b1be4d57b52f1de6883a4075b8cb5a17ee2cf479ce18fc2)
============================================================
# Actor classes (reproduced from the paper)

The substrate fixes the tick loop (`tick_loop.cu`) and admits any
*actor class* that realises the interface `I = <state struct, set of
typed messages, per-message handler>`. The three proof-of-concept
classes below have **nothing in common at the application level and
identical structure at the substrate level** — this is the empirical
content of the substrate-neutrality proposition (paper §8).

Reproduced from "Graph as App", Table (cross-domain instances) and
Appendix B (reference-kernel layout). Handler bodies are given in
prose at the level of detail in the paper; the engine that realises
them is proprietary.

## Substrate-level parameters (identical across all three)

| Parameter            | Value            |
|----------------------|------------------|
| State size `s`       | 32 B             |
| Message size `\|M\|` | 16 B             |
| Mailbox capacity `c` | 64               |
| Header size `h`      | 64 B             |
| Phase barrier        | cooperative grid sync |
| Journal commit       | per tick, content-addressed |
| Query path           | mapped volatile load |
| Routing unit         | actor index      |

Per-actor footprint `= s + c*|M| + h = 32 + 1024 + 64 = 1120 B`
(Thm 5.1), i.e. ~85 M actors of headroom on a single H100 NVL.

## 1. Account / Transfer (P2P financial) — `Gmsg/s`

- **Domain:** ledger maintenance, fraud detection, AML monitoring.
- **State (32 B):** `balance`, `velocity`, `risk_z`, `n_tx`,
  `HLC_last`.
- **Message:** `Transfer { to, from, amount, HLC }` (16 B).
- **Handler:** `balance += amount`; update the velocity EMA; recompute
  the risk z-score.
- **Realism gate:** agrees with a Rust host handler bit-for-bit.

## 2. Izhikevich neuron (spiking neural network) — `Gsyn-ev/s`

- **Domain:** neuromorphic simulation, computational neuroscience.
- **State (32 B):** membrane `v, u, i`, `last_spike`, `id`, `layer`,
  `neuron_type`, `flags`, `i_next` (byte layout below).
- **Messages:** `Spike`, `ExcitSyn`, `InhibSyn`, `Ext`, `Reset`,
  `Probe`, `Homeostasis` (each 16 B).
- **Handler:** half-step forward Euler on `v`, full step on `u`; detect
  a spike at `v >= 30 mV`; reset on fire; accumulate input current `I`
  into `i_next`.
- **Realism gate:** mirrors the reference SNN kernel's byte layout (the
  matched-algorithm CUDA comparator used in the evaluation).

### Reference-kernel byte layout

`NeuronState` (32 B total, `#[repr(C, align(32))]`):

| Offset | Field         | Type  | Meaning |
|-------:|---------------|-------|---------|
| 0      | `v`           | f32   | Membrane potential (mV), ~ -80..+30 |
| 4      | `u`           | f32   | Recovery variable |
| 8      | `i`           | f32   | Input current (nA), this step |
| 12     | `last_spike`  | u32   | Sim step of last spike (STDP / refractory) |
| 16     | `id`          | u32   | Global neuron id |
| 20     | `layer`       | u16   | Layer index |
| 22     | `neuron_type` | u8    | 0 = excitatory, 1 = inhibitory |
| 23     | `flags`       | u8    | 0x01 FIRED, 0x02 REFRACTORY, 0x04 INPUT, 0x08 OUTPUT |
| 24     | `i_next`      | f32   | Accumulated synaptic input for the next step |
| 28     | `_reserved`   | u32   | Alignment padding |

`IzhikevichParams` (16 B total, `#[repr(C, align(16))]`):

| Offset | Field | Type | Meaning (RS preset) |
|-------:|-------|------|---------------------|
| 0      | `a`   | f32  | Recovery time scale (0.02) |
| 4      | `b`   | f32  | Recovery sensitivity (0.2) |
| 8      | `c`   | f32  | Post-spike reset of v (-65) |
| 12     | `d`   | f32  | Post-spike increment of u (8) |

Presets for the seven Izhikevich behaviours (RS, FS, IB, CH, LTS, TC,
RZ) are the standard constants.

## 3. Audit / Posting (enterprise ledger) — `Gpost/s`

- **Domain:** enterprise audit, anomaly detection.
- **State (32 B):** account hash, `balance`, `period_opening`,
  `n_postings`, `period`, `flags`, `status`.
- **Message:** `Posting { to, from, amount, HLC }` (16 B).
- **Handler:** apply the double-entry posting invariant; raise
  period-skew, overdraft, and round-amount anomaly flags; increment an
  activity-level counter consumed by downstream audit analytics
  (fraud triangle, segregation-of-duties, three-way match).
- **Realism gate:** ingests a DataSynth-generated `journal_entries.csv`
  unchanged (see `../datasynth/`).

## The general pattern

Every analytic on the substrate declares (i) a typed state struct that
fits Thm 5.1, (ii) a small set of message types, and (iii) a three-hook
handler `<on_init, on_message, on_commit>`. The substrate supplies the
rest — the tick loop, the phase barriers, the mailbox mechanics, and
the commit journal. What changes between, say, PageRank
(`pagerank_actor.py`) and Izhikevich is the state shape and the handler
body; what stays constant is the substrate.

============================================================
FILE: pseudocode/tick_loop.cu (sha256 d4f5c911bece00520c37cc2ff066aac837d47c8c556ee8d06dd1ba80a84c5f1c)
============================================================
// Substrate tick loop — schematic CUDA pseudocode.
//
// Reproduced from "Graph as App: A GPU Dataflow Substrate for
// Domain-Agnostic Living Networks" (Appendix A, Alg. tick-loop; see
// also §4 Substrate). This is SCHEMATIC pseudocode for reference, not
// a compilable translation unit: apply_handler / emit_outbound /
// hlc_tick / journal_append_if_leader / shutdown_requested stand in
// for the runtime primitives supplied by the (proprietary) engine and
// the RingKernel substrate.
//
// One thread is mapped to one actor. The phase barriers are grid-wide
// cooperative synchronisations. The loop body is domain-neutral by
// inspection: none of the operations references a particular state
// schema or message type. The handler h_A is user-supplied; the
// mailbox and state layouts are those of the typed-compaction theorem
// (Thm 5.1): per-actor footprint = sizeof(S) + capacity*sizeof(M) + h.

__global__ void tick_loop(
    S* states,                // per-actor state, laid out per Thm 5.1
    MailboxHeader* headers,   // per-actor inbox cursors (64-byte header)
    M* mailbox,               // flat inbox ring buffer
    uint32_t num_actors,
    uint32_t capacity,
    uint64_t* processed_counter
) {
    auto grid = cooperative_groups::this_grid();
    uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= num_actors) return;

    while (!shutdown_requested()) {
        // Phase 1: Drain -- pull head..tail into a local buffer.
        uint32_t head = headers[tid].head;
        uint32_t tail = headers[tid].tail;
        uint32_t mask = headers[tid].mask;

        // Phase 2: Process -- apply handler once per message.
        S local = states[tid];
        while (tail != head) {
            M msg = mailbox[tid * capacity + (tail & mask)];
            apply_handler(&local, &msg);   // user-supplied h_A
            tail += 1;
        }

        // Phase 3: Emit -- outbox messages enqueue into neighbour
        // inboxes via atomicAdd on target headers[d].head.
        emit_outbound(&local);

        // Phase 4: Commit -- flush state, advance HLC, journal.
        headers[tid].tail = tail;
        states[tid] = local;
        atomicAdd(processed_counter, processed);
        hlc_tick(tid);

        grid.sync();                       // phase barrier

        journal_append_if_leader(tid);     // one thread writes J
        grid.sync();                       // end-of-tick barrier
    }
}

============================================================
FILE: pseudocode/pagerank_actor.py (sha256 9c52ad0bb782df598af9b1f65c67c46f742ced4869bcffe5526672de2f36bbab)
============================================================
# PageRank, actor form — local rule, per-vertex handler.
#
# Reproduced from "Graph as App" (§5 Typed State, Alg. pagerank-actor).
# This is the worked example that shows how a classic batch analytic
# becomes a three-hook actor class on the substrate:
#
#   on_init       fires once when the actor is created
#   on_<message>  fires once per inbound message (during Process)
#   on_commit     fires once at the end of every tick (during Commit)
#
# Typed state: <rank: f32, pending: f32, deg_out: f32>  => s = 12 B.
# Message Contribution carries one f32 (sender rank / out-degree),
# so |M| = 4 B; at capacity c = 16 one PR actor occupies
# s + c*|M| + h = 12 + 64 + 64 = 140 B (Thm 5.1).
#
# The update is local: the body references only `self` and a single
# incoming contribution `c`. The only global state the substrate keeps
# across vertices is the tick barrier and the read-only parameters
# N (vertex count) and d (damping). One tick == one damped power
# iteration; see the paper for the equivalence argument and trace.


def on_init(self):
    """Lifecycle hook: runs once when the actor is created."""
    self.rank = 1 / N
    self.pending = 0.0
    fan_share = self.rank / self.deg_out
    for u in self.out_neighbors:
        emit(u, Contribution(fan_share))


def on_contribution(self, c: "f32"):
    """Per-message handler: fires once per inbound Contribution."""
    self.pending += c


def on_commit(self):
    """Commit hook: fires once at the end of every tick."""
    new_rank = (1 - d) / N + d * self.pending
    fan_share = new_rank / self.deg_out
    for u in self.out_neighbors:
        emit(u, Contribution(fan_share))
    self.rank = new_rank
    self.pending = 0.0

============================================================
FILE: datasynth/README.md (sha256 81b1a3cba175422a8cefcc32517047143555f32b129d68431524cd41d11708f2)
============================================================
# DataSynth audit ledger (third-domain input)

The third cross-domain workload (enterprise audit graph, paper §8.3)
ingests a **DataSynth-generated** double-entry ledger. The exact file
used in the reported run was a generated fixture written to a temporary
path (`/tmp/datasynth_fixture/journal_entries.csv`) and is **not**
checked in here, because it is reproducible from the open DataSynth
companion rather than a hand-authored artifact.

## Exact shape of the reported run

From `../docs/evaluation/h100_2026-04-23/dataflow_m0/audit_datasynth.log`:

| Property            | Value |
|---------------------|-------|
| Accounts (vertices) | 145   |
| Postings (edges)    | 5353  |
| Processed           | 5353  |
| Flagged accounts    | 47    |
| Kernel wall         | 0.031 ms |
| Throughput          | 173.573 Mpost/s |

The run loads `journal_entries.csv` unchanged, applies the double-entry
posting invariant in the `Audit` actor handler, and fires the
period-skew and overdraft anomaly flags against the dataset's
documented injection patterns.

## Logical schema

`journal_entries.csv` is a flat journal of double-entry postings. Each
row contributes a `Posting { to, from, amount, HLC }` message between
two GL-account actors; accounts are keyed by a stable hash. The
canonical column schema and the generative model (with provable
statistical properties and documented anomaly injections) are defined
by the DataSynth framework.

## Regenerating the ledger

DataSynth is the open companion that produces fully-provenanced
multi-layer enterprise datasets with known statistical ground truth:

> https://github.com/mivertowski/SyntheticData

Generate a comparable ledger (≈145 GL accounts, ≈5 K postings) with
DataSynth, point the audit run at the resulting `journal_entries.csv`,
and the substrate processes it unchanged. Exact counts depend on the
DataSynth seed and profile; the `audit_datasynth.log` here records the
shape of the specific fixture used in the paper.
