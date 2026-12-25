# C5 TRACE integration receipt — kernel-bench (5 slots, 2026-12-24)

No NIM fired. Source: nim-third-1000 quarantine/results.jsonl usable TRACE, mapped to C5
slots by ledger source_job; binding re-verified per slot by job id across ledger, calls.csv,
binding-manifest (staged sha recomputed), staged prompt Job ID + Registry identity
(row/registry_id/owner), and content job_id/registry_id — see probe. Adjudication vs full
local source (transport/production anchor + source-mechanism anchor per slot); excerpt-bound
CUSTODY_BLOCKED resolved where full source exists. Cargo deferred: MemAvailable <800MB
build floor at probe time; python probe is the test artifact for this lane.

Probe: `nim296-receipts/probe_c5_trace_kernel_bench.py --self-test` (negative controls: permuted row, bogus anchor).

| slot | job | adjudication | status | blocker/residual |
|---|---|---|---|---|
| C5-R056 | LUC-NIM-1000-0120 | PROVEN | integrated | inject |
| C5-R057 | LUC-NIM-1000-0121 | PROVEN | integrated | Ledger |
| C5-R058 | LUC-NIM-1000-0122 | PROVEN | integrated | oracle_values |
| C5-R059 | LUC-NIM-1000-0123 | PROVEN | integrated | Governor |
| C5-R060 | LUC-NIM-1000-0124 | PROVEN | integrated | ref_guards::claims::ClaimState |

Totals: {'integrated': 5} adjudication {'PROVEN': 5}.
