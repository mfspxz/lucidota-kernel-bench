# Graph as App — the article (FOUND)

**Verdict: FOUND.** Zack's correction was right — "graph as app" by the RustKernels
author is an **article (a paper)**, not an application. The earlier AccNet match was
the nearest *app*; this is the actual item.

## Bibliographic record

- **Title:** *Graph as App: A GPU Dataflow Substrate for Domain-Agnostic Living Networks*
- **Author:** Michael Ivertowski, "Independent Researcher (Zurich)" — the same author as
  RustCompute/RingKernel and RustKernels (GitHub: `mivertowski`)
- **Date:** 2026 (paper citation year). Evaluation sessions run 2026-04-20 and 2026-04-23;
  the artifacts repo was created 2026-06-03.
- **Canonical public URL:** https://github.com/mivertowski/graph-as-app — the paper's
  official reproducibility-artifacts repo (CC BY 4.0). The paper's citation as given there:
  "M. Ivertowski. *Graph as App: A GPU Dataflow Substrate for Domain-Agnostic Living
  Networks.* 2026."
- **Standalone paper PDF: NOT FOUND at any URL.** No DOI, arXiv ID, or publisher link
  appears in the repo (its only outbound links are NVIDIA's Nsight docs and the author's
  own repos), and title searches across the web, arXiv, and Semantic Scholar returned no
  posting of the paper itself. That is a statement about the search (routes listed at the
  bottom), not proof no PDF exists anywhere. Everything the author reproduces from the
  paper — §4/Appendix A tick loop, §5 PageRank actor, §8/Appendix B actor classes, §8.3
  audit-ledger shape — is saved verbatim in
  [GRAPH-AS-APP-ARTICLE-TEXT.md](sandbox://workspace/kernel-bench/GRAPH-AS-APP-ARTICLE-TEXT.md)
  (18,529 B, sha256 f842b35a489b7aa4d8515489cdf2480364c2227c5a8fe68aa4af99f6387c12eb;
  source tarball sha256 56cf6f85ab150458be014dda172414715edc4b57a8d5debe82e9cb06949f5c68).

## What "graph as app" means in his framing

The application **is** a graph of GPU-resident actors, and one fixed, domain-neutral
substrate runs all such applications. Concretely:

- The substrate is **RustGraph** (proprietary, built on his open RingKernel
  persistent-GPU-actor substrate). It fixes a single four-phase **tick loop** —
  Drain → Process → Emit → Commit — one thread per actor, grid-wide cooperative
  barriers, per-tick content-addressed journal commit, HLC advance, and a
  mapped-memory query path.
- An "app" on the substrate is just an **actor class**: a typed state struct, a small
  set of typed messages, and a three-hook handler (`on_init` / `on_message` /
  `on_commit`). The graph's vertices are actors; edges are message routes.
- The paper's central claim is **substrate neutrality**: the tick loop never changes
  between domains — only the state struct and handler differ. The proof offered is
  three proof-of-concept actor classes with identical substrate parameters
  (32 B state, 16 B messages, mailbox capacity 64, 64 B header → 1,120 B per actor,
  "Thm 5.1", ≈85 M actors of headroom on one H100 NVL):
  1. **Account/Transfer** — P2P ledger, fraud/AML (`Transfer` messages; balance,
     velocity EMA, risk z-score).
  2. **Izhikevich neuron** — spiking neural network (spike/synapse messages; the
     handler is the Izhikevich ODE step).
  3. **Audit/Posting** — enterprise double-entry ledger with anomaly flags, fed by
     his DataSynth generator.
- PageRank is the worked example (§5): one tick = one damped power iteration,
  expressed as a three-hook actor class — i.e., a classic batch graph analytic
  becomes a "living" actor graph with no substrate change.

## Headline numbers (paper claims, from the repo's claims→artifacts table)

All measured on NVIDIA H100 NVL (1–2 GPUs, locked clocks), logs in the repo:

| Claim | Value |
|---|---|
| Account/Transfer throughput | 5.50 Gmsg/s @ 1M actors |
| Izhikevich SNN | 19 Gsyn-ev/s (substrate-bound) |
| SNN CSR+STDP | 1.96 Gsyn-ev/s @ 100K×100; degree-sweep peak 10.79 Gsyn-ev/s |
| Audit | 5.57 Gpost/s @ 1M accounts |
| Mapped-memory query latency | 50 ns p50 |
| Specialised-vs-generic kernel gate | 0.99× (generic matches specialised) |
| Multi-GPU PageRank | 134 GB/s @ 1M nodes |
| Variance across runs | CV 0.06–2% |

Caveat carried from the repo itself: RustGraph and the matched-algorithm SNN
comparator kernel are **proprietary and not distributed** — the logs, manifests, and
Nsight profiles are what's independently checkable, not the implementation.

## Verbatim key quotes

> "The substrate is implemented by **RustGraph**, which is a **proprietary system and
> is not distributed in source form**. This repository exists so the paper's empirical
> claims remain independently checkable" — repo README

> "The point of the substrate-neutrality result: the tick loop in `tick_loop.cu` never
> changes between domains. Only the typed state struct and the per-message handler
> differ" — pseudocode/README.md

> "The three proof-of-concept classes below have **nothing in common at the application
> level and identical structure at the substrate level** — this is the empirical content
> of the substrate-neutrality proposition (paper §8)." — pseudocode/actor_classes.md

> "What changes between, say, PageRank and Izhikevich is the state shape and the handler
> body; what stays constant is the substrate." — pseudocode/actor_classes.md

> "One tick == one damped power iteration" — pseudocode/pagerank_actor.py (on PageRank
> as an actor class)

> Repo description: "Reproducibility artifacts (H100 NVL logs, manifests, Nsight
> profiles, pseudocode) for the paper 'Graph as App: A GPU Dataflow Substrate for
> Domain-Agnostic Living Networks'. The RustGraph implementation is proprietary."

## How it was found (and what was ruled out)

- The author's Hashnode blog (mivertowski.hashnode.dev, 6 posts, all DotCompute/.NET
  topics) and the RustKernels docs `articles/` folder (one article: accounting-network
  generation) do **not** contain it.
- His GitHub profile's `blog` field (ivlt.io) is an unrelated Swiss iOS music-app
  studio site — dead end.
- The find came from enumerating all 11 public repos via the GitHub API:
  `mivertowski/graph-as-app` is the paper's artifacts repo.
- Standalone-PDF routes run and empty: web search on the exact title and variants
  ("graph as an app", "the graph is the app", author + graph + article), arXiv title
  search, Semantic Scholar API (rate-limited, inconclusive), repo outbound links.
- Name-collision noise to ignore: "RustGraph" is also an unrelated IEEE TKDE 2024
  anomaly-detection paper by other authors.
