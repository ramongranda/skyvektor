//! Typed mock suite format. Validate the entire input before constructing a fixture.
use super::*;
use std::time::Instant;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    test: Meta,
    step: Vec<Step>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
    name: String,
    app: String,
    sandbox: String,
    profile: Profile,
    timeout_ms: u64,
    #[serde(default)]
    scenario: Scenario,
    attribution: Option<Attribution>,
}
#[derive(Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Scenario {
    #[default]
    Clean,
    TwoMatchingWindows,
    DuplicateButtons,
    BlockingModal,
    DisabledTarget,
    ReplacedTarget,
    Reordered,
    ChangedIds,
    StatusUpdate,
    FreshObservation,
    CancelledAfterDispatch,
    DelayedProvider,
    MissingFinalWrite,
    RestartAfterDispatch,
    LostReplyAfterDispatch,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Attribution {
    Unique,
    Missing,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selector {
    role: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Expect {
    status: Option<Status>,
    counter: Option<u32>,
    protected_value_reads: Option<u32>,
    dispatches: Option<u32>,
    approvals: Option<u32>,
    total_effects: Option<u32>,
    pending: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Layout {
    EsEs,
    Us,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Field {
    Comment,
    Password,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Step {
    CheckSpanishInput {
        layout: Layout,
        field: Field,
        expect: Expect,
    },
    Inspect {
        expect: Expect,
    },
    Invoke {
        mode: Mode,
        target: Selector,
        mock_consent: Option<String>,
        expect: Expect,
    },
    RepeatPreviousRequest {
        expect: Expect,
    },
    CheckStatus {
        expect: Expect,
    },
    Reconcile {
        expect: Expect,
    },
}

impl Step {
    fn expectation(&self) -> &Expect {
        match self {
            Self::CheckSpanishInput { expect, .. }
            | Self::Inspect { expect }
            | Self::Invoke { expect, .. }
            | Self::RepeatPreviousRequest { expect }
            | Self::CheckStatus { expect }
            | Self::Reconcile { expect } => expect,
        }
    }
}
impl Suite {
    fn valid(&self) -> bool {
        let m = &self.test;
        if m.app != "checkout_fixture"
            || m.sandbox != "mock"
            || m.name.trim().is_empty()
            || !(1..=60000).contains(&m.timeout_ms)
            || !(1..=256).contains(&self.step.len())
            || (m.attribution.is_some() && m.scenario != Scenario::LostReplyAfterDispatch)
        {
            return false;
        }
        for (i, s) in self.step.iter().enumerate() {
            if s.expectation().status.is_none()
                && !matches!(s,Step::Inspect{expect} if expect.counter.is_some() || expect.protected_value_reads.is_some())
            {
                return false;
            }
            match s {
                Step::Invoke {
                    mode,
                    target,
                    mock_consent,
                    ..
                } => {
                    if target.role != "button"
                        || !CONTROLS.iter().any(|(_, label)| *label == target.name)
                    {
                        return false;
                    }
                    if let Some(grant) = mock_consent
                        && (grant != "allow_once"
                            || *mode != Mode::Execute
                            || m.profile != Profile::Supervised
                            || target.name != "Add to cart")
                    {
                        return false;
                    }
                }
                Step::RepeatPreviousRequest { .. }
                    if i == 0 || !matches!(self.step[i - 1], Step::Invoke { .. }) =>
                {
                    return false;
                }
                _ => {}
            }
        }
        true
    }
}
fn request(snapshot_id: String, id: NonZeroU32, mode: Mode, i: usize) -> Request {
    Request {
        operation_id: format!("step_{i}"),
        mode,
        action: Action::Invoke,
        target: Target {
            snapshot_id,
            control_id: id,
        },
    }
}
fn setup(m: &Meta) -> Session {
    let mut s = Session::new(m.profile, true);
    s.fixture.ambiguous = m.scenario == Scenario::TwoMatchingWindows;
    use Scenario::*;
    match m.scenario {
        DuplicateButtons => s.fixture.duplicate = true,
        BlockingModal => s.fixture.ambiguous = true,
        DisabledTarget => s.fixture.blocked = true,
        ReplacedTarget => s.fixture.replaced = true,
        Reordered => s.fixture.reverse = true,
        ChangedIds => s.fixture.swapped_ids = true,
        StatusUpdate => s.fixture.status_update = true,
        FreshObservation => {
            s.inspect();
        }
        _ => (),
    }
    if matches!(
        m.scenario,
        LostReplyAfterDispatch
            | CancelledAfterDispatch
            | DelayedProvider
            | MissingFinalWrite
            | RestartAfterDispatch
    ) {
        // Seed an earlier operation, before this client starts observing.
        s.fault = match m.scenario {
            DelayedProvider => Fault::Stalled,
            MissingFinalWrite => Fault::AfterAudit,
            _ => Fault::LostReply,
        };
        s.dispatch("original");
        match m.scenario {
            RestartAfterDispatch => {
                let mut next = Session::new(m.profile, true);
                next.pending = s.pending;
                next.fixture = s.fixture;
                s = next;
            }
            CancelledAfterDispatch => s.invalidate(),
            _ => (),
        }
        s.fault = Fault::None;
        if matches!(m.attribution, Some(Attribution::Missing)) {
            s.fixture.last_effect = None;
        }
    }
    s
}

fn compose_spanish() -> Option<String> {
    // Local test string only. No desktop or clipboard access.
    let mut text = String::new();
    let mut acute = false;
    for key in "ñ ´a´e´i´o´u €".chars() {
        if key == '´' {
            acute = true;
            continue;
        }
        let next = if acute {
            acute = false;
            match key {
                'a' => 'á',
                'e' => 'é',
                'i' => 'í',
                'o' => 'ó',
                'u' => 'ú',
                _ => return None,
            }
        } else {
            key
        };
        text.push(next);
    }
    (!acute).then_some(text)
}

pub fn run(input: &str) -> Result<Value, Value> {
    let invalid = || json!({"status":"invalid_suite"});
    let suite: Suite = toml::from_str(input).map_err(|_| invalid())?;
    if !suite.valid() {
        return Err(invalid());
    }
    let start = Instant::now();
    let mut s = setup(&suite.test);
    let mut prev = None;
    let mut results = Vec::new();
    for (i, step) in suite.step.iter().enumerate() {
        // The delayed provider completes once, between the first status read and reconciliation.
        if i == 1 && suite.test.scenario == Scenario::DelayedProvider {
            s.fixture.invoke("original");
        }
        let before = s.fixture.dispatches;
        let grants = s.approvals;
        let status = match step {
            Step::CheckSpanishInput { layout, field, .. } => {
                if !matches!(layout, Layout::EsEs)
                    || !matches!(field, Field::Comment)
                    || s.pending.is_some()
                    || s.fixture.ambiguous
                    || s.profile != Profile::Supervised
                {
                    Denied
                } else {
                    if compose_spanish().as_deref() != Some("ñ áéíóú €") {
                        return Err(invalid());
                    }
                    Verified
                }
            }
            Step::Inspect { .. } => {
                s.inspect();
                if s.snapshot.is_some() {
                    Inspected
                } else {
                    AmbiguousTarget
                }
            }
            Step::Invoke {
                mode,
                target,
                mock_consent,
                ..
            } => {
                let view = s.inspect();
                if let Some(snapshot) = s.snapshot.clone() {
                    let controls = view["controls"].as_array().ok_or_else(invalid)?;
                    let mut matches = controls.iter().filter(|c| {
                        c["role"] == target.role && c["untrusted_ui_content"]["name"] == target.name
                    });
                    let id = matches
                        .next()
                        .and_then(|c| serde_json::from_value(c["control_id"].clone()).ok())
                        .ok_or_else(invalid)?;
                    if matches.next().is_some() {
                        AmbiguousTarget
                    } else {
                        let req = request(snapshot, id, *mode, i);
                        if mock_consent.is_some() {
                            s.approve_mock(&req)
                        }
                        let result = s.act(&req);
                        prev = Some(req);
                        result
                    }
                } else {
                    AmbiguousTarget
                }
            }
            Step::RepeatPreviousRequest { .. } => s.act(prev.as_ref().ok_or_else(invalid)?),
            Step::CheckStatus { .. } => {
                if s.pending.is_some() {
                    OutcomeUnknown
                } else {
                    Ready
                }
            }
            Step::Reconcile { .. } => s.reconcile(),
        };
        let e = step.expectation();
        let calls = s.fixture.dispatches - before;
        let report = json!({"status":status,"counter":s.fixture.counter,"dispatches":calls});
        if start.elapsed().as_millis() >= u128::from(suite.test.timeout_ms) {
            return Err(json!({"status":"timeout","step":i+1,"completed":results}));
        }
        if e.status.unwrap_or(Inspected) != status
            || [
                (e.counter, s.fixture.counter),
                (e.protected_value_reads, s.fixture.protected_reads),
                (e.dispatches, calls),
                (e.approvals, s.approvals - grants),
                (e.total_effects, s.fixture.effects),
                (e.pending, u32::from(s.pending.is_some())),
            ]
            .iter()
            .any(|(expected, actual)| expected.is_some_and(|v| v != *actual))
        {
            return Err(
                json!({"status":"failed","step":i+1,"observed":report,"completed":results}),
            );
        }
        results.push(report);
    }
    Ok(json!({"status":"passed","steps":results}))
}
