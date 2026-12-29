# Technical review of the SkyVektor proposal

**29 December 2026 · A narrow, testable preview is the recommended next step.**

The strongest idea is a desktop test that a developer and an agent can repeat with the same observable result. Preserve accessibility-first targeting, local control, supervision and an offline test runner. The immediate risks are incomplete source material, ambiguous authority over desktop actions and a success signal that can be emitted without observing an effect.

[Revised plan](../PLAN.md) · [Proposed architecture](architecture.md) · [Acceptance tests](acceptance.md)

## Evidence from the seven drafts

The references below identify sections in the December 28 design set. This review covers the supplied texts and public specifications. It makes no claim about code in other locations.

| Draft | What the supplied material establishes | Disposition |
| --- | --- | --- |
| Development plan, sections 1–6 | The six phases overlap Windows and Linux work and budget 14 weeks before the later feature expansion. No staffing, fixture measurements or supported versions accompany the estimate. | Keep the target platforms. Re-estimate after the adapter comparison and the first native test. |
| Definitive design v1, sections 4–6, 8, 10–16 | The example accepts a lease ID and optional precondition. The diagram reaches success after visual stability. The later sections add testing, memory, voice, replay, prediction and parallel desktops to v1. | Require server-owned authority and observable postconditions. Split the core from opt-in features. |
| Source for phases 0–1, sections 2–6 | The final instructions depend on two crates from an earlier message. The CLI silently turns an unknown action into `ListWindows`. The provider converts a policy decision to a result without invoking a desktop driver. | Reconstruct the contract first. Keep validation, dispatch and verification distinct. |
| Phases 2–3, sections 1–4 | The input trait lacks a semantic invocation method and a required write permit. Window queries can return empty lists without probing the OS. `highlight` can return success without rendering. | Require capability probes and explicit unsupported results. Gate **all** effects, including accessibility actions. |
| Initial ADRs and test runner, parts 1–2 | `parse_suite` deserializes TOML. It permits empty steps and free-form action names. The advertised executor, assertions and reports are absent. | Reopen the proposed decisions against evidence. Validate before running and deliberately fail a counter assertion in CI. |
| Overlay, voice and memory, sections 1–4 | The manifest names 13 crates. The overlay and voice definitions are interfaces. Transcripts derive `Debug` and `Clone`. The memory filter looks for a handful of prefixes. | Keep these capabilities disabled. Minimize collected fields, restrict copies and test all sinks before adding storage. |
| Developer tooling, CI and Linux, sections 1–5 | The script runs several checks under `bash -c` without making earlier failures fatal. The nextest fallback also runs after real failures. Display variables substitute for capability probes. | Separate required checks. Choose a test runner before starting it. Add a Windows lane and verify permissions in live sessions. |

**Reproducibility check.** Parsing the consolidated workspace list and matching the package manifests yielded 13 declared members and 11 supplied package manifests. `skyvektor-protocol` and `skyvektor-policy` were missing as packages. The design contains partial type definitions. Its `ActionExecutionRequest`, `UIAction` and `CodexCli` differ from the examples' `ActionRequest`, `DesktopAction` and `Codex`. The examples also disagree on integer and string control identifiers.

Passing the extracted `skyvektor-audit` and `skyvektor-memory` library bodies to `rustfmt 1.8.0` with edition 2024 produced parser errors near the timestamp assignment and the closing delimiter of `validate_for_write`. Both extracts contain a table separator where Rust syntax is expected. This may be a document conversion defect. No draft code was executed. A full build, runtime tests and performance claims remain unverified.

## Changes required before implementation

### P0 — Make a write attributable to one exact request

The provider inserts a default agent only when the caller omits one. It builds a supposed action digest from session and trace IDs alone, ignores audit failures, and accepts an unconstrained action object. The CLI uses a constant digest and supplies its own password flag. The missing policy implementation prevents checking what it actually rejects.

A client can request an action. Only a trusted local component can establish target identity, permission and the current user decision. Use a single broker across clients, expire each grant after one use, and reject any mismatch before dispatch. Test the [same operation twice](acceptance.md#behavioral-cases) and also change the target while approval is pending. A click-through annotation surface cannot serve as the sole confirmation channel.

### P0 — Protect data at the source

Use [UIA IsPassword](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids) and the [AT-SPI password role](https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/enum.Role.html). The proposed `STATE_SECRET` is absent from the [AT-SPI state enumeration](https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/enum.StateType.html). Classify controls before fetching content. Omit uncertain branches and prevent capture or OCR from reopening them. A mislabelled third-party widget remains a risk, so keep the initial scope to a known fixture.

The logger filters a constant detail string but also writes caller identifiers and a debug representation of the decision. Replace free text with bounded codes and broker-generated IDs. Include diagnostics, reports and traces in privacy tests. Keep portal tokens out of agent memory. Make external telemetry opt-in.

### P0 — Stop admitting new effects even when a provider hangs

The time taken by [UIA Invoke](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationinvokepattern-invoke) depends on the provider. Isolate UIA on a [dedicated worker](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading). Timing out a [running blocking task](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html) leaves it able to finish later. [Rust destructors](https://doc.rust-lang.org/reference/destructors.html#not-running-destructors) can be skipped on abort. Keep the stop path independent, fence off the writer during uncertainty and recover only inputs owned by the agent.

A global double Escape cannot be assumed on every desktop. [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey) can fail, the proposed [global-hotkey crate](https://github.com/tauri-apps/global-hotkey) lists X11 for Linux, and the [GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) requires a working binding. Show the actual stop mechanism and test it before supervised use. Verify human input detection separately where supported. Freeze writes on any observed takeover.

### P1 — Test the wire protocol independently

The stdio prototype uses `initialize` with a fixed version and discards id-less notifications. [MCP 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) carries metadata per request and requires discovery support. Preserve the earlier handshake in a separate compatibility path. The [SDK migration guide](https://github.com/modelcontextprotocol/rust-sdk/discussions/969) provides a starting point for modern results and interactive requests.

A JSON string containing an approval status does not implement a multi round-trip exchange. A client's reply does not prove a person granted permission. Catalog cache hints, snapshot validity and one-use consent have different lifetimes. See the [wire-level requirements](architecture.md#protocol-boundary).

### P1 — Separate desktop capabilities

| Environment | Constraint and resulting change |
| --- | --- |
| Windows | [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) reports an insertion count. The return value cannot establish a UIPI diagnosis or application success. Check integrity and focus first. Stop on partial input. Do not silently widen a window capture to [desktop duplication](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/ns-dxgi1_2-dxgi_outdupl_frame_info). |
| Wayland | Test AT-SPI independently. If combined capture and emulated input are later needed, create a [RemoteDesktop](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html) session, select devices and [ScreenCast](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.ScreenCast.html) sources, start via RemoteDesktop and check actual grants. Obtain PipeWire and EIS connections only when available and authorized. Treat restoration as optional and revocable. |
| X11 | Probe capabilities independently and keep the allowed window scope. Never switch from a denied portal request to XTest or a privileged [ydotool daemon](https://github.com/ReimuNotMoe/ydotool). |
| All desktops | A quiet display can still show the wrong result. Verify the pinned app's semantic state. Record actual distributions for invocation, stop and capture. The aspirational figures and zero-failure claims have no benchmark data in this set. |

## Reuse before building

The most relevant overlap is [agent-desktop](https://github.com/vercel-labs/agent-desktop), which already documents snapshot-scoped references, a compact tree, UIA, AT-SPI and MCP. Compare its adapter with a native proof of concept on the same fixture. If filtering happens only **after** a protected getter, that path fails the privacy requirement. If an adapter can independently dispatch actions outside the broker, restrict it to a demonstrably read-only integration or replace it.

[KitTest](https://docs.rs/kittest/latest/kittest/) offers an AccessKit test model for an instrumented fixture. [Playwright locators](https://playwright.dev/docs/locators) and [actionability checks](https://playwright.dev/docs/actionability) provide useful patterns for unique selectors and bounded waits. They do not establish that a native desktop action succeeded. This comparison covers documented behavior. M0 still needs a hands-on evaluation of exact revisions, dependencies and licenses.
