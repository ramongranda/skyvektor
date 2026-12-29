# SkyVektor development plan

**Revision 2 · 29 December 2026 · Proposed**

The first useful release should let a developer test an offline desktop workflow from a terminal or a coding agent, see exactly what was allowed and reproduce a failure without uploading a screenshot. The first native action is a single, reversible operation on a dedicated test application.

[Review and evidence](docs/review.md) · [Design decisions](docs/architecture.md) · [Acceptance matrix](docs/acceptance.md) · [Work items](https://github.com/ramongranda/skyvektor/issues)

## Release boundaries

| Deliverable | What it demonstrates | Required milestones |
| --- | --- | --- |
| Developer preview | A deterministic checkout test passes over CLI and MCP using a simulated desktop, including denial and replay cases. | M0–M2 |
| Native preview | A separate native suite reproduces the same observations on one named desktop and toolkit with local approval, independent stop and verified effects. | M3 and M4 for that configuration |
| v1 candidate | Evidence covers Windows UI Automation and Linux AT-SPI on real desktops, with published limits for each client and display server. | M3–M5, including an independently verified Windows row and Linux row |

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

M2 and M3 can proceed in parallel. Choose the first native target according to access to an interactive test machine and a working stop channel. Keep Windows and Linux work independent after M1. The original 14-week schedule assumes overlapping platform work. Re-estimate after M0 with named maintainers, available machines and the reuse result. Revisit after the first native run, when the cost of the second adapter is measurable.

## M0 Establish the baseline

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

## Backlog after the first supervised workflow

| Candidate | Evidence required before scheduling |
| --- | --- |
| Cropped capture, visual differences, OCR, annotations and virtual cursor | A fixture fails through accessibility alone. A permission and redaction test prevents capture outside the authorized region. Demonstrate focus preservation on each compositor. |
| Unicode typing, shortcuts, drag, scroll and coordinate fallback | Prove Spanish layout, dead keys, mixed DPI, owned-key cleanup and verified recipient. Each action needs its own policy and failure cases. |
| Recording, replay, macros, selector repair and exploratory testing | Use isolated test identities, typed assertions and reviewed changes. An ambiguous match must stop the run. Never silently approve a new target. |
| Local memory, optional voice and suggestions | Explicit opt-in, deletion, retention, privacy tests and a separate review of any data sent off-device. Keep credentials outside application memory records. |
| Remote HTTP, delegation, provider integrations and parallel sessions | Demonstrate a concrete need, authentication, user isolation and independent input boundaries. A virtual display alone cannot isolate files, credentials or network effects. |

Keep deterministic file, API and CLI operations in the caller when they already solve the task. The initial server exposes no general shell or model router. Cross-application monitoring and speculative replay stay outside v1.
