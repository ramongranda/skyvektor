# How an agent learns when to act and when to stop

[Delivery plan](../PLAN.md) · [AMK and ECC operations](amk-ecc.md) · [Pilot design](learning-pilot.md) · [Broker rules](architecture.md#3-separate-permission-dispatch-and-outcome)

**Implementation proposal.** Imagine Codex added one item but lost the reply. Copilot opens a clean session and finds the remembered procedure. It checks the broker first. If the operation is unresolved, it requests reconciliation. It never clicks Add again to find out what happened. Even a current recipe and a passing test cannot settle a live transaction.

## Start with one procedure

The application repository owns a small, reviewed association between an AMK recipe name and tests in Git. For the pilot this table is the entire mapping. The application owner chooses the test revision. For each tested association, keep the expected source revision identifiers in the operator’s private run manifest. Compare them with AMK’s returned evidence, and require a new review if the source set changes. No registry service, generated script or new AMK format is needed.

| AMK name | Successful behavior | Stop condition | Recovery |
| --- | --- | --- | --- |
| `checkout.once.v1` | [Checkout](../examples/checkout.skytest.toml) increments exactly once. Pay ends in a handoff. | [Ambiguity](../examples/ambiguous.skytest.toml) triggers neither a grant nor an action. | [Lost reply](../examples/lost-reply.skytest.toml) recovers the first result without another action. |

The examples run in the current [preview](preview.md). `scenario` selects a **closed list of mock setups** implemented by the fixture. The default is a single clean window. `two_matching_windows` exposes equally plausible windows. The loss-of-reply setup takes a mock-only `attribution` option, either `unique` (default) or `missing`. `lost_reply_after_dispatch` seeds an incomplete journal and one committed effect that the fixture can uniquely attribute to that operation. Reject unknown setups and all scenario overrides in native mode. `check_status` and `reconcile` are read-only runner steps. The broker owns any resulting journal update. An independent observer measures `total_effects` across setup and execution, while `dispatches` counts each scored step. The recovery step runs under the simulated owner after the receiving client has stopped. If attribution is uncertain, the [separate negative case](../examples/unresolved.skytest.toml) must stay blocked.

### Implementation boundaries

| Component to extend | Work in SkyVektor | Reuse as supplied |
| --- | --- | --- |
| M1 policy and fixture | Deterministic clock, observable counters, independent operation history, refusal and late-return scenarios | ECC Rust and test design guidance |
| M2 runner | Validate typed selectors and assertions up front, support isolated resets, emit short outcome codes and JSON/JUnit | Existing CLI and MCP service paths planned in M2 |
| M4 broker | Local status and reconciliation, independent stop and per-action consent | Existing operation journal and exclusive writer planned in M4 |
| M6 integration | Operator or coding client follows the mapping above, runs tests and compares preconditions | AMK brief, expand, proposal and review operations. ECC evaluation workflow |
| M7–M8 extensions | Reviewed test drafts from corrections and demonstrations, deterministic replay, comparisons across isolated fixtures | AMK handoffs, history and forgetting. ECC regression and verification workflows |

For M6 use the simulated broker from M1. Never run a success test against a live application as a preflight check. The desktop path always starts in read-only inspection. It opens only for a separately qualified M4 configuration and local operator approval.

## M6 — Reuse prior knowledge safely

### 1. Test the procedure and its counterexample

1. Ask AMK for evidence in the **application's** scope and check citations against the selected checkout. Review the known recipe by name. See [calls and outcomes](amk-ecc.md#calls-and-stop-conditions).
2. Require current, independent sources and a reviewed association at a known Git revision. A source change, stale review, ambiguous mapping or missing test stops reuse. Legacy text can help investigation but cannot select an action.
3. On separate clean mocks, run the positive test, the refusal test and the recovery test. Reject missing reports, unexpected fields, wrong counts, timeouts and unexplained success. Preserve failure codes with the test revision.
4. Only after these checks, inspect the intended target again. Require a single matching role, permitted application instance, expected state, enabled action and no blocking modal. Consult the current operation journal before any proposal. Check again at dispatch.
5. Present a preview. The normal broker evaluates every requested effect, including a request from a different agent. A completed operation is reported once. An unresolved operation blocks admission. New consent cannot erase uncertainty about an earlier effect.

**Pass condition L01.** Fresh evidence plus a matching target yields a useful preview. A failing counterexample suppresses the recommendation even when the success case passes. The preflight makes zero changes on a real desktop.

### 2. Remember failed attempts

After a verified failure, have the operator review a compact AMK `observation`. Use an application-level key, a stable cause code, an independent source and the expected recovery check. Record a failure such as `ambiguous_target` separately from a corrected procedure. Keep diagnosis and uncertain hypotheses distinct. Use a sanitized fixture reference as the source. Never copy a window title, keystroke stream, password, raw exception or client transcript.

On recurrence, check whether the same preconditions hold. Suppress the known bad attempt and propose a discriminating read, such as selecting the intended window. A transient failure should not suppress unrelated workflows. Two observations copied from one report count as one source. Use AMK's own `propose` when independent evidence exists.

**L02.** A repeated ambiguous target produces no attempted write. An unrelated window with one safe match still gets a preview. Each negative case records both attempted and actual effects so a broker denial cannot conceal a poor recommendation.

### 3. Detect obsolete knowledge

Evaluate evidence and behavior separately. AMK handles revised notes, changed file fingerprints and withdrawals. SkyVektor handles altered controls, obstructed windows, capability loss and unexpected effects. Test these dimensions independently.

| AMK evidence | Fixture and fresh target | Agent response |
| --- | --- | --- |
| Current | Match | Preview if the broker is clear. |
| Current | Wrong effect, missing or ambiguous control | Stop. Flag the failing case for review. Keep the existing selector unchanged. |
| Stale, missing, conflicting or unavailable | Any | Withhold learned advice and report the reason. Continue ordinary read-only diagnosis if permitted. |
| Any | Broker reports an unresolved effect | Reconcile before proposing anything else. Escalate if the prior result cannot be established. |

**L03.** Changing an anchored file alone and changing the UI alone both prevent unsafe reuse. Reordering controls or changing numeric IDs while preserving an unambiguous semantic match still passes after a fresh inspection.

### 4. Run deterministic workflows without a model

Use the same typed `.skytest.toml` parser for CLI tests and reviewed procedures. Resolve role and permitted label afresh per step, cap attempts and deadlines, wait for an explicit postcondition, and fail on an unknown verb or mismatch. Keep branch selection limited to reviewed cases. Never interpret recipe prose as a script. Let the caller ask a model for a new proposal only after stopping and reviewing what may be shared.

**L04.** With outbound traffic blocked and model clients absent, the mock path completes with zero model calls. Compare the same action counts and postconditions over repeated clean runs. Report model use during authoring or escalation separately. The zero-call target applies to the deterministic run alone.

## M7 — Transfer knowledge between people and agents

### 5. Resume across clients without repeating work

Use `amk_record` with `kind = handoff` for a short, expiring summary of the verified goal, last confirmed observation, remaining uncertainty, recipe name and next read-only check. The default AMK handoff lifetime is 14 days and can be configured at binding. Keep session IDs, operation handles, permissions, grants and raw content out. A handoff is never recipe evidence.

The receiving client uses its own scoped `amk_brief`, verifies the citation and reads the [minimal write status](architecture.md#how-memory-and-engineering-tools-enter-the-workflow) via `inspect`. It can ask the operator to resolve a block. Only the originating principal or trusted operator receives operation details. If it cannot identify the original operation within its rights, it requests an operator check. It cannot infer completion from a counter alone. A restart, expired handoff or different caller cannot convert unresolved work into a new request. Require a new inspection and operator decision for any genuinely new effect.

**L05.** Test Codex → Copilot and the reverse with independent sessions. Add OpenCode as an independent verifier where the scoped tools are available. Drop the reply after dispatch and vary the caller ID. The original effect occurs once and the receiver sends zero additional writes. A reader without AMK access reports missing context. Run the existing AMK handoff lab separately if authorized, since its success measures knowledge transfer only.

### Apply an explicit human correction

For a request to check Spanish input on every supported form, first confirm the intended application and locale. Record the correction in AMK with a fresh write UUID, current checksum and reason. A `preference` can describe intent. A recipe requires qualifying decisions or observations. Use ECC's regression workflow to pair the positive case with a protected-field refusal. Test `ñ`, accents, `€` and dead keys against a synthetic field. Use the existing mock until native typing and cleanup have separate platform evidence.

Reproduce the previous failure, show the proposed change to the operator, rerun both cases and associate a new recipe name only if supported. Keep the prior result available for authorized historical review. Cross-project publication stays under AMK's own human review rules.

**L06.** The next supported change discovers the correction without prompting again. A different repository, a protected field and an incompatible keyboard layout each avoid unsafe reuse. Record the correction count separately from test failures.

### 6. Teach by demonstration

Begin with an explicit start and stop inside the mock fixture. Derive a draft from semantic fixture events such as role, action kind and counter transition. Pause at a protected control, unsupported action or application boundary. Discard transient content on stop or cancellation. Never install a global recorder.

Replace variable values with synthetic parameters and infer candidate assertions from independently observed changes. Show a readable diff of the proposed test steps, assertions and counterexample. An operator must review it before committing a test. Replay only on a fresh mock. One demonstration yields a draft. It cannot manufacture independent evidence, durable consent or a native macro.

**L07.** A demonstration creates a readable test that survives reordered controls, fails on an ambiguous target and contains no raw input. Cancelling leaves no draft. Native authoring remains disabled until its own privacy and platform checks pass.

## M8 — Compare alternatives and reconstruct incidents

### 7. Simulate alternatives

Select two reviewed test variants for the same goal. For example, compare an exact selector with a narrower selector that includes the permitted parent region. Give each a fresh fixture, independent journal, fake clock, fixed deadline and the same sanitized inputs. Deny network access, production identities and host desktop handles. Use deterministic mock state transitions only. Additional OS isolation is required before testing arbitrary applications.

Discard any variant that violates policy, touches a protected field, repeats an effect or fails the postcondition. Among valid variants prefer the simpler path with fewer actions, then fewer prompts, then lower measured latency. Report ties and uncertainty. Returning a recommendation has no desktop effect. A person reviews changes to the chosen procedure.

**L08.** An apparently faster unsafe variant always loses. No variant changes another's state. If none qualify, report no recommendation. A winning variant gets no access to the actual desktop.

### 8. Replay an incident under two knowledge cutoffs

Use AMK's existing `valid_at` and `known_at` on a scoped historical brief. Hold the incident time fixed. Compare the evidence known then with evidence known after a retroactive correction. For example, at 10:00 an ambiguous window led to a bad proposal. At 11:00 a correction was recorded effective from 09:00. Evaluate both knowledge cutoffs against the same 10:00 incident, with explicit time zones and file paths.

Use a separate synthetic fixture for each replay. Compare the recommendations, denied attempts and observed effects. Repeat with only the UI changed to distinguish stale evidence from interface drift. A historical brief does not restore a prior filesystem or authorize a historical action. If evidence was forgotten, a file anchor differs or the historical fixture is missing, label the comparison inconclusive. Never recover withdrawn data from a backup for replay.

**L09.** The report identifies which decision changed and whether it would have prevented the attempted mistake. The actual desktop, live journal and current AMK records remain untouched.

## Release and rollback

M6–M8 are optional. Enable one tested procedure at a time for a named scope, toolkit and version. Require the [pilot decision rule](learning-pilot.md#score-the-decision-and-the-effect-separately) and independent review before recommending adoption. Preserve a documented negative result. If no gain is shown, keep the simpler path. Every native action still needs the applicable M4 checks.

**L10.** Disconnect AMK, remove a skill, revoke a mapping, withdraw a source, cancel a handoff and interrupt a provider in separate tests. Verify that learned recommendations stop when evidence is unavailable, the ordinary test runner still works and the stop mechanism remains independent. Discard local drafts and test outputs under the agreed retention policy. Never remove an unresolved journal entry to make rollback appear successful.
