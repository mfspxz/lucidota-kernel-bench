//! nim296 rows 56-60 wire/production-E2E (night lane K): the
//! `graphapp-host` binary as composition root — argv `call` and
//! stdin-JSONL `serve` over one dispatch, equal stable receipt,
//! mutation, denial, SIGKILL restart over the durable receipt log.
//! Governed feature only (row 60 kernel export); empty otherwise.
#![cfg(feature = "governed")]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("graphapp-wire-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn call(log: &PathBuf, op: &str, input: &Value) -> (bool, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_graphapp-host"))
        .args([
            "call",
            "--op",
            op,
            "--input",
            &input.to_string(),
            "--receipt-log",
            &log.to_string_lossy(),
        ])
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!("call stdout not JSON: {}", String::from_utf8_lossy(&out.stdout))
    });
    (out.status.success(), v)
}

struct Serve {
    child: Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
}

fn serve(log: &PathBuf) -> Serve {
    let mut child = Command::new(env!("CARGO_BIN_EXE_graphapp-host"))
        .args(["serve", "--receipt-log", &log.to_string_lossy()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    let stdout = BufReader::new(child.stdout.take().unwrap());
    Serve { child, stdin, stdout }
}

impl Serve {
    fn request(&mut self, line: &str) -> Value {
        writeln!(self.stdin, "{line}").unwrap();
        self.stdin.flush().unwrap();
        let mut resp = String::new();
        self.stdout.read_line(&mut resp).unwrap();
        serde_json::from_str(&resp).unwrap_or_else(|_| panic!("serve resp not JSON: {resp}"))
    }
}

#[test]
fn rows56_60_two_transports_equal_receipt_mutation_denial_sigkill() {
    let dir = tmpdir("rows56-60");
    let log = dir.join("receipts.jsonl");

    // Row 56 engine.run: identical receipt on both transports.
    let engine_input = json!({"actors": 8, "ticks": 8, "inject_dst": 0, "value": 7});
    let (ok, argv_resp) = call(&log, "engine.run", &engine_input);
    assert!(ok && argv_resp["output"]["chain_verified"] == json!(true), "{argv_resp}");
    let mut srv = serve(&log);
    let stdin_resp =
        srv.request(&json!({"op": "engine.run", "input": engine_input}).to_string());
    assert_eq!(argv_resp["receipt_hash"], stdin_resp["receipt_hash"]);
    assert_eq!(argv_resp["output"], stdin_resp["output"]);

    // Malformed line rejected; serve keeps serving.
    assert_eq!(srv.request("not json")["verdict"], json!("Rejected"));

    // Mutation: different injection value, different receipt.
    let mutated = json!({"actors": 8, "ticks": 8, "inject_dst": 0, "value": 8});
    let (_, mut_resp) = call(&log, "engine.run", &mutated);
    assert_ne!(argv_resp["receipt_hash"], mut_resp["receipt_hash"]);

    // Denial: out-of-range destination is a receipted failure.
    let (ok, denied) = call(
        &log,
        "engine.run",
        &json!({"actors": 2, "ticks": 1, "inject_dst": 99, "value": 1}),
    );
    assert!(!ok && denied["ok"] == json!(false), "{denied}");

    // Row 57 classes.pagerank.
    let (ok, pr) = call(
        &log,
        "classes.pagerank",
        &json!({"nodes": 3, "edges": [[0, 1], [1, 0]], "ticks": 20}),
    );
    assert!(ok, "{pr}");
    assert_eq!(pr["output"]["out_degrees"], json!([1, 1, 0]));

    // Row 58 selfcorrect.run: cone-local, nothing outside recomputed.
    let (ok, sc) = call(&log, "selfcorrect.run", &json!({"seed": 42}));
    assert!(ok, "{sc}");
    assert_eq!(sc["output"]["outside_cone_recomputed"], json!(0));
    assert_ne!(sc["output"]["old_value"], sc["output"]["new_value"]);

    // Row 59 governor.merge: exactly one winner under contention.
    let (ok, gov) = call(&log, "governor.merge", &json!({"values": [10, 20]}));
    assert!(ok, "{gov}");
    assert_eq!(gov["output"]["accepts"], json!(1));
    assert_eq!(gov["output"]["decisions"], json!(2));

    // Row 60 governor.export: kernel chain verifies, winner promotable.
    let (ok, exp) = call(&log, "governor.export", &json!({"values": [10, 20]}));
    assert!(ok, "{exp}");
    assert_eq!(exp["output"]["verified"], json!(2));
    let states = exp["output"]["claim_states"].to_string();
    assert!(states.contains("Claim") && states.contains("Observation"), "{states}");

    // SIGKILL the server; durable receipt log verifies after restart.
    srv.child.kill().unwrap();
    srv.child.wait().unwrap();
    let (ok, receipts) = call(&log, "receipts.verify", &json!({}));
    assert!(ok && receipts["output"]["verified"] == json!(true), "{receipts}");
    // 8 logged dispatches: engine x3 (incl. denial), pagerank,
    // selfcorrect, governor.merge, governor.export, +1 stdin engine.
    assert_eq!(receipts["output"]["receipts"], json!(8), "{receipts}");

    let _ = std::fs::remove_dir_all(&dir);
}
