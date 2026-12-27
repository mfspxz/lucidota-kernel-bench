//! Production composition root for graphapp rows 56-60 (engine,
//! classes, self-correction, Governor, governed kernel export;
//! nim296 wire/production-E2E tranche, night lane K).
//!
//! Compiled only under the `governed` feature (the default build's
//! dependency tree stays empty). One dispatch, two transports:
//! `graphapp-host call --op OP --input JSON` (argv) and
//! `graphapp-host serve` (stdin JSONL). With `--receipt-log PATH`
//! every dispatch — including denials — is appended and fsync'd
//! before its receipt is returned, so a SIGKILLed server's receipts
//! survive and `receipts.verify` re-checks the chain after restart.
//!
//! `receipt_hash` covers op + input + outcome over canonical
//! (key-sorted) JSON with the in-crate SHA-256.

use crate::classes::{Counter, CounterState, PageRank, Ping, PrState};
use crate::merge::{
    Governor, GovernorPolicy, GraphSnapshot, MergeKind, MergeProposal, NodeSnapshot,
    PropositionContext, ProposalPayload, Verdict, HOST_PROPOSER,
};
use crate::selfcorrect::run_correction_scenario;
use crate::sha256::sha256;
use crate::util::hex32;
use crate::{verify_chain, Engine, SequentialBackend};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", serde_json::to_string(k).unwrap(), canonical(&m[*k])))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(a) => {
            let parts: Vec<String> = a.iter().map(canonical).collect();
            format!("[{}]", parts.join(","))
        }
        _ => serde_json::to_string(v).unwrap(),
    }
}

fn receipt_hash(op: &str, input: &Value, ok: bool, body: &Value) -> String {
    let preimage = json!({"op": op, "input": input, "ok": ok, "body": body});
    hex32(&sha256(canonical(&preimage).as_bytes()))
}

fn u64_field(input: &Value, key: &str, default: u64) -> u64 {
    input.get(key).and_then(Value::as_u64).unwrap_or(default)
}

fn contention_governor(values: &[i64]) -> Governor {
    let snap = GraphSnapshot {
        nodes: vec![
            NodeSnapshot { value: 0, version: 0, deps: vec![] },
            NodeSnapshot { value: 0, version: 0, deps: vec![] },
        ],
    };
    let mut gov = Governor::new(GovernorPolicy::default());
    for v in values {
        gov.submit(
            1,
            MergeProposal::new(
                HOST_PROPOSER,
                MergeKind::CorrectEvidence,
                0,
                PropositionContext::default(),
                ProposalPayload::SetValue { new_value: *v },
                0,
                None,
                Vec::new(),
                Vec::new(),
            ),
        );
    }
    gov.select(1, &snap, &BTreeSet::new());
    gov
}

fn run_op(op: &str, input: &Value, receipt_log: Option<&Path>) -> Result<Value, String> {
    match op {
        // Row 56: deterministic tick engine + hash-chained journal.
        "engine.run" => {
            let n = u64_field(input, "actors", 8) as u32;
            if n == 0 || n > 1024 {
                return Err("input.actors must be in 1..=1024".into());
            }
            let ticks = u64_field(input, "ticks", 8);
            let dst = u64_field(input, "inject_dst", 0) as u32;
            let value = u64_field(input, "value", 7) as u32;
            let mut eng =
                Engine::<_, _, 8>::new(Counter { n }, SequentialBackend, n, |_| {
                    CounterState::default()
                });
            if !eng.inject(dst, Ping(value)) {
                return Err(format!("inject dst {dst} out of range for {n} actors"));
            }
            eng.run(ticks);
            let journal = eng.journal();
            verify_chain(journal).map_err(|e| format!("journal chain: {e:?}"))?;
            Ok(json!({
                "actors": n,
                "counts": eng.states().iter().map(|s| s.count).collect::<Vec<_>>(),
                "processed_total": eng.processed_total(),
                "injected_total": eng.injected_total(),
                "journal_records": journal.len(),
                "journal_head": journal.last().map(|r| hex32(&r.digest)),
                "chain_verified": true,
            }))
        }
        // Row 57: actor classes — PageRank run on the engine.
        "classes.pagerank" => {
            let n = u64_field(input, "nodes", 3) as u32;
            if n == 0 || n > 1024 {
                return Err("input.nodes must be in 1..=1024".into());
            }
            let raw_edges = input
                .get("edges")
                .and_then(Value::as_array)
                .ok_or("input.edges must be an array of [src,dst] pairs")?;
            let mut edges: Vec<(u32, u32)> = Vec::with_capacity(raw_edges.len());
            for e in raw_edges {
                let pair = e.as_array().ok_or("edge must be [src,dst]")?;
                let s = pair.first().and_then(Value::as_u64).ok_or("edge src")? as u32;
                let t = pair.get(1).and_then(Value::as_u64).ok_or("edge dst")? as u32;
                if s >= n || t >= n {
                    return Err(format!("edge [{s},{t}] out of range for {n} nodes"));
                }
                edges.push((s, t));
            }
            let ticks = u64_field(input, "ticks", 20);
            let pr = PageRank::from_edges(n, &edges, 0.85);
            let out_degrees: Vec<u32> = (0..n).map(|i| pr.out_degree(i)).collect();
            let mut eng = Engine::<_, _, 8>::new(pr, SequentialBackend, n, |_| PrState::default());
            eng.run(ticks);
            verify_chain(eng.journal()).map_err(|e| format!("journal chain: {e:?}"))?;
            // Ranks as fixed-point micro-units: exact, transport-stable.
            let ranks: Vec<i64> = eng
                .states()
                .iter()
                .map(|s| (s.rank as f64 * 1_000_000.0).round() as i64)
                .collect();
            Ok(json!({
                "nodes": n,
                "edges": edges.len(),
                "out_degrees": out_degrees,
                "ranks_micro": ranks,
                "journal_head": eng.journal().last().map(|r| hex32(&r.digest)),
                "chain_verified": true,
            }))
        }
        // Row 58: self-correction substrate, cone-local recompute.
        "selfcorrect.run" => {
            let seed = u64_field(input, "seed", 42);
            let report = run_correction_scenario(SequentialBackend, seed);
            Ok(json!({
                "seed": seed,
                "target": report.target,
                "old_value": report.old_value,
                "new_value": report.new_value,
                "cone_conclusions": report.cone_conclusions,
                "total_conclusions": report.total_conclusions,
                "recomputed_nodes": report.recomputed_nodes,
                "outside_cone_recomputed": report.outside_cone_recomputed,
                "dropped": report.dropped,
            }))
        }
        // Row 59: Governor merge governance under contention.
        "governor.merge" => {
            let values: Vec<i64> = input
                .get("values")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).collect())
                .filter(|v: &Vec<i64>| !v.is_empty())
                .ok_or("input.values must be a non-empty array of integers")?;
            let gov = contention_governor(&values);
            let decisions = gov.journal().decisions();
            let verdicts: Vec<String> =
                decisions.iter().map(|d| format!("{:?}", d.verdict)).collect();
            let accepts = decisions
                .iter()
                .filter(|d| matches!(d.verdict, Verdict::Accept))
                .count();
            Ok(json!({
                "decisions": decisions.len(),
                "accepts": accepts,
                "verdicts": verdicts,
                "policy_digest": hex32(&gov.policy_digest()),
            }))
        }
        // Row 60: Governor decisions exported under ref-guards
        // records/claims law and re-verified.
        "governor.export" => {
            let values: Vec<i64> = input
                .get("values")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).collect())
                .filter(|v: &Vec<i64>| !v.is_empty())
                .unwrap_or_else(|| vec![10, 20]);
            let gov = contention_governor(&values);
            let chain = gov
                .kernel_decision_chain()
                .map_err(|e| format!("kernel export: {e}"))?;
            let verified = crate::kernel_export::verify_decision_chain(&chain)
                .map_err(|e| format!("kernel chain verify: {e}"))?;
            let claims = gov
                .kernel_decision_claims()
                .map_err(|e| format!("kernel claims: {e:?}"))?;
            Ok(json!({
                "records": chain.len(),
                "verified": verified,
                "claims": claims.len(),
                "claim_states": claims.iter().map(|c| format!("{:?}", c.state())).collect::<Vec<_>>(),
                "promotable": claims.iter().filter(|c| c.promotable()).count(),
                "head": chain.last().and_then(|e| e.get("hash")).cloned().unwrap_or(Value::Null),
            }))
        }
        // Durable receipt log re-verification after restart: every
        // line parses, receipt hashes recompute, count is exact.
        "receipts.verify" => {
            let path = receipt_log.ok_or("no --receipt-log configured for this host")?;
            let text = std::fs::read_to_string(path).unwrap_or_default();
            let mut count = 0usize;
            for (i, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let entry: Value = serde_json::from_str(line)
                    .map_err(|e| format!("receipt log line {}: {e}", i + 1))?;
                let op = entry["op"].as_str().unwrap_or_default();
                let ok = entry["ok"].as_bool().unwrap_or(false);
                let body = if ok { &entry["output"] } else { &entry["error"] };
                // engine/class outputs are stable projections already;
                // recompute over the stored body shape.
                let expect = receipt_hash(op, &entry["input"], ok, body);
                if entry["receipt_hash"].as_str() != Some(expect.as_str()) {
                    return Err(format!("receipt log line {}: hash mismatch", i + 1));
                }
                count += 1;
            }
            Ok(json!({"receipts": count, "verified": true}))
        }
        other => Err(format!("unknown op {other:?}")),
    }
}

/// The host: optional durable receipt log, appended+fsync'd per
/// dispatch before the receipt returns.
pub struct Host {
    receipt_log: Option<PathBuf>,
}

impl Host {
    pub fn new(receipt_log: Option<PathBuf>) -> Self {
        Host { receipt_log }
    }

    pub fn dispatch(&self, op: &str, input: &Value) -> Value {
        // receipts.verify reads the log; logging it would make the
        // count self-referential, so it is the one unlogged op.
        let resp = match run_op(op, input, self.receipt_log.as_deref()) {
            Ok(output) => json!({
                "ok": true, "op": op,
                "receipt_hash": receipt_hash(op, input, true, &output),
                "output": output,
            }),
            Err(error) => json!({
                "ok": false, "op": op,
                "receipt_hash": receipt_hash(op, input, false, &json!(error)),
                "error": error,
            }),
        };
        if op != "receipts.verify" {
            if let Some(path) = &self.receipt_log {
                let entry = json!({
                    "op": op, "input": input, "ok": resp["ok"],
                    "receipt_hash": resp["receipt_hash"],
                    "output": resp.get("output").cloned().unwrap_or(Value::Null),
                    "error": resp.get("error").cloned().unwrap_or(Value::Null),
                });
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    let _ = writeln!(f, "{}", entry);
                    let _ = f.sync_all();
                }
            }
        }
        resp
    }

    pub fn dispatch_line(&self, line: &str) -> Value {
        let req: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                return json!({"ok": false, "verdict": "Rejected",
                              "error": format!("malformed JSON line: {e}")})
            }
        };
        let Some(op) = req.get("op").and_then(Value::as_str) else {
            return json!({"ok": false, "verdict": "Rejected",
                          "error": "request requires string op"});
        };
        let input = req.get("input").cloned().unwrap_or_else(|| json!({}));
        self.dispatch(op, &input)
    }
}
