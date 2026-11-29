# RustGraph — Reverse-Engineered Architecture Spec

**Subject:** RustGraph, the proprietary GPU dataflow substrate in M. Ivertowski,
*Graph as App: A GPU Dataflow Substrate for Domain-Agnostic Living Networks* (2026).
**Purpose:** Build brief for an implementation of the documented semantics. Where the artifacts are silent, the choice is flagged as ours. An engineer
should be able to implement the substrate from this document alone.
**Method:** Reconstruction from (a) the paper material reproduced in the official
artifacts repo, (b) the raw H100 benchmark logs / manifests / Nsight captures in
that repo, (c) the open RingKernel substrate (RustCompute) that RustGraph is built
on and was extracted from.

## Confidence tags

| Tag | Meaning |
|---|---|
| **PROVEN** | Stated verbatim in paper pseudocode, or read directly from a log / open source file. |
| **INFERRED** | Forced by arithmetic on PROVEN numbers, or by the only open-code mechanism it can map onto. |
| **SPECULATIVE** | Plausible design consistent with all evidence; alternatives exist. |
| **UNKNOWN** | Cannot be determined from the artifacts. Listed again in §14. |

Evidence keys: `[paper §4/§5/§8, App. A/B]` = pseudocode files in
`repos/graph-as-app/pseudocode/` · `[log:<name>]` = file under
`repos/graph-as-app/docs/evaluation/` · `[RK:<path>]` = open RustCompute source.

---

## 1. System shape

```
Host (Rust, rustgraph-engine crate)
│  cuMemHostAlloc pinned/mapped buffers  ── zero-copy query path (volatile loads)
│  cooperative kernel launch (cuLaunchCooperativeKernel)
▼
GPU — ONE persistent (or once-launched) cooperative kernel: tick_loop
│  N actors, 1 logical thread per actor, grid-stride in practice (§3.3)
│  Per actor: state S (SoA/AoS array) · mailbox header (64 B) · ring slots c×|M|
│  Tick = Drain → Process → Emit → Commit, grid.sync() ×2 per tick
│  Leader thread appends one journal record J per tick
▼ (multi-GPU)
Peer GPU — disjoint actor partition, cross-partition contributions bulk-moved
over NVLink P2P each iteration (§10)
```

- RustGraph is a **separate proprietary crate** (`rustgraph-engine v0.1.0`,
  workspace path `crates/rustgraph-engine`, tests under `dataflow::poc::*`,
  `dataflow::poc_audit::*`, `dataflow::poc_snn*::*`, `dataflow::poc_mgpu_pagerank::*`)
  that depends on open `ringkernel-cuda 1.1.0`. **PROVEN** — every evaluation log
  carries the cargo banner `Compiling rustgraph-engine` and the
  `ringkernel-cuda` cooperative/cluster/lifecycle/migration kernel build lines.
- The relationship is bidirectional: RustCompute CHANGELOG [0.4.0] records
  "~7,000+ lines of proven GPU infrastructure extracted **from RustGraph into
  RingKernel**" — i.e. RustGraph is the older system; RingKernel is its
  generalised open descendant. **PROVEN** `[RK:CHANGELOG.md §0.4.0]`. Consequence
  for reconstruction: where the paper is silent, the RingKernel mechanism of the
  same name is the best available proxy, and is tagged INFERRED, never PROVEN.
- Two execution forms appear in the artifacts and must not be conflated:
  1. **The paper model** — a persistent `while (!shutdown)` tick loop
     `[paper App. A]`.
  2. **The M0 PoC kernels actually benchmarked** — once-launched specialised
     kernels (`audit_dataflow_specialized`, `snn_csr_step` are the literal
     profiled kernel names `[log:harden/ncu_*.txt]`) that process a preloaded
     mailbox batch in a single pass and exit. The headline throughput numbers
     (§11) come from form 2. The tick semantics of form 1 are the paper's
     specification of what form 2's inner pass does once.

---

## 2. Actor model

### 2.1 Interface (the only domain-specific surface)

An actor class is exactly a triple **PROVEN** `[paper §8]`:

```
I = < S : typed state struct,
      M : finite set of typed message types, all with one fixed size |M|,
      h_A : three hooks >
  on_init(self)                      — once, at actor creation
  on_message(self, msg)              — once per inbound message, in Process
  on_commit(self)                    — once per tick, in Commit; may emit()
```

`emit(dst, msg)` is available inside `on_init` and `on_commit` (and, by the
Emit-phase design, messages produced during Process are staged in local state
and flushed in Emit — see §4). Routing unit = **actor index** (u32) **PROVEN**
`[paper §8 parameter table]`. There is no name service, no dynamic discovery in
any artifact.

### 2.2 Canonical substrate parameters

**PROVEN** `[paper §8, "Substrate-level parameters"]`, identical for all three
proof-of-concept classes:

| Parameter | Value |
|---|---|
| State size `s` | 32 B |
| Message size `\|M\|` | 16 B |
| Mailbox capacity `c` | 64 slots (power of two; mask = c−1) |
| Header size `h` | 64 B |
| **Per-actor footprint** | `s + c·|M| + h = 32 + 1024 + 64 = 1,120 B` (Thm 5.1) |
| Headroom claim | ≈85 M actors on one H100 NVL (1,120 B × 85 M ≈ 95.2 GB ≈ H100 NVL HBM) |

The footprint formula is **per actor class**: PageRank uses `s=12 B, |M|=4 B,
c=16 → 140 B/actor` **PROVEN** `[paper §5 header]`. An implementation must
therefore treat `(s, |M|, c, h)` as compile-time (generic/const-generic)
parameters of the substrate instantiation, not runtime constants.

### 2.3 The three reference classes (acceptance fixtures)

1. **Account/Transfer** — state fields `balance, velocity, risk_z, n_tx,
   HLC_last` in 32 B; message `Transfer{to, from, amount, HLC}` in 16 B;
   handler: `balance += amount`, velocity EMA update, risk z-score recompute.
   **PROVEN** `[paper §8.1]`. Byte-fit derivation (**INFERRED**): the message
   budget forces `to:u32 + from:u32 + amount:f32 = 12 B`, leaving exactly 4 B
   for HLC — the on-wire HLC is a **u32 truncation** (logical/tick counter),
   not the 24 B host HLC timestamp (§8). State fit: `balance:f64(8) +
   velocity:f32(4) + risk_z:f32(4) + n_tx:u32(4) + HLC_last:u64(8) + pad(4)
   = 32 B` is one consistent packing; exact field widths are **UNKNOWN**.
2. **Izhikevich neuron** — state layout is given byte-for-byte **PROVEN**
   `[paper App. B]`: `v:f32@0, u:f32@4, i:f32@8, last_spike:u32@12, id:u32@16,
   layer:u16@20, neuron_type:u8@22, flags:u8@23, i_next:f32@24, _reserved:u32@28`,
   `#[repr(C, align(32))]`. Messages: 7 kinds (`Spike, ExcitSyn, InhibSyn, Ext,
   Reset, Probe, Homeostasis`), each 16 B ⇒ a ≥3-bit tag inside the 16 B slot
   (**INFERRED**: tag + payload union; tag position UNKNOWN). Handler:
   half-step Euler on `v`, full step on `u`, spike at `v ≥ 30 mV`, reset,
   accumulate input into `i_next`.
3. **Audit/Posting** — state `account_hash, balance, period_opening,
   n_postings, period, flags, status` in 32 B; message
   `Posting{to, from, amount, HLC}` 16 B; handler enforces the double-entry
   invariant and raises period-skew / overdraft / round-amount flags.
   **PROVEN** `[paper §8.3]`.

---

## 3. Memory layout and residency

### 3.1 Device allocations (per substrate instance)

**PROVEN** from the `tick_loop` signature `[paper App. A]`:

```cuda
S*            states;    // num_actors × s, actor i at states[i]
MailboxHeader* headers;  // num_actors × 64 B, actor i at headers[i]
M*            mailbox;   // num_actors × c slots, actor i slot k at
                         // mailbox[i*c + (k & mask)]
uint64_t*     processed_counter;  // global, atomicAdd per actor per tick
```

- Mailbox is a **flat per-actor ring**: actor-major layout, slot index masked
  (`tail & mask`, `mask` stored in the header). **PROVEN**.
- Header (64 B) contains at minimum `head:u32` (producer cursor, written by
  *other* actors via atomicAdd), `tail:u32` (owner cursor), `mask:u32`.
  **PROVEN fields** `[paper App. A]`; the remaining ≥52 B are **UNKNOWN**
  (plausibly: HLC state, processed count, flags, padding to a cache sector —
  cf. the open substrate's 128 B `ControlBlock` with head/tail/capacity/mask/
  HLC/error fields `[RK:ringkernel-core/src/control.rs]`, **INFERRED** as the
  design ancestor; RustGraph's header is half that size, so it is a *reduced*
  per-actor header, with lifecycle/control evidently living elsewhere or in
  the unused bytes).
- All actor state and mailboxes are **GPU-resident for the whole run**; nothing
  in any log shows per-tick host transfers. **PROVEN by absence + throughput
  arithmetic** (§11): the measured rates are only reachable with HBM-resident
  state.
- State array element type is the class's `S` as a plain struct (the Izhikevich
  layout is a single `#[repr(C)]` struct) ⇒ **AoS layout** **INFERRED**.
  (AoS at 32 B stride is uncoalesced in the textbook sense, but each thread
  touches exactly its own actor's 32 B = one 32 B sector — the minimum
  transaction size — so AoS costs nothing extra at this access pattern.)

### 3.2 Host-visible memory

- A **pinned/mapped region** mirrors queryable state for the host query path
  (§7). The open substrate's mechanism is `cuMemHostAlloc` +
  `ptr::read_volatile` on the host pointer `[RK:ringkernel-cuda/src/
  persistent.rs CudaMappedBuffer]` — **INFERRED** as RustGraph's mechanism;
  the paper's own words are "mapped volatile load" **PROVEN** `[paper §8]`.
- What exactly is mirrored (full state array? a projection? the processed
  counter?) is **UNKNOWN**. The 50 ns figure (§7) is consistent with the host
  reading a host-RAM-resident line, i.e. the mirrored copy lives in pinned
  host memory written by the GPU over the bus, not device HBM read back over
  PCIe per query.

### 3.3 Thread mapping — the pseudocode simplifies the thread mapping

Paper: "one thread is mapped to one actor", `if (tid >= num_actors) return`
**PROVEN as written** `[paper App. A]`. But cooperative launch caps resident
threads at ≈132 SM × 2,048 = 270,336 on H100, while the logs run **10 M
actors** `[log:scale_sweep.log]`. Therefore the shipped kernel cannot be
one-resident-thread-per-actor; each thread must service
`ceil(num_actors / resident_threads)` actors per tick (grid-stride over
actors within each phase), or actors are processed in waves. **INFERRED**
(forced). Any equivalent implementation must do the same; the per-actor
semantics in §4 are unaffected because actors are independent within a phase.

---

## 4. The tick loop

### 4.1 Pseudocode (paper, normalised)

**PROVEN** `[paper App. A]`, annotations mine:

```cuda
__global__ void tick_loop(S* states, MailboxHeader* headers, M* mailbox,
                          uint32_t num_actors, uint32_t capacity,
                          uint64_t* processed_counter) {
  grid = cooperative_groups::this_grid();
  tid  = global_thread_id();              // one actor: a = tid (see §3.3)
  while (!shutdown_requested()) {
    // ── Drain + Process (fused in the pseudocode) ──────────────
    head = headers[a].head;               // snapshot producer cursor
    tail = headers[a].tail;               // my consumer cursor
    mask = headers[a].mask;
    S local = states[a];                  // state → register/local
    n = 0;
    while (tail != head) {                // FIFO over ring slots
      msg = mailbox[a*capacity + (tail & mask)];
      apply_handler(&local, &msg);        // on_message hook
      tail += 1; n += 1;
    }
    // ── Emit ───────────────────────────────────────────────────
    emit_outbound(&local);                // for each staged outbound msg:
                                          //   slot = atomicAdd(&headers[d].head, 1)
                                          //   mailbox[d*c + (slot & mask)] = msg
    // ── Commit ─────────────────────────────────────────────────
    headers[a].tail = tail;               // publish consumption
    states[a] = local;                    // state write-back
    atomicAdd(processed_counter, n);
    hlc_tick(a);                          // advance my HLC (§8)
    grid.sync();                          // barrier 1: all commits visible
    journal_append_if_leader(a);          // ONE thread appends J_tick (§6)
    grid.sync();                          // barrier 2: end of tick
  }
}
```

### 4.2 Phase semantics an implementer must preserve

1. **Snapshot isolation per tick.** An actor processes exactly the messages
   whose head-slots were claimed before its Drain snapshot. A message emitted
   in tick *t* lands in a slot beyond the recipient's already-read `head`
   snapshot (or the recipient has passed Drain) ⇒ it is processed in tick
   *t+1*, never *t*. This is what makes PageRank's "one tick = one iteration"
   equivalence (§9) hold. **INFERRED** from the code shape + §5's claim.
2. **Emission is not barrier-separated from Process in the pseudocode** —
   Emit happens per-actor right after its own Process, *before* barrier 1.
   Safety comes from (1), not from a phase barrier between Process and Emit.
   The four phases are logical phases with only two grid
   barriers, both in Commit (Drain, Process, Emit, Commit).
   **PROVEN** by the pseudocode's barrier placement.
3. **FIFO per (sender→receiver) pair is not guaranteed; FIFO per mailbox is
   claim order.** Slots are claimed by `atomicAdd` on the destination head
   from many concurrent senders; the ring order is the atomic-claim order,
   which is nondeterministic across senders. Within one sender emitting
   sequentially to one destination, claim order = emission order.
   **INFERRED** (forced by atomicAdd claiming).
4. **Exactly-once processing, at-most-once delivery.** A claimed slot is
   processed exactly once *if the tick completes* (tail advances past it
   exactly once). Delivery can lose messages on overflow (§5) or crash (§13).
5. `processed` in the pseudocode's `atomicAdd(processed_counter, processed)`
   is the per-actor drained count `n` (the variable is undefined in the
   schematic — the only consistent reading). **INFERRED**. The logs'
   `processed=` totals always equal the injected message totals
   **PROVEN** `[log:scale_sweep.log, audit_scale_sweep.log]`, i.e. the
   counter is a correctness oracle, not a sample.

### 4.3 Barrier mechanism

- Cooperative groups `grid.sync()`, requiring a cooperative launch with the
  whole grid co-resident. **PROVEN** `[paper §8 + App. A]`. The open substrate
  compiles cooperative kernels and falls back to a software atomic barrier
  (counter + generation in the control block) when the grid exceeds
  cooperative limits `[RK:ringkernel-cuda/src/persistent.rs,
  ringkernel-cuda/src/phases.rs SyncMode]` — **INFERRED** fallback for
  RustGraph; the paper names only cooperative sync.
- Cost context: at 1 M actors / 5 msgs each, one PoC pass = 0.911 ms
  `[log:scale_sweep.log]`; a cooperative grid.sync on H100 is ~10–30 µs, so
  two barriers/tick are affordable in the persistent form but the PoC numbers
  are single-pass (no per-tick barrier cost amortised over many ticks is
  measurable from the artifacts). Barrier cost at 10 M actors is **UNKNOWN**.

---

## 5. Mailbox mechanics and failure semantics

- **Enqueue:** `slot = atomicAdd(&headers[d].head, 1); mailbox[d*c + (slot &
  mask)] = msg;` **PROVEN** `[paper App. A, Emit comment]`. Note the race the
  pseudocode accepts: the slot index is claimed *before* the payload is
  written; a consumer in the *same* tick cannot see it (its `head` snapshot
  predates the claim, §4.2.1), and by the next tick barrier 1 + the
  write-before-barrier ordering make the payload visible. An implementation
  must preserve: payload write happens-before barrier 1 of the emitting tick.
- **Capacity/overflow:** `c = 64`, ring wraps by mask. The pseudocode contains
  **no full check** — if producers claim > c slots ahead of the consumer's
  tail, unread slots are silently overwritten (classic ring overwrite).
  Whether the shipped engine checks is **UNKNOWN**. The open substrate tracks
  `queue_pressure`, `backpressure_threshold` (default 200/255) and a
  `messages_dropped` counter in its control block
  `[RK:ringkernel-cuda/src/persistent.rs PersistentControlBlock]`
  (**INFERRED** ancestor design).
  **For our implementation (normative choice, flagged as ours):** on Emit, if
  `head_claimed - tail_published >= c`, increment a per-actor
  `dropped_overflow` counter and discard the message (never overwrite an
  unread slot, never block — blocking inside a grid-synchronised tick
  deadlocks). This deviates from silent overwrite deliberately; §14 lists it.
- **Backpressure between ticks:** none in the paper. Senders are actors, so
  overload manifests as overflow, above.
- **Host→actor injection:** how external messages (e.g. the 5 M transfers in
  the sweep) enter mailboxes before a run is **UNKNOWN** from the artifacts
  (presumably host writes into the mapped/device mailbox region before
  launch, or an `on_init` generator). The sweeps inject exactly 5 messages
  per actor (msgs = 5 × actors in every scale log) **PROVEN arithmetic**
  `[log:scale_sweep.log]`.

---

## 6. Journal (per-tick, content-addressed)

Evidence is thin — exactly three paper statements: "Journal commit: per tick,
content-addressed" `[paper §8 table]`; `journal_append_if_leader(tid)` —
"one thread writes J" — after barrier 1 `[paper App. A]`; and the Commit
phase description "flush state, advance HLC, journal".

What is **forced** by the performance envelope (**INFERRED**): at 1 M actors
a tick's useful work is ~0.9 ms; a journal that hashed all state per tick
(32 MB) would cost ~10–30 µs in hashing alone plus a device→host transfer —
possible but it cannot involve copying state off-device per tick without
showing up in the numbers. The journal record per tick is therefore **small
and O(1)-ish**: at minimum `(tick_index, processed_counter_total,
hlc_max_or_leader_hlc, digest)` where `digest` is a rolling/content hash
updated from per-tick data, not a full state re-hash.

What "content-addressed" most plausibly means here (**SPECULATIVE**, mapped
to the open code): the open substrate's `Checkpoint::content_digest()` is an
ordered CRC32-based digest over named chunks, and delta checkpoints record
their parent digest, forming a hash chain `[RK:ringkernel-core/src/
checkpoint.rs]`. The RustGraph journal is most plausibly the per-tick
analogue: `J_t = (t, HLC_t, processed_t, digest_t)` with
`digest_t = H(digest_{t-1} ‖ tick summary)`, stored at an address derived
from `digest_t`. Neither the hash function, the tick summary's contents, the
storage medium (device ring? mapped host ring?), nor retention are in any
artifact — all **UNKNOWN** (§14). **For our implementation (ours):**
append-only host-mapped ring of 64 B records
`{tick:u64, hlc_physical:u64, hlc_logical:u64, processed:u64,
state_digest:u64 (xxhash of a strided state sample ⊕ rolling hash),
prev_digest:u64, _pad}` written by thread 0 between the two barriers;
content address = the rolling digest. Do not claim this matches RustGraph's
format — it matches its *stated properties* (per-tick, single-writer,
content-addressed, cheap).

Crash semantics of the journal (does replay exist? is J a recovery log or an
audit artifact?) — **UNKNOWN**. No artifact shows recovery being exercised.

---

## 7. Host query path ("50 ns")

- Paper: "Query path: mapped volatile load" **PROVEN** `[paper §8]`.
- Log: 10,000 samples over 1 M actors: **p50 = 50 ns, p95 = 140 ns,
  p99 = 160 ns, mean 55.2 ns** **PROVEN** `[log:pinned_query_latency.log]`.
- Mechanism (**INFERRED**, mapped to `[RK:persistent.rs CudaMappedBuffer]`):
  host code does `ptr::read_volatile(host_ptr + actor_offset)` on a
  `cuMemHostAlloc`-pinned, device-mapped buffer. No syscall, no CUDA API
  call, no kernel launch. 50 ns ≈ one host DRAM access — so the value read
  is the **host-RAM copy** the GPU DMA-writes; the 50 ns is host read
  latency only, *excluding* GPU→host propagation delay (bus write
  visibility, typically µs-scale and unmeasured in the artifacts).
- **Discrepancy an implementer must know:** the specialised-vs-generic bench
  reports `query_p50_ns ≈ 6,920` in the same run as the throughput numbers
  `[log:bench_specialised_vs_generic.log]` — ~138× the pinned figure. The
  two numbers measure different paths: 6.9 µs is consistent with a
  synchronised query (round-trip through the running kernel / a fresh
  mapped read of device-owned memory over PCIe), 50 ns with an unsynchronised
  volatile read of the host mirror. The paper's headline uses the 50 ns
  path. Both are **PROVEN as measured**; which path a given API call takes
  is **UNKNOWN**.

---

## 8. HLC causal ordering

- Every actor advances its HLC once per tick in Commit (`hlc_tick(tid)`)
  **PROVEN** `[paper App. A]`. Account/Audit state carries `HLC_last`;
  Transfer/Posting messages carry an HLC field **PROVEN** `[paper §8]`.
- The open substrate's HLC (**INFERRED** as the shared design;
  `[RK:ringkernel-core/src/hlc.rs]`): timestamp =
  `(physical:u64 µs since epoch, logical:u64, node_id:u64)`, ordered
  lexicographically (physical, logical, node); packed for atomics as
  `u128 = physical<<64 | logical<<16 | node_id&0xFFFF`; `tick()` =
  `physical = max(wall, last_physical)`, `logical = (physical==last ?
  logical+1 : 0)`; `update(received)` takes the max componentwise then
  increments — the standard Lamport/HLC rules; max tolerated skew 60 s.
  Per-kernel compact state `HlcState` = `(physical, logical)` = 16 B.
- RustGraph deltas (**INFERRED** from byte budgets, §2.3): per-actor HLC
  state ≤ 8 B in the 32 B class states and the on-wire message HLC is a
  **u32** — consistent with the tick acting as the physical component in a
  fully grid-synchronised system: when all actors share a global tick
  barrier, `physical := tick_index` is identical everywhere, causal order
  reduces to `(tick, logical, actor_index)`, and a u32 tick/logical fits.
  This simplification is *only* valid because of the global barrier — it is
  a direct consequence of the tick design: **synchrony reduces the
  HLC to (tick, logical, actor).** An implementation that keeps the barrier may do the
  same; one that drops it must restore the full 16–24 B HLC.
- Whether `on_message` performs `hlc.update(msg.hlc)` per message (full HLC
  receive rule) or HLC advances only by `hlc_tick` is **UNKNOWN**; with the
  barrier argument above the two are observationally equivalent for
  cross-actor causality at tick granularity.

---

## 9. PageRank as ticks

**PROVEN** mapping `[paper §5, pseudocode/pagerank_actor.py]`:

- Actor per vertex. State `<rank:f32, pending:f32, deg_out:f32>` (12 B).
  Message `Contribution(f32)` = sender's `rank / deg_out` (4 B).
- `on_init`: `rank = 1/N; emit(rank/deg_out) to all out-neighbours`.
- `on_contribution(c)`: `pending += c` (the whole Process phase).
- `on_commit`: `rank ← (1−d)/N + d·pending`; emit new `rank/deg_out` to all
  out-neighbours; `pending ← 0`.
- By §4.2.1, contributions emitted in tick *t* are accumulated in tick *t+1*
  and applied at *t+1*'s Commit ⇒ **one tick ≡ one damped power iteration**
  exactly, with `d` and `N` as read-only global parameters.
- Deviations from textbook PageRank an implementer must note: **no dangling-
  node correction** in the actor form (a `deg_out = 0` vertex emits nothing;
  its mass leaks — the open substrate's separate phases.rs PageRank *does*
  compute a dangling sum via block reduction + atomicAdd
  `[RK:ringkernel-cuda/src/phases.rs]`, so the production graph kernel and
  the paper's actor form differ here); contributions are f32, accumulation
  order is atomic-claim order ⇒ results are **not bit-reproducible** across
  runs (float addition non-associativity), only statistically convergent.
- Convergence evidence: separate RustGraph-side evaluation (ringkernel-graph
  harness) shows PageRank converging in 9 (random), 18 (scale-free), 24
  (RMAT) ticks `[log:harden/gpu_scale_evaluation.log]` — tick counts, again
  confirming tick ≡ iteration.

---

## 10. Multi-GPU partitioning

**PROVEN** from `[log:mgpu_pagerank_e2e.log]` + `[log:nvlink_topo.txt]`
(2× H100 NVL, NVLink status OK both directions):

| Nodes | avg_deg | cross_ratio | iter_mean | total (20 iters) | NVLink |
|---|---|---|---|---|---|
| 100 K | 16 | 0.4997 | 0.064 ms | 1.276 ms | 50.1 GB/s |
| 500 K | 16 | 0.4999 | 0.140 ms | 2.807 ms | 114.0 GB/s |
| 1 M | 16 | 0.5001 | 0.238 ms | 4.769 ms | **134.2 GB/s** |

Derivations (**INFERRED**, arithmetic forced):

- Edges = 16 M at 1 M nodes. Per-GPU local edges ≈ 4.0 M, cross edges
  ≈ 4.0 M **each direction** (`local_0=3,999,887, cross_01=4,000,107, …`)
  ⇒ the partition splits *edges* ~50/50 ⇒ vertices are split into two
  contiguous (or random) halves with a random graph — cross_ratio 0.5001 is
  the signature of an **unoptimised (hash/contiguous + random graph)
  partition**, not a graph partitioner (a real partitioner would push cross
  well below 0.5 on structured graphs; on this synthetic random graph 0.5
  is the floor for any balanced split).
- NVLink bytes total = 640,068,960 B over 20 iterations = 32.0 MB/iter.
  Cross contributions per iter = 8.0 M. 32.0 MB / 8.0 M = **exactly 4 B per
  cross contribution** ⇒ cross-GPU traffic is the raw f32 contributions,
  with **zero per-message envelope on the wire** (no header, no HLC, no
  destination id — destination must be implicit in buffer position, i.e.
  contributions are packed into a per-peer dense/exchange buffer indexed
  by target vertex, or CSR-ordered by (peer, target)). **INFERRED**; the
  packing layout itself is **UNKNOWN**.
- 134 GB/s is ~15 % of NVLink's headline bandwidth ⇒ the path is
  latency/synchronisation-bound (bulk copy per iteration + barrier across
  GPUs), not bandwidth-bound. Per-iteration exchange is a **bulk peer copy**
  (the open substrate uses `cuCtxEnablePeerAccess` + `cuMemcpyPeerAsync`,
  258 GB/s sustained K2K at 16 MiB chunks `[RK:CLAUDE.md]`) — **INFERRED**
  mechanism; per-message NVLink transactions are excluded by the 4 B
  arithmetic (a transaction per 4 B payload could not reach 134 GB/s).
- Cross-GPU synchronisation per iteration (how the two grids barrier
  together — host stream sync between per-GPU kernels vs device-side flags)
  is **UNKNOWN**. The 20-iteration total (4.769 ms) vs single-GPU iteration
  cost implies the exchange adds ≈0.1 ms/iter at 1 M nodes.
- Actor migration between GPUs exists in the underlying substrate
  (quiesce → drain in-flight → CRC32-checksummed state transfer → restore
  `[RK:persistent.rs migration fields]`) but **no artifact shows RustGraph
  repartitioning dynamically**; treat partitioning as **static at load**.

---

## 11. Performance model — what the numbers force

All **PROVEN** measurements, H100 NVL, locked clocks 1,785 MHz:

| Workload | Scale | Time | Rate |
|---|---|---|---|
| Transfer (specialised PoC) | 1 M actors × 5 msg | 0.911 ms | 5.49 Gmsg/s |
| Transfer | 10 M actors × 5 msg | 9.470 ms | 5.28 Gmsg/s |
| Audit (specialised PoC) | 1 M × 5 postings | 0.898 ms | 5.57 Gpost/s |
| Izhikevich drain+process | 1 M × 20 spikes | 1.031 ms | 19.4 Gsyn-ev/s |
| SNN CSR+STDP (traversal) | 100 K × deg 100 | — | 1.96 Gsyn-ev/s |
| SNN CSR degree sweep peak | 100 K × deg 1000 | — | 10.79 Gsyn-ev/s |

Derived constraints (**INFERRED**):

1. **Transfer/Audit budget.** 5.5 Gmsg/s × 16 B = 88 GB/s of message payload
   — trivial vs HBM (~3 TB/s). Adding state read+write (32 B × 2 × 1 M per
   5-msg batch = 64 MB / 0.911 ms ≈ 70 GB/s) and header traffic still leaves
   the kernel far below bandwidth limits ⇒ the PoC kernel is **bound by
   atomic-claim contention and latency, not bandwidth**: each of 5 M
   messages costs ≈0.18 ns of wall time aggregate; the serialising resource
   is `atomicAdd` on destination heads (5 msgs/actor spread over random
   destinations ⇒ low same-address contention) plus ring slot reads. An
   equivalent implementation must keep per-message work at: 1 atomic claim
   (amortised — see §12), 1 slot read, ~10 FLOPs of handler, 1 slot write
   on emit. Anything heavier per message (hashing, indirection, virtual
   dispatch) breaks the rate.
2. **Izhikevich 19 Gsyn-ev/s caveat.** In the sweep, `spikes_out = 0` at
   every scale — the 19 G figure is **drain + ODE-process of 20 preloaded
   input messages per neuron, with no fan-out emission measured**. The
   honest full-traversal number is the CSR+STDP kernel's 1.96 Gsyn-ev/s
   (100 K × 100), rising to 10.79 G at degree 1000 where fan-out amortises.
   Do not quote 19 G as a recurrent-network rate.
3. **Rate invariance 100 K → 10 M actors** (4.47 → 5.49 → 5.28 Gmsg/s)
   ⇒ no per-actor serial bottleneck (no global lock on the hot path; the
   leader journal write is per-tick, not per-message — consistent with §6).
4. **Variance** CV 0.06–0.6 % at scale (audit), ≤2 % (SNN CSR)
   `[log:*_variance.log]` ⇒ no dynamic load balancing, no work stealing on
   the PoC path; static assignment (§3.3) with uniform synthetic load.
   Real skewed graphs will not inherit this variance profile — **the
   artifacts contain no skewed-load PoC result** (the graph-harness log
   shows scale-free PageRank ticks costing the same ~25 ms as random at
   equal size, but that is a different kernel family).

---

## 12. Generic vs specialised — the 0.99× gate

**PROVEN** measurements `[log:bench_specialised_vs_generic.log,
bench_heavy.log]`, 1 M actors, 5 M messages, capacity 64:

| Variant | Kernel time | Throughput |
|---|---|---|
| specialised | 0.908 ms | 5,507 Mmsg/s |
| generic | 0.907 ms | 5,516 Mmsg/s |
| specialised, heavy handler | 0.929 ms | 5,380 Mmsg/s |
| generic, heavy handler | 0.917 ms | 5,451 Mmsg/s |

`speedup (spec/gen) = 0.9984` light, `0.9869` heavy — i.e. **the generic
kernel is nominally faster in both runs**; "0.99×" is the paper's rounding
of "no measurable difference". Kernel names prove the specialised side is a
distinct compiled kernel per domain (`audit_dataflow_specialized`,
`snn_csr_step`).

Mechanism that makes generic ≈ specialised (**INFERRED**, jointly forced):

1. **Identical memory traffic.** Both variants move the same bytes (§11.1);
   the workload is atomic/latency-bound, so handler dispatch cost hides
   under memory latency. Even the "heavy" handler adds only ~2 % — the
   fixed per-message cost (claim + slot movement) dominates the handler.
2. **Dispatch is not virtual.** A generic GPU kernel cannot afford
   per-message function pointers (divergent, un-inlinable). The only
   dispatch consistent with parity is: message tag (small integer) →
   `switch` over handler arms **inlined into one templated kernel**, with
   the handler bodies compiled in — i.e. "generic" = one kernel
   parameterised by a closed set of actor classes (Rust generics /
   C++ templates / macro-generated), specialised = the same code with the
   switch constant-folded to one arm. After compilation the instruction
   streams differ by a predictable branch per message. That branch is
   free at this bound.
3. **Implication for our build:** implement the substrate as a const-generic
   kernel over an enum of message types with inlined handlers; a
   per-domain monomorphised build is then an optimisation with an expected
   gain of ≈0 %, to be spent only if profiling on *real* (skewed,
   handler-heavy) workloads shows otherwise. The gate does **not** license
   dynamic dispatch, boxed handlers, or interpreted handlers — none of
   those were measured.

---

## 13. Failure semantics (consolidated)

| Failure | Behaviour | Tag |
|---|---|---|
| Mailbox overflow (> c unprocessed) | Pseudocode: silent ring overwrite. Shipped behaviour UNKNOWN. Our normative choice: drop + per-actor counter (§5). | UNKNOWN / ours |
| Handler fault (domain invariant violated, e.g. audit overdraft) | Not an engine fault: handler raises domain flags in state (`flags` field) and processing continues. **PROVEN** pattern `[paper §8.3]`. Engine-level panic/trap semantics UNKNOWN. | PROVEN (domain) / UNKNOWN (engine) |
| Crash mid-tick | No recovery exercised in any artifact. State write-back is per-actor in Commit; a crash between an actor's state flush and barrier 1 leaves a torn tick (some actors at t+1, some at t). The journal (§6) is the only structure positioned to detect/repair this; whether it does is UNKNOWN. Our implementation: treat ticks as atomic only at barrier 2; on restart, roll to last journalled tick or declare the run lost — do not silently continue a torn tick. | UNKNOWN / ours |
| Shutdown | `shutdown_requested()` polled once per tick (host writes a flag in mapped control memory — cf. `should_terminate` in both open control blocks). Actors finish the current tick; no drain guarantee is stated. | INFERRED |
| Duplicate delivery | Cannot occur within a completed tick (§4.2.4). Across crash/restart: UNKNOWN. | — |
| Ordering | Per-mailbox claim order; causal order via HLC (§8); no cross-mailbox ordering guarantee beyond tick boundaries. | INFERRED |

---

## 14. Unknowns — what the artifacts cannot determine

1. MailboxHeader's full 64 B layout beyond `head/tail/mask`.
2. Exact field widths/packing of Account and Audit 32 B states.
3. Message tag placement/encoding inside the 16 B slot (multi-kind classes).
4. Journal: record format, hash function, storage location, retention, and
   whether it is used for recovery or only audit/provenance.
5. Whether `on_message` runs the HLC receive-update rule per message.
6. Overflow behaviour of the shipped engine (overwrite vs drop vs stall).
7. Host→actor message injection path for external workloads.
8. Which query API returns 50 ns vs 6.9 µs, and the freshness bound of the
   mapped mirror.
9. Grid configuration actually used (blocks, threads/block, actors/thread)
   and barrier cost at 10 M actors; whether the software-barrier fallback
   is used at scale.
10. Multi-GPU: cross-buffer packing layout, cross-GPU barrier mechanism,
    partitioner (if any) for non-random graphs, behaviour at > 2 GPUs.
11. Nsight counter values: the `.ncu-rep` files are binary and the adjacent
    `*_summary.txt` files in the repo contain only profiler banner/error
    text — **no SM/memory throughput counters are extractable** from the
    checked-in artifacts. Kernel names were the only yield.
12. Whether the persistent tick_loop (paper form) has ever been benchmarked
    end-to-end; all headline numbers are single-pass PoC kernels.
13. Dynamic actor creation/destruction and graph mutation mid-run (the
    substrate is called "living networks", and the open descendant has a
    full actor-lifecycle/migration machinery, but no RustGraph artifact
    exercises spawn/kill/migrate).
14. Tenant isolation / VynGraph provenance features of the open descendant —
    present in RingKernel 1.1, unattributable to RustGraph from artifacts.

---

## 15. Implementation blueprint (normative summary)

Build these components, in this dependency order:

1. **Layout engine (host, Rust):** const-generic over `(S, M, c)`; allocates
   `states[N]`, `headers[N]` (64 B: head/tail/mask + HLC + counters),
   `mailbox[N*c]`, `processed_counter`, pinned mapped mirror + control
   block (terminate flag, barrier state). All capacities powers of two.
2. **Tick kernel (CUDA, cooperative launch):** §4.1 with grid-stride actor
   mapping (§3.3), software-barrier fallback if the grid cannot be
   co-resident. Handlers inlined via enum dispatch (§12.2).
3. **Emit path:** staged outbox in registers/local memory during Process;
   atomicAdd claim + slot write in Emit; overflow = drop + counter (§5).
4. **HLC:** full `(physical, logical, node)` on host; on-device per-actor
   `(tick, logical)` u32 pair under the barrier argument (§8), u32
   truncation in messages.
5. **Journal:** single-writer append between the barriers, §6 format
   (ours), content address = rolling digest chained to previous tick.
6. **Query service (host):** volatile reads of the mapped mirror (§7);
   document the freshness caveat; offer the synchronised query as a
   separate, honestly-priced (~7 µs) operation.
7. **Multi-GPU (phase 2):** static vertex partition; per-peer dense
   contribution exchange buffers (4 B payload, position-implicit
   addressing); bulk peer copy + per-iteration sync (§10).
8. **Acceptance fixtures:** the three §2.3 classes + PageRank (§9) with the
   logs' exact scales; gates = processed-counter equality, §11 rates
   within 2× on equivalent hardware, generic/specialised ratio ≥ 0.95,
   PageRank tick-equivalence against a reference power iteration.

*End of spec. Every PROVEN claim traces to a file named above; every place
this document invents a mechanism it says so (§5 overflow, §6 journal
format, §13 crash policy are ours, chosen to satisfy the stated
properties).*
