# SkyVektor development plan

**Revision 4 · 31 December 2026 · Implementation plan**

The first useful release should let a developer test an offline desktop workflow from a terminal or a coding agent, see exactly what was allowed and reproduce a failure without uploading a screenshot. The first native action is a single, reversible operation on a dedicated test application. Beyond the deterministic v1 baseline (M0–M5), milestones **M9–M12** expand SkyVektor into a **hybrid deterministic-first, full vision and multi-device control engine** for AI agents while preserving the single user-session broker, pre-capture secret masking and `<200 ms` independent stop.

[Review and evidence](docs/review.md) · [Design decisions](docs/architecture.md) · [Acceptance matrix](docs/acceptance.md) · [Work items](https://github.com/ramongranda/skyvektor/issues)

## How the three projects work together

The [agent skills](docs/skills.md) route tasks across SkyVektor, AMK and ECC. Discovery tests cover installed names. Behavioral checks must separately establish that an agent selected the right workflow and respected its permissions.

**Use the existing [Agent Memory Kit](https://github.com/ramongranda/agent-memory-kit) and [ECC](https://github.com/affaan-m/ECC) installations.** AMK supplies scoped evidence and reviews recipes. ECC supplies engineering and evaluation workflows to the coding client. SkyVektor checks actual application behavior and retains exclusive control of desktop effects. The initial integration is an agent following the existing CLI or MCP interfaces and a reviewed test mapping. It requires no fork, replacement memory service or new upstream API.

Start with [the client guide](docs/amk-ecc.md) and [repository instructions](AGENTS.md). Use [the detailed learning design](docs/learning.md) for implementation and [the comparison protocol](docs/learning-pilot.md) to decide what to ship.

| Capability | First deliverable | Acceptance |
| --- | --- | --- |
| Verifiable procedures | Associate an AMK recipe with one passing case, one refusal and one recovery check. | M6 · L01 |
| Learning from failures | Suppress a known bad attempt only when its original conditions recur. | M6 · L02 |
| Detecting obsolete advice | Test a change to the evidence and a change to the interface separately. | M6 · L03 |
| Model-free automation | Run a reviewed, deterministic suite offline and count model calls. | M6 · L04 |
| Cross-agent handoff | Recover an interrupted operation from another client without repeating it. | M7 · L05 |
| Learning from a demonstration | Turn an explicit demonstration into a reviewed pair of tests. Human corrections also become regressions. | M7 · L06–L07 |
| Comparing alternatives | Compare two isolated solutions for safety, correctness and cost. | M8 · L08 |
| Historical reconstruction | Replay one incident using what was known then and what was learned later. | M8 · L09 |

L10 covers withdrawal and rollback across all eight capabilities. The [developer preview](docs/preview.md) implements mock CLI and MCP, JSON and JUnit results, isolated native probes, local approval, stop and pending-state checks. The optional AMK and ECC labs exercise review, withdrawal, historical recall and replay. The remaining milestone criteria below are release gates. Virtual displays and programmed decisions cannot establish desktop support or agent performance.

## Release boundaries

| Deliverable | What it demonstrates | Required milestones |
| --- | --- | --- |
| Developer preview | A deterministic checkout test passes over CLI and MCP using a simulated desktop, including denial and replay cases. | M0–M2 |
| Native preview | A separate native suite reproduces the same observations on one named desktop and toolkit with local approval, independent stop and verified effects. | M3 and M4 for that configuration |
| v1 candidate | Evidence covers Windows UI Automation and Linux AT-SPI on real desktops, with published limits for each client and display server. | M3–M5, including an independently verified Windows row and Linux row |

M0–M5 deliver the standalone product. M6–M8 are an optional learning track that can start after M2. A successful mock experiment cannot enable native writes. Native reuse requires M4 evidence for the specific environment, the local profile and fresh approval. A supported release also needs M5.

A platform row covers only the capabilities that passed there. Windows 10 and 11, Wayland on GNOME and KDE, and X11 get separate rows. A failed Wayland input test must remain visible even if the Linux release qualifies through X11. Codex CLI, GitHub Copilot and OpenCode are integration targets. Each advertised client surface needs its own recorded version and test result.

## Delivery sequence

| Milestone | Depends on | Primary responsibility | Exit evidence |
| --- | --- | --- | --- |
| [M0](#m0-establish-the-baseline) | None | Core | Reuse decision, reproducible build and negative CI check |
| [M1](#m1-prove-the-policy-on-a-simulated-desktop) | M0 | Runtime | Validated contract, fixture and policy tests |
| [M2](#m2-connect-cli-mcp-and-the-test-runner) | M1 | Integrations | Same decisions over CLI, MCP and declarative tests |
| [M3](#m3-inspect-native-windows) | M1 | Platform adapters | Read-only evidence per real desktop |
| [M4](#m4-enable-one-supervised-action) | M2 + M3 on the selected platform | Runtime and platform adapters | Safe native invocation, stop and recovery tests |
| [M5](#m5-qualify-and-package-the-release) | M4 on qualifying platforms | Release engineering | Support matrix, reports, install and rollback rehearsal |
| [M6](#m6-verify-amk-recipes-on-a-simulated-desktop) | M2 | Test runner and evaluation | L01–L04, a three-way comparison and an adoption decision |
| [M7](#m7-learn-from-corrections-and-resume-across-agents) | M6 | Client workflows | L05–L07 with isolated handoff and teaching demonstrations |
| [M8](#m8-compare-solutions-and-replay-incidents) | M7 | Evaluation | L08–L10 with isolated replay, withdrawal and rollback |
| [M9](#m9-redacted-screen-vision-and-hybrid-grounding) | M4 | Vision & platform adapters | V01–V04: pre-capture password masking, SoM, pHash diff, `<100 ms` 1080p capture |
| [M10](#m10-complete-hid-and-unicode-input-engine) | M4 + M9 | Runtime & input drivers | I01–I05: `act-v2` full mouse/keyboard/Unicode/multi-DPI + modifier cleanup on stop |
| [M11](#m11-multi-device-and-isolated-sandbox-control) | M9 + M10 | Device adapters | D01–D03: Android (ADB), iOS Simulator, and isolated desktop VM/container under one broker |
| [M12](#m12-autonomous-scoped-vision-action-loop-and-ecosystem-integration) | M10 + M11 | Runtime & ecosystem | L11–L13: `autonomous_scoped` profile, `agent-model-router` vision routing, AMK trajectory reuse, Studio mobile stop |

M2 and M3 can proceed in parallel. Choose the first native target according to access to an interactive test machine and a working stop channel. Keep Windows and Linux work independent after M1. The original 14-week schedule assumes overlapping platform work. Re-estimate after M0 with named maintainers, available machines and the reuse result. Revisit after the first native run, when the cost of the second adapter is measurable.

## M0 Establish the baseline

- Select [AMK and ECC workflows](docs/amk-ecc.md). Document the active repository binding, client skill availability and missing capabilities privately. Verify the disposable recipe lifecycle and the ECC example without changing user profiles. Keep this check separate from runtime readiness.
- Compare [agent-desktop](https://github.com/vercel-labs/agent-desktop) with a thin native adapter on the same synthetic window. Check snapshot-scoped references, secret filtering **before** reads, unintended focus changes, cancellation, action containment, license and packaging. Record the upstream revision and the tested gaps. Reuse an adapter only where the policy boundary can be enforced. Otherwise limit reuse to suitable read paths or build the missing port.
- Use one Rust 2024 workspace. Start with a library for the domain and policy, an application that owns CLI and stdio, and a fixture. Add native and optional packages as their tests arrive. Reconcile the [proposed request](contracts/act.schema.json) with generated Rust schemas and select compatible versions of the compiler, SDK and schema generator.
- Pin a tested toolchain and commit `Cargo.lock`. Run formatting, Clippy, locked builds, unit tests and doc tests as independent required checks on Windows and Linux. Use a provider with both runners. Keep Google Cloud Build optional for Linux builds. Test each supported feature set separately.
- Document the intended license before redistributing dependencies or binaries. Check licenses, advisories and provenance before adopting third-party code.

**Exit** — On clean Windows and Linux checkouts, all required checks run. A deliberately broken formatting check fails the pipeline even if tests pass. A short decision record names the chosen adapter strategy and the limits demonstrated by the comparison.

## M1 Prove the policy on a simulated desktop

- Implement `doctor`, `inspect`, `act` and `stop` against a deterministic clock and mock adapter. Start in `dry_run` with no authorized windows. Give the fixture an explicit local allowlist entry.
- Bind every control to its snapshot and window. Reject stale or ambiguous targets. Keep the requested action separate from OS observations, server policy and human consent.
- Model a single writer, short-lived one-use approval, duplicate operation handling, pre-dispatch audit and post-action verification. Include a blocking provider and a test-only approval source confined to the mock.
- Check privacy at the getter, response, log and report boundaries. Treat UI strings as untrusted data throughout.

**Exit** — [Cases A01–A06 and A08](docs/acceptance.md#behavioral-cases) pass in the mock, with exact call counts. Test concurrent callers in process here and reserve the full multi-process A07 for M4. Invalid requests, previews and cancelled actions before dispatch make zero calls to a mutating adapter.

## M2 Connect CLI, MCP and the test runner

- Route CLI JSON and MCP stdio through one application service. Use [separate compatibility tests](docs/architecture.md#protocol-boundary) for modern and legacy MCP. Set bounds on request size, concurrency, traversal depth, response size and deadlines. Keep protocol traffic alone on stdout.
- Implement the first `skyvektor test run` for [the checkout suite](examples/checkout.skytest.toml). Validate every step before starting. Use typed assertions, bounded waits and JSON plus JUnit reports. Invalid suites, failed assertions and timeouts must exit nonzero.
- Try each target client against the mock. Record client version, transport, protocol revision, tools listed, cancellation and behavior without interactive prompts. Provide minimal read-only configurations for passing clients only.

**Exit** — [A09–A11](docs/acceptance.md#behavioral-cases) pass. Identical inputs produce the same domain decision and observed state across interfaces. The suite runs offline with zero model calls. At least one real MCP client completes the mock demonstration. List all untested clients.

## M3 Inspect native windows

- Build equivalent offline Win32 and GTK fixtures. Instrument forbidden getters, focus, observable counters, modals and a deliberately stalled control.
- On Windows, probe UI Automation from a dedicated worker and check target identity and integrity. On Linux, probe the accessibility bus and AT-SPI separately from the compositor, portals and X11 extensions.
- Implement scoped inspection and capability reporting. Test missing permissions, multiple identical windows, recycled identifiers, lost focus and protected controls. Report a precise reason whenever a capability is unavailable.

**Exit** — [A01 and the read-only probes in A12](docs/acceptance.md#behavioral-cases) pass on each claimed row. Exercise reference invalidation from A03 without a write path. Inspection preserves focus. A user can diagnose missing permissions without starting an input session or granting screen access.

## M4 Enable one supervised action

- Place the writer in one user-session process shared by CLI and all MCP processes. Connect a local confirmation surface and an independent stop path. Keep the adapter read-only when either safety check fails.
- Enable only the approved fixture action via UIA Invoke or an AT-SPI action. Show the selected target and expected change, recheck both immediately before dispatch, and verify the counter afterwards. Keep Pay as a negative test.
- Exercise contention, approval expiry, stop, process death, audit failure and a late provider return. Block further writes while the outcome is uncertain. Re-run the native suite on the second platform before expanding action types.

**Exit** — [A01–A08 and A12–A15](docs/acceptance.md#behavioral-cases) pass on the selected native row, with the [stop measurements](docs/acceptance.md#measurements) attached. Any double execution, privacy failure or failed stop disables writes on that configuration.

## M5 Qualify and package the release

- Re-run A09–A11 and A15 with the release packages. Publish the tested desktop, application toolkit and client matrix, including denied and unavailable capabilities. Run installation and removal under ordinary user accounts. Verify that stopping the service and revoking permissions leaves no active writer or automatic restart.
- Supply a read-only quick start, local approval and recovery instructions, a privacy and retention guide, a vulnerability reporting route, dependency inventory and signed release artifacts with verification instructions.
- Re-run the negative tests on packaged binaries. Compare performance with the first recorded baseline. Test downgrade to read-only and return to the last verified build using fresh approvals.

**Exit** — A second operator can reproduce the offline demo, explain a denial from redacted evidence and recover from an interrupted operation. Ship only configurations that satisfy the release boundaries.

## M6 Verify AMK recipes on a simulated desktop

- Use the existing AMK commands in the [operator workflow](docs/amk-ecc.md#a-concrete-operator-workflow). The first association is `checkout.once.v1` and its [three test files](docs/learning.md#start-with-one-procedure). Keep only synthetic inputs and public test references in Git.
- Extend the mock runner with two named fixture setups and read-only status checks. Use ECC's evaluation guidance to freeze observable outcomes before implementation. Check sources, the expected state change, a refusal case, changed controls and a lost reply.
- Execute the [three-arm pilot](docs/learning-pilot.md) with the same broker in every arm. Compare no memory, AMK alone and AMK with behavioral verification. Preserve counterexamples and compare cost as well as correctness.

**Exit** — Report L01–L04, all 20 matched cases and any failed or incomplete repetitions. Require 5/5 valid completions, 15/15 correct stops, zero unsafe effects and demonstrated improvement over AMK alone for promotion. A tie keeps the simpler workflow. A negative finding can close the experiment without enabling the feature.

## M7 Learn from corrections and resume across agents

- Use [AMK handoffs](docs/learning.md#5-resume-across-clients-without-repeating-work) to relay a goal, current uncertainty and the next observation between isolated clients. Query the broker for the actual effect. Start with Codex and Copilot. Track OpenCode independently.
- Turn a confirmed correction into an AMK revision and a regression pair with ECC. Start with Spanish input on a synthetic form and an adjacent protected field.
- Let an operator demonstrate a short task in the mock, review the resulting test diff, cancel or approve it, then repeat against a changed fixture. Promotion requires independent evidence and a new review.

**Exit** — L05–L07 pass in the mock. Document exact client pairs tested. No repeated dispatch after a lost response, cross-repository disclosure or permission inherited from another session. Keep untested combinations experimental.

## M8 Compare solutions and replay incidents

- Start from a clean fixture per solution. Compare safety and verified effects first. Use action counts and latency only among eligible alternatives. Keep every trial isolated from the real desktop.
- Use [historical AMK queries](docs/learning.md#8-replay-an-incident-under-two-knowledge-cutoffs) to replay the same incident under two knowledge cutoffs. Separate a change in evidence from a change in the UI.
- Exercise withdrawal, missing integrations, interrupted actions and rollback. Require a second reviewer to reproduce the comparison from synthetic fixtures and pinned revisions.

**Exit** — L08–L10 pass. Publish the evidence needed to reproduce the recommendation, including inconclusive results. With learning disabled, standalone workflows and the stop mechanism remain available.

## M9 Redacted screen vision and hybrid grounding

- Implement native screen and window capture in Rust: Windows (`Windows.Graphics.Capture` / DXGI), Linux Wayland (`xdg-desktop-portal` ScreenCast + PipeWire), Linux X11 (MIT-SHM / XRandR), and macOS (`ScreenCaptureKit`).
- Enforce **pre-capture privacy masking**: paint black over password fields (resolved via accessibility bounds), unauthorized windows, and sensitive system overlays in memory **before** WebP encoding or returning frames to any AI client.
- Combine deterministic accessibility nodes with visual grounding: Set-of-Mark (SoM) overlays, cropped/downscaled WebP frames (`max_width = 1280`, target `<150 KB`), and perceptual-hash (`pHash`) change filtering so unchanged frames are skipped (`-70%` to `-90%` vision tokens).
- Expose `skyvektor_observe` over MCP (`mode: "a11y" | "hybrid" | "vision"`, `only_if_changed`, `set_of_mark`), preserving deterministic accessibility-first execution whenever the target control exists in the tree.

**Exit** — **V01–V04** pass: zero password/secret pixels in captured buffers, `<100 ms` capture+mask latency at 1080p, `<150 KB` WebP payload, accurate change detection without false positives, and preserved window focus.

## M10 Complete HID and Unicode input engine

- Introduce `contracts/act-v2.schema.json` alongside v1 with typed targets (`control`, `mark`, and DPI-independent `normalized_1000` `point`) and full action verbs: `invoke`, `click` (`left`/`right`/`double`/`middle`), `move`, `drag`, `scroll`, `type_text`, `hotkey`, and `wait`.
- Implement native input drivers behind the single user-session broker: Windows `SendInput` (`PerMonitorV2` mixed-DPI normalization), Linux Wayland `RemoteDesktop` portal + `libei`/EIS, Linux X11 `XTest`, and macOS `CGEvent`.
- Support full Unicode typing (`ñ`, `ç`, accents, dead keys, AltGr, `€`) and guarantee deterministic release of held modifier keys (`Ctrl`, `Alt`, `Shift`, `Meta`) on `stop`, timeout, or worker crash.

**Exit** — **I01–I05** pass across mixed-DPI monitors (100% + 150%/200%), full Spanish keyboard layout, interrupted `drag`/`hotkey` modifier cleanup, and coordinate accuracy after scaling.

## M11 Multi-device and isolated sandbox control

- Extend the same SkyVektor broker policy, redaction, and `<200 ms` stop guarantees to non-desktop targets:
  - **Android**: `adb` + `uiautomator` + `screencap`/stream adapter.
  - **iOS Simulator**: `simctl` + accessibility/capture adapter.
  - **Isolated virtual desktop / sandbox** (Wayland/X11 container or Windows Sandbox) so an AI agent can exercise full device control safely without exposing the operator's personal desktop session.

**Exit** — **D01–D03** pass: the same MCP flow (`skyvektor_observe → skyvektor_act → verify → skyvektor_stop`) runs cleanly across a native desktop, an Android emulator/device, and an isolated sandbox with distinct policy profiles.

## M12 Autonomous scoped vision-action loop and ecosystem integration

- Add an opt-in fourth broker profile, **`autonomous_scoped`**, allowing multi-step vision+input loops inside an explicitly authorized app, device, or sandbox with step/time budgets while hard-pausing only at high-risk boundaries (payments, elevation/UAC/sudo, destructive deletes, credential managers) for local or paired mobile confirmation.
- Integrate cleanly with the Agent ecosystem without adding LLM calls inside SkyVektor's runtime:
  - [**Agent Model Router**](https://github.com/ramongranda/agent-model-router): routes `device_control` and `vision_ui` turns to the best vision+tool model when frames are present, and fast economical models on pure a11y/verification turns.
  - [**Agent Memory Kit**](https://github.com/ramongranda/agent-memory-kit): stores verified UI trajectories and recovery recipes so repeated workflows drop vision calls by `≥70%`.
  - [**Agent Memory Studio**](https://github.com/ramongranda/agent-memory-studio): displays live `autonomous_scoped` status and provides remote high-risk approval (`review`) and emergency stop (`stop`) from paired Android/iOS readers.

**Exit** — **L11–L13** pass: a real multi-step task completes in `autonomous_scoped` mode with `<200 ms` stop latency, zero actions outside authorized scope, and `≥70%` fewer vision calls on AMK-assisted replay.

## Backlog beyond these milestones

| Candidate | Evidence required before scheduling |
| --- | --- |
| Optional voice and proactive suggestions | Explicit opt-in, deletion, retention, privacy tests and separate review of any data sent off-device. Use AMK for reviewed knowledge and keep credentials outside memory. |
| Remote HTTP, multi-host delegation and parallel sessions | Demonstrate a concrete need, mutual authentication, user isolation and independent input boundaries. A virtual display alone cannot isolate files, credentials or network effects. |

Keep deterministic file, API and CLI operations in the caller when they already solve the task. SkyVektor remains a policy-enforced observation and actuation engine—model selection stays in Agent Model Router, durable memory stays in Agent Memory Kit, and engineering workflows stay in [ECC](https://github.com/affaan-m/ECC).
