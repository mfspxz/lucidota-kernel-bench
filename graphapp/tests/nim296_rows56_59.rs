//! nim296 rows 56-59 integration: public-API e2e per row (engine, classes,
//! self-correction, governor). Adjudication was UNKNOWN (tests unexecuted
//! under RAM gate); these pin consumer-shaped behavior, adversarial where
//! the row angle demands it.
use graphapp::classes::{Counter, CounterState, PageRank, Ping};
use graphapp::merge::{
    Governor, GovernorPolicy, GraphSnapshot, MergeKind, MergeProposal, NodeSnapshot,
    PropositionContext, ProposalPayload, Verdict, HOST_PROPOSER,
};
use graphapp::selfcorrect::run_correction_scenario;
use graphapp::{verify_chain, Engine, ParallelBackend, SequentialBackend};
use std::collections::BTreeSet;

fn counter_journal_hashes<B: graphapp::Backend>(backend: B) -> Vec<[u8; 32]> {
    let n = 8u32;
    let mut eng = Engine::<_, _, 8>::new(Counter { n }, backend, n, |_| CounterState::default());
    assert!(eng.inject(0, Ping(7)));
    eng.run(8);
    assert!(eng.states().iter().all(|s| s.count == 1));
    eng.journal().iter().map(|r| r.digest).collect()
}

#[test]
fn row56_engine_deterministic_across_backends_and_journal_verifies() {
    let seq = counter_journal_hashes(SequentialBackend);
    let par = counter_journal_hashes(ParallelBackend::new(4));
    assert_eq!(seq, par, "backend scheduling must not change journal hashes");
    // Adversarial: tampered journal record breaks chain verification.
    let n = 8u32;
    let mut eng = Engine::<_, _, 8>::new(Counter { n }, SequentialBackend, n, |_| {
        CounterState::default()
    });
    assert!(eng.inject(0, Ping(7)));
    eng.run(4);
    let mut journal = eng.journal().to_vec();
    assert!(verify_chain(&journal).is_ok());
    journal[2].processed += 1;
    assert!(verify_chain(&journal).is_err(), "tamper must be detected");
}

#[test]
fn row57_classes_pagerank_structure() {
    // Two-node mutual link + one dangling node.
    let pr = PageRank::from_edges(3, &[(0, 1), (1, 0)], 0.85);
    assert_eq!(pr.num_edges(), 2);
    assert_eq!(pr.out_degree(0), 1);
    assert_eq!(pr.out_degree(2), 0, "dangling node has no out-edges");
    assert_eq!(pr.out_neighbours(0), &[1]);
}

#[test]
fn row58_selfcorrection_is_local_to_cone() {
    let report = run_correction_scenario(SequentialBackend, 42);
    assert_ne!(report.old_value, report.new_value);
    assert_eq!(report.outside_cone_recomputed, 0, "locality: no recompute outside cone");
    assert_eq!(report.dropped, 0);
    assert!(report.recomputed_nodes <= report.cone_conclusions);
    assert_eq!(report.build_recompute_events, report.total_conclusions as u64);
}

#[test]
fn row59_governor_contention_one_accept_one_rebase() {
    let snap = GraphSnapshot {
        nodes: vec![
            NodeSnapshot { value: 0, version: 0, deps: vec![] },
            NodeSnapshot { value: 0, version: 0, deps: vec![] },
        ],
    };
    let correct = |value: i64| {
        MergeProposal::new(
            HOST_PROPOSER,
            MergeKind::CorrectEvidence,
            0,
            PropositionContext::default(),
            ProposalPayload::SetValue { new_value: value },
            0,
            None,
            Vec::new(),
            Vec::new(),
        )
    };
    let mut gov = Governor::new(GovernorPolicy::default());
    gov.submit(1, correct(10));
    gov.submit(1, correct(20));
    gov.select(1, &snap, &BTreeSet::new());
    let decisions = gov.journal().decisions();
    assert_eq!(decisions.len(), 2);
    let accepts = decisions.iter().filter(|d| matches!(d.verdict, Verdict::Accept)).count();
    let rebases = decisions
        .iter()
        .filter(|d| matches!(d.verdict, Verdict::NeedsRebase { .. }))
        .count();
    assert_eq!((accepts, rebases), (1, 1), "exactly one winner under contention");
}
