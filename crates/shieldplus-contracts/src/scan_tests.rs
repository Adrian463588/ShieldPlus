use crate::scan::{EngineOutcome, ScanVerdict, aggregate_verdict};

#[test]
fn detection_wins_even_when_other_engine_is_unavailable() {
    assert_eq!(
        aggregate_verdict(EngineOutcome::Detected, EngineOutcome::Unavailable, 0, 0),
        ScanVerdict::Detected
    );
}

#[test]
fn clean_requires_both_engines_and_complete_coverage() {
    assert_eq!(
        aggregate_verdict(EngineOutcome::Clean, EngineOutcome::Clean, 0, 0),
        ScanVerdict::Clean
    );
    assert_eq!(
        aggregate_verdict(EngineOutcome::Clean, EngineOutcome::Unavailable, 0, 0),
        ScanVerdict::Unknown
    );
    assert_eq!(
        aggregate_verdict(EngineOutcome::Stale, EngineOutcome::Clean, 0, 0),
        ScanVerdict::Unknown
    );
    assert_eq!(
        aggregate_verdict(EngineOutcome::Clean, EngineOutcome::Clean, 1, 0),
        ScanVerdict::Unknown
    );
    assert_eq!(
        aggregate_verdict(EngineOutcome::Clean, EngineOutcome::Clean, 0, 1),
        ScanVerdict::Unknown
    );
}
