//! Offline checkout simulator. No native desktop adapter is linked.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::num::NonZeroU32;

pub mod suite;

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Readonly,
    DryRun,
    Supervised,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Preview,
    Execute,
}

#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Invoke,
}

fn identifier<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    if (1..=64).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        Ok(s)
    } else {
        Err(serde::de::Error::custom("invalid identifier"))
    }
}

#[derive(Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    #[serde(deserialize_with = "identifier")]
    snapshot_id: String,
    control_id: NonZeroU32,
}

#[derive(Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(deserialize_with = "identifier")]
    operation_id: String,
    mode: Mode,
    action: Action,
    target: Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Preview,
    Verified,
    Duplicate,
    Conflict,
    Denied,
    Stopped,
    StaleTarget,
    AmbiguousTarget,
    ApprovalRequired,
    OutcomeUnknown,
    AuditFailed,
    Inspected,
    Ready,
}
use Status::*;

const ADD: u32 = 12;
const PAY: u32 = 13;
const CONTROLS: [(u32, &str); 2] = [(ADD, "Add to cart"), (PAY, "Pay")];

#[derive(Default)]
struct Fixture {
    counter: u32,
    dispatches: u32,
    effects: u32,
    last_effect: Option<String>,
    protected_reads: u32,
    ambiguous: bool,
    swapped_ids: bool,
    reverse: bool,
    duplicate: bool,
    blocked: bool,
    replaced: bool,
    status_update: bool,
}

impl Fixture {
    fn controls(&mut self) -> Vec<Value> {
        // Classification must precede all content getters.
        let mut controls = Vec::new();
        for id in [ADD, PAY, 14, 15] {
            if !matches!(id, ADD | PAY) {
                continue;
            }
            let name = self.label(id);
            controls.push(
                json!({"control_id":id,"role":"button","untrusted_ui_content":{"name":name}}),
            );
        }
        if self.swapped_ids {
            controls[0]["control_id"] = json!(PAY);
            controls[1]["control_id"] = json!(ADD);
        }
        if self.reverse {
            controls.reverse();
        }
        if self.duplicate {
            controls.push(json!({"control_id":16,"role":"button","untrusted_ui_content":{"name":"Add to cart"}}));
        }
        if self.status_update {
            controls.push(
                json!({"control_id":17,"role":"status","untrusted_ui_content":{"name":"Ready"}}),
            );
        }
        controls
    }
    fn label(&mut self, id: u32) -> &'static str {
        match id {
            ADD => CONTROLS[0].1,
            PAY => CONTROLS[1].1,
            _ => {
                self.protected_reads += 1;
                "protected-sentinel"
            }
        }
    }
    fn invoke(&mut self, operation: &str) {
        self.dispatches += 1;
        self.counter += 1;
        self.effects += 1;
        self.last_effect = Some(operation.to_owned());
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Fault {
    #[default]
    None,
    BeforeAudit,
    AfterAudit,
    LostReply,
    Stalled,
    WrongEffect,
}

struct Pending {
    id: String,
    expected: u32,
}

/// One exclusive writer per simulated session. Approval is only available to mock suites.
pub struct Session {
    profile: Profile,
    allowed: bool,
    stopped: bool,
    snapshot: Option<String>,
    grant: Option<(Request, u64)>,
    approvals: u32,
    now: u64,
    fixture: Fixture,
    journal: HashMap<String, (Request, Status)>,
    pending: Option<Pending>,
    fault: Fault,
}
impl Session {
    pub fn new(profile: Profile, allow_fixture: bool) -> Self {
        Self {
            profile,
            allowed: allow_fixture,
            stopped: false,
            snapshot: None,
            grant: None,
            approvals: 0,
            now: 0,
            fixture: Fixture::default(),
            journal: HashMap::new(),
            pending: None,
            fault: Fault::None,
        }
    }
    fn invalidate(&mut self) {
        self.snapshot = None;
        self.grant = None;
    }
    pub fn stop(&mut self) -> Status {
        self.stopped = true;
        self.invalidate();
        Stopped
    }
    pub fn inspect(&mut self) -> Value {
        self.invalidate();
        if !self.allowed {
            return json!({"status":Denied});
        }
        if self.stopped {
            return json!({"status":Stopped});
        }
        if self.fixture.ambiguous {
            return json!({"status":AmbiguousTarget});
        }
        self.snapshot = Some(uuid::Uuid::new_v4().simple().to_string());
        json!({"status":Inspected,"snapshot_id":self.snapshot,"controls":self.fixture.controls(),"counter":self.fixture.counter,"write_status":if self.pending.is_some(){"unresolved"}else{"clear"}})
    }
    fn is_add(&self, r: &Request) -> bool {
        r.target.control_id.get() == if self.fixture.swapped_ids { PAY } else { ADD }
    }
    fn approve_mock(&mut self, r: &Request) {
        if self.profile == Profile::Supervised
            && r.mode == Mode::Execute
            && self.is_add(r)
            && !self.fixture.blocked
            && !self.fixture.replaced
            && self.snapshot.as_ref() == Some(&r.target.snapshot_id)
            && self.pending.is_none()
        {
            self.grant = Some((r.clone(), self.now + 1000));
            self.approvals += 1;
        }
    }
    pub fn act(&mut self, r: &Request) -> Status {
        if self.stopped {
            return Stopped;
        }
        if !self.allowed || self.profile == Profile::Readonly {
            return Denied;
        }
        if let Some((prior, result)) = self.journal.get(&r.operation_id) {
            return if prior != r {
                Conflict
            } else if *result == Verified {
                Duplicate
            } else {
                *result
            };
        }
        if self.pending.is_some() {
            return OutcomeUnknown;
        }
        if self.fixture.ambiguous {
            return AmbiguousTarget;
        }
        if self.snapshot.as_ref() != Some(&r.target.snapshot_id) {
            return StaleTarget;
        }
        if self.fixture.replaced {
            self.invalidate();
            return StaleTarget;
        }
        if self.fixture.blocked {
            return Denied;
        }
        if !matches!(r.target.control_id.get(), ADD | PAY) {
            return Denied;
        }
        if self.journal.len() >= 1024 {
            return Denied;
        }
        let result = if r.mode == Mode::Preview {
            Preview
        } else if self.profile != Profile::Supervised {
            Denied
        } else if !self.is_add(r)
            || !self
                .grant
                .take()
                .is_some_and(|(req, expiry)| req == *r && self.now < expiry)
        {
            ApprovalRequired
        } else {
            self.dispatch(&r.operation_id)
        };
        self.journal
            .insert(r.operation_id.clone(), (r.clone(), result));
        result
    }
    fn dispatch(&mut self, operation: &str) -> Status {
        self.invalidate();
        if self.fault == Fault::BeforeAudit {
            return AuditFailed;
        }
        let expected = self.fixture.counter + 1;
        self.pending = Some(Pending {
            id: operation.to_owned(),
            expected,
        });
        if self.fault == Fault::Stalled {
            return OutcomeUnknown;
        }
        self.fixture.invoke(operation);
        if self.fault == Fault::WrongEffect {
            self.fixture.counter -= 1;
        }
        if matches!(self.fault, Fault::AfterAudit | Fault::LostReply) {
            return OutcomeUnknown;
        }
        self.reconcile()
    }
    fn reconcile(&mut self) -> Status {
        let Some(intent) = &self.pending else {
            return Ready;
        };
        if self.fault == Fault::AfterAudit
            || self.fixture.counter != intent.expected
            || self.fixture.last_effect.as_ref() != Some(&intent.id)
        {
            return OutcomeUnknown;
        }
        if let Some((_, status)) = self.journal.get_mut(&intent.id) {
            *status = Verified;
        }
        self.pending = None;
        Verified
    }
}

#[cfg(test)]
mod tests;
