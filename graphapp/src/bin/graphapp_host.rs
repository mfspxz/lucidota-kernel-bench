//! `graphapp-host` — production composition root for graphapp
//! (nim296 rows 56-60, night lane K). Requires the `governed`
//! feature (row 60 kernel export).
//!
//! ```text
//! graphapp-host call --op engine.run --input '{"actors":8}' [--receipt-log PATH]
//! graphapp-host serve [--receipt-log PATH]   # stdin JSONL -> stdout JSONL
//! ```
//!
//! Every response is one JSON receipt envelope on stdout. `call`
//! exits 1 on a denied/failed verdict (receipt still printed), 2 on
//! usage errors. `serve` never dies on a malformed line.

use graphapp::command::Host;
use serde_json::Value;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!(
        "usage:\n  graphapp-host call --op OP --input JSON [--receipt-log PATH]\n  \
         graphapp-host serve [--receipt-log PATH]"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        return usage();
    }
    let cmd = argv.remove(0);
    let mut op: Option<String> = None;
    let mut input: Option<String> = None;
    let mut receipt_log: Option<PathBuf> = None;
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--op" if i + 1 < argv.len() => {
                op = Some(argv[i + 1].clone());
                i += 2;
            }
            "--input" if i + 1 < argv.len() => {
                input = Some(argv[i + 1].clone());
                i += 2;
            }
            "--receipt-log" if i + 1 < argv.len() => {
                receipt_log = Some(PathBuf::from(&argv[i + 1]));
                i += 2;
            }
            _ => return usage(),
        }
    }
    let host = Host::new(receipt_log);
    match cmd.as_str() {
        "call" => {
            let (Some(op), Some(input)) = (op, input) else {
                return usage();
            };
            let input: Value = match serde_json::from_str(&input) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("graphapp-host call: --input is not JSON: {e}");
                    return ExitCode::from(2);
                }
            };
            let resp = host.dispatch(&op, &input);
            println!("{}", serde_json::to_string(&resp).expect("response serializes"));
            if resp["ok"] == serde_json::json!(true) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "serve" => {
            let stdin = std::io::stdin();
            let mut out = std::io::stdout().lock();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() {
                    continue;
                }
                let resp = host.dispatch_line(&line);
                let _ = writeln!(out, "{}", serde_json::to_string(&resp).expect("serializes"));
                let _ = out.flush();
            }
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
