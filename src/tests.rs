use super::*;

fn setup() -> (Session, Request) {
    let mut s = Session::new(Profile::Supervised, true);
    let id = s.inspect()["snapshot_id"].clone();
    let r=serde_json::from_value(json!({"operation_id":"op","action":"invoke","target":{"snapshot_id":id,"control_id":12},"mode":"execute"})).unwrap();
    (s, r)
}

#[test]
fn filters_before_reading() {
    let (mut s, _) = setup();
    let view = s.inspect();
    assert_eq!(view["controls"].as_array().unwrap().len(), 2);
    assert!(!view.to_string().contains("protected-sentinel"));
    assert_eq!(s.fixture.protected_reads, 0);
    assert_eq!(
        Session::new(Profile::DryRun, false).inspect(),
        json!({"status":"denied"})
    );
}

#[test]
fn rejects_forged_authority_and_malformed_targets() {
    let valid = json!({"operation_id":"op","mode":"preview","action":"invoke","target":{"snapshot_id":"s","control_id":12}});
    for (key, value) in [
        ("approval_token", json!("fake")),
        ("agent", json!("operator")),
        ("mode", json!("supervised")),
        ("action", json!("click")),
        ("operation_id", json!("op\n")),
        ("target", json!(12)),
    ] {
        let mut bad = valid.clone();
        bad[key] = value;
        assert!(serde_json::from_value::<Request>(bad).is_err());
    }
    for id in [json!(0), json!(4294967296u64), json!("12")] {
        let mut bad = valid.clone();
        bad["target"]["control_id"] = id;
        assert!(serde_json::from_value::<Request>(bad).is_err());
    }
}
#[test]
fn refresh_stop_and_expiry_revoke_consent() {
    for expected in [StaleTarget, Stopped, ApprovalRequired] {
        let (mut s, r) = setup();
        s.approve_mock(&r);
        match expected {
            StaleTarget => {
                s.inspect();
            }
            Stopped => {
                s.stop();
            }
            _ => s.now = 1000,
        }
        assert_eq!(s.act(&r), expected);
        assert_eq!(s.fixture.dispatches, 0);
    }
}
#[test]
fn preview_and_profiles_are_non_mutating() {
    for profile in [Profile::DryRun, Profile::Readonly] {
        let (mut s, r) = setup();
        s.profile = profile;
        assert_eq!(s.act(&r), Denied);
        assert_eq!(s.act(&r), Denied);
        assert_eq!(s.fixture.dispatches, 0);
    }
}

#[test]
fn changing_an_operation_is_a_conflict() {
    let (mut s, mut r) = setup();
    s.approve_mock(&r);
    assert_eq!(s.act(&r), Verified);
    assert_eq!(s.act(&r), Duplicate);
    r.target.control_id = NonZeroU32::new(PAY).unwrap();
    assert_eq!(s.act(&r), Conflict);
    assert_eq!(s.fixture.dispatches, 1);
}

#[test]
fn audit_and_provider_faults_never_report_success() {
    for fault in [
        Fault::BeforeAudit,
        Fault::AfterAudit,
        Fault::WrongEffect,
        Fault::Stalled,
        Fault::LostReply,
    ] {
        let (mut s, mut r) = setup();
        s.fault = fault;
        s.approve_mock(&r);
        if fault == Fault::BeforeAudit {
            assert_eq!(s.act(&r), AuditFailed);
            assert_eq!(s.fixture.dispatches, 0);
            continue;
        }
        assert_eq!(s.act(&r), OutcomeUnknown);
        r.operation_id = "new".into();
        assert_eq!(s.act(&r), OutcomeUnknown);
        if fault == Fault::Stalled {
            assert_eq!(s.reconcile(), OutcomeUnknown);
            s.fixture.invoke("op");
        }
        let expected = if matches!(fault, Fault::Stalled | Fault::LostReply) {
            Verified
        } else {
            OutcomeUnknown
        };
        assert_eq!(s.reconcile(), expected);
        assert_eq!(s.fixture.dispatches, 1);
    }
}

#[test]
fn simultaneous_retries_have_one_effect() {
    use std::sync::{Arc, Barrier, Mutex};
    let (mut s, r) = setup();
    s.approve_mock(&r);
    let shared = Arc::new(Mutex::new(s));
    let barrier = Arc::new(Barrier::new(8));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let (s, b, r) = (shared.clone(), barrier.clone(), r.clone());
            std::thread::spawn(move || {
                b.wait();
                s.lock().unwrap().act(&r)
            })
        })
        .collect();
    let statuses: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(statuses.iter().filter(|v| **v == Verified).count(), 1);
    assert_eq!(shared.lock().unwrap().fixture.effects, 1);
}

#[test]
fn invalid_suites_and_failed_assertions_are_distinct() {
    let suite = include_str!("../examples/checkout.skytest.toml");
    for bad in [
        suite.replace("sandbox = \"mock\"", "sandbox = \"native\""),
        suite.replace("repeat_previous_request", "unknown"),
        suite.replace("allow_once", "always"),
        suite.split("[[step]]").next().unwrap().to_string(),
    ] {
        assert_eq!(suite::run(&bad).unwrap_err()["status"], "invalid_suite");
    }
    let failure = suite::run(&suite.replace("counter = 1", "counter = 2")).unwrap_err();
    assert_eq!(failure["status"], "failed");
    assert_eq!(failure["step"], 3);
}
