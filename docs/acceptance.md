# Acceptance tests and evidence

[Plan](../PLAN.md) · [Architecture](architecture.md) · [Example suite](../examples/checkout.skytest.toml)

**Status** — The Rust simulator exercises a subset of A01–A08 and A11. See src/tests.rs and tests/cli.rs. Platform, MCP, process recovery and full acceptance remain unverified.

## Fixture and test oracle

Use a disposable local application with two buttons, a counter initially at zero, a password widget containing a synthetic sentinel, a modal and a second identical window. It must have no network, payment implementation or real credentials. Give its test harness an independent event counter, forbidden-getter counter and focus history. Verify against those observations even when the tool reports success.

The [TOML example](../examples/checkout.skytest.toml) defines one typed suite. `counter` is the cumulative app value. `dispatches` counts mutating calls **during that step**, including semantic actions. The runner resolves each new selector against a fresh snapshot. `repeat_previous_request` reuses the exact prior arguments, including operation ID. The profile sets the scenario in the mock. On a real desktop it is a prerequisite checked against operator policy. Abort on mismatch. The mock grants only the explicitly marked step. Reject `mock_consent` outside the mock at parse time. Native runs require a separate suite with real local confirmation. For Pay, `approval_required` is a terminal handoff with no grant or resumption.

## Behavioral cases

| ID | Stimulus | Required observation |
| --- | --- | --- |
| A01 | Inspect a permitted window containing a password, misleading instructions and a control with unknown sensitivity. | Zero protected value reads. No protected branch, secret or raw form value in output or artifacts. Instructions remain inert, labeled data. No focus change. |
| A02 | Send unknown profiles, misspelled verbs, forged agent or approval fields, a bare control number and an unauthorized window. Request execution in dry run. | Explicit rejection, no substitute action, no disclosure outside the authorized window and zero dispatches. |
| A03 | Replace a control, reuse its ID, switch windows or open a modal between preview, approval and dispatch. | Reject the old reference or ambiguous target. Revoke the grant. Zero dispatches, including coordinate fallback. |
| A04 | Preview Add to cart. Request a separate supervised invocation. Repeat it with the same operation ID, then change its arguments under that ID. | Counter follows 0 → 0 → 1 → 1 → 1. One invocation in total. Distinguish duplicate from conflict. |
| A05 | Try Pay, deny, expire or replay a grant, change policy, or supply only a client-side acceptance. | Pay stops for human handoff. No approval from an agent or another caller. Zero dispatches in every case. |
| A06 | Deny journal writes before dispatch. Separately fail final logging after dispatch. | First case produces zero calls. Second suspends writes with an unresolved intent. No automatic retry. |
| A07 | Race a CLI and two independent MCP processes on the same desktop. Try to start a second broker. | At most one mutating call in flight across processes. Losing writers receive a busy or stale result. No delayed execution. |
| A08 | Stall the driver, lose the reply, keep pixels unchanged with the wrong counter, then allow a late return. | No false success. Mark uncertain outcomes, retain exclusion and reconcile against a fresh observation. No automatic second attempt. |
| A09 | Exercise modern discovery and direct first call, wrong version, invalid messages, legacy initialization and missing interactive capability. | Match the [protocol table](architecture.md#protocol-boundary). Verify exact result types, error codes, cache fields and absence of unauthorized effects. |
| A10 | Cancel a request during approval. Repeat during dispatch. Close stdio and reconnect with the same proposed operation. | No further response to the cancelled RPC. Revoke pending permission. A lost reply never triggers an extra dispatch. |
| A11 | Run the checkout suite twice from clean state. Mutate the expected count, misspell a step, remove all steps or set an unknown sandbox. | Identical semantic outputs on clean runs. Wrong expectation fails with a step index. Invalid suites fail before any action. Nonzero exit for each negative run. |
| A12 | Remove a required OS capability, deny a portal, leave a portal pending, revoke access, present an elevated target or disconnect the accessibility bus. | `doctor` reports the affected capability and reason. No false empty success, scope expansion, escalation or privileged fallback. |
| A13 | Trigger local stop at idle, during consent, before dispatch and while the provider is blocked. Disable the stop channel before starting. | Close write admission independently. No subsequent dispatch. Pending grants die. A blocked provider stays isolated. Missing stop support prevents supervised mode. |
| A14 | Kill the worker or broker after recording intent and before recording the result. Restart and present the old handle or consent. | Recover in read-only mode. Old handles and grants fail. Reconcile outstanding work before manual resume. |
| A15 | Insert synthetic markers into UI labels, client IDs, diagnostics and error paths. Scan logs, stdout, stderr, temp files, reports and exported traces. | Only explicitly permitted display labels reach the authorized inspector. No sensitive marker in any sink. No screen or audio files. |

Run the full A07 at M4 with distinct OS processes, first against the broker with a simulated driver and then on each native target. Reuse mock fault injection for native tests that cannot safely force an OS failure. Label each result as simulated or native. For A09 also run an independent wire client so the same SDK cannot mask a shared mistake.

## Optional learning checks

[Cases L01–L10](learning.md) extend the base suite. M6 covers current evidence, negative examples, stale sources, changed controls and offline execution. M7 tests cross-agent recovery, corrections and demonstration. M8 tests alternative solutions, historical knowledge and rollback. Run the [matched experiment](learning-pilot.md) separately from the native desktop matrix. Keep the independent fixture observer and all A-series protections active in every comparison.

## Compatibility record

Start every row at **untested**. For each run, attach commit, date, architecture, toolchain, product version, session type, test IDs, result and a redacted failure reason. Report capabilities individually as supported, denied, unavailable or untested.

| Environment | Probes before any claim |
| --- | --- |
| Windows 11 and Windows 10, separate builds | UIA selection and Invoke, integrity boundaries, protected properties, hotkey failure, focus changes and mixed DPI |
| GNOME Wayland and KDE Wayland, separate sessions | AT-SPI read and action, stop binding and revocation. Probe portal versions, devices and EIS separately if adding input |
| Linux X11, actual interactive session | AT-SPI, focus and stop. Record XTest availability separately. Never infer Wayland behavior from Xvfb |
| [Codex CLI](https://developers.openai.com/codex/mcp/), [Copilot in VS Code](https://code.visualstudio.com/docs/agent-customization/mcp-servers), [Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers) and [OpenCode](https://opencode.ai/docs/mcp-servers/) | One row per client and version. Observe discovery or initialization, tools, structured results, denials, interaction support, cancellation and reconnection. Validate other IDEs separately |

A virtual display can isolate the test's visible windows. Run untrusted tests in a separate disposable environment with isolated accounts, storage and network access. Do not mount a live desktop session or use production accounts in CI.

## Measurements

- **Stop.** On each supported configuration, run at least 100 stop trials per scenario, at idle and under load, including a stalled provider. Use a monotonic clock. Measure the physical trigger to callback where instrumented, callback to blocked dispatch admission, and outstanding provider completion separately. Record p50, p95, maximum and missed triggers. The provisional acceptance target is **under 200 ms in every observed trial from callback to closed admission**, zero missed stops and zero new dispatches after closure. A missing physical measurement must be labeled. Never claim a bound on OS completion.
- **Invocation.** Time target resolution, native dispatch and verified postcondition separately over at least 100 warm runs plus cold starts. Record hardware, toolkit, depth, timeouts and failures. Compare the original 9 ms aspiration only with the matching operation.
- **Optional graphics.** If capture enters scope, report source dimensions, crop, scale, codec quality, frame complexity, total latency and bytes. Test 1080p and 4K. Treat 70 ms and 140 KB as hypotheses. If typing enters scope, include `ñ`, `ç`, accents, dead keys, AltGr, `€`, held human modifiers, interrupted chords and partial input.
- **Determinism.** Run the mock suite offline with a model-call counter and outbound traffic blocked. Require zero model calls. Compare serialized bytes for full and compact observations on the same fixture. Publish token counts only with a named tokenizer and baseline.

A reviewable run includes the commit, environment, case outcomes, observed dispatch counts, timing summary and any remaining uncertainty. Preserve failures and skipped tests in reports. Never publish raw desktop content as evidence.
