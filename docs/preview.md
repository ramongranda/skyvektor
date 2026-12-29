# Running the developer preview

The CLI and MCP share a Rust simulator. A separate local CLI command can start one short-lived native checkout. It cannot attach to another application. All results below refer to synthetic data.

## Install, verify and roll back

Use a trusted checkout and Rust 1.91.1. Run `cargo build --locked` and `cargo test --locked --workspace`. The commands below assume `target/debug` is on PATH. The CI preview tarballs contain unsigned debug builds for testing. Select the artifact for your OS and commit in GitHub Actions, extract it into an empty directory and check `sha256sum -c SHA256SUMS` inside preview. On Windows use Git Bash. This detects accidental corruption. It does not authenticate the publisher. Use a fresh checkout for the optional labs. Keep each build in a separate directory and use an absolute path in agent profiles.

Check `skyvektor doctor` and `skyvektor test run examples/checkout.skytest.toml`. Add `--junit` for one XML test case per completed step and the failing step, if any. Exit status is nonzero on failure. Roll back by stopping the running process, restoring the previous binary and profile, then repeating those checks. Preserve native state across upgrades and rollback. Never rerun an operation to resolve an uncertain outcome.

## MCP stdio

Register a local command pointing at the built binary, with arguments `["mcp","--fixture"]`. Omit the fixture flag to test access denial. Each connection owns an independent simulation. Discovery exposes `skyvektor_doctor`, `skyvektor_inspect`, `skyvektor_act` and `skyvektor_stop`. Use the latest snapshot reference with the [request schema](../contracts/act.schema.json). The only accepted action mode with a useful result is preview. A new inspection revokes the previous snapshot. Stop lasts until disconnect. MCP has no native command or consent token.

| Tested surface | Observation | Remaining checks |
| --- | --- | --- |
| Rust SDK rmcp 3.17.1 | Modern discovery and direct call, wrong version, legacy initialization, invalid argument, stop and EOF | Cancellation race during long operations |
| Codex CLI 0.180.0 app-server | Local inspection, preview and execution refusal with `python3 tools/codex_smoke.py` | Hosted task and cross-client handoff |
| OpenCode 1.19.6 | Local server connected via `opencode mcp list --pure` | End-to-end tool call |
| Copilot CLI 1.0.129 | Temporary user profile recognized the enabled command and arguments | Connection, hosted task and tool calls |

## Native checkout

On Ubuntu install Python 3, python3-gi, gir1.2-atspi-2.0, gir1.2-gtk-4.0, at-spi2-core, dbus-x11, xauth and xvfb. Windows needs Windows PowerShell, WPF and UI Automation. A real desktop is required for qualification. Run the synthetic Linux check in a private display with `dbus-run-session -- xvfb-run -a skyvektor native inspect`.

* `native inspect` starts a fresh fixture, checks two buttons and the counter, classifies the password field and exits. No user window selector is accepted.
* `native invoke` opens a new fixture. Only the local terminal can confirm one addition by typing ADD within the 20-second session. The helper resolves the control again and checks both the counter and a fixture signal. No payment action is implemented. A terminal is a development safeguard, not authenticated proof of human presence.
* `native stop` from another terminal leaves a stop marker. The owner polls while waiting for input or results. Stop cannot undo a dispatched operation. `native status` shows the stop, pending and prior verification flags. Use `native resume` locally after an ordinary stop.
* The state directory is `$HOME/.skyvektor` on Linux and `%LOCALAPPDATA%\\.skyvektor` on Windows. The lock serializes cooperating commands sharing this location. A synced pending marker precedes dispatch. Verification replaces the previous verified marker. Pending survives a crash and blocks new actions, including resume. Preserve it for review. Automatic recovery of a lost native reply and a full operation history remain open. A different home or a hostile local process is outside this lock's protection.

On 29 December 2026 [GitHub Actions](https://github.com/ramongranda/skyvektor/actions/runs/52544970242) verified a single addition through WPF UI Automation on the Windows runner and GTK4 AT-SPI on the Ubuntu runner. Both broker inspections passed. The Windows reader selects the button by role and the counter by automation ID to exclude nested text labels. These tests run a bounded helper action independently from the approval prompt.

The helper scripts have standalone test switches for disposable fixtures only. Linux CI runs GTK4 on Xvfb and separately tests stop during the prompt. For the adapter comparison, start Openbox inside an isolated Xvfb and D-Bus session and run `python3 tools/gtk_fixture.py compare /absolute/path/to/agent-desktop invoke` there. Version 1.4.1 failed to establish window identity without a window manager. With Openbox and a unique process name obtained from the child PID, its snapshot included Add and omitted the sentinel. This does not establish pre-read filtering. Keep the PID-scoped AT-SPI adapter for the action. Its synthetic counter and the accessibility tree both confirmed one effect. No XTest or real payment is involved.

## Optional learning checks

These commands run from the source checkout after building. The lab uses Python 3.11+, Git, Basic Memory and the installed AMK. The ECC check uses Node and an existing trusted ECC checkout. No upstream code is bundled.

| Command | What it does |
| --- | --- |
| `python3 tools/learning_lab.py` | Create a temporary HOME, repository, local vault and binding under target. Record synthetic evidence, check a recipe, invalidate anchors and revisions, forget a source, run the replay and reconstruct a corrected handoff at two knowledge cutoffs. Use `--review-only` for just the pinned mapping. |
| `python3 tools/review.py --fingerprint` | Read the existing checkout binding for checkout.counter and checkout.duplicate. After inspecting the sources and tests, retain the approved digest privately. Pass that digest as the sole argument to review.py to check before and after the three fixed tests and the missing-attribution control. A missing recipe or changed evidence blocks the recommendation. |
| `ECC_ROOT=../ECC node tools/ecc_replay.cjs` | Record four mock reports through ECC, replay without invoking the binary again, reject a missing recording, export a capsule and verify its receipt against the binary. ECC's candidate execution gate remains disabled. |
| `skyvektor teach --fixture` | Enter start, add and stop on separate lines. The only supported demonstration returns two reviewed templates for further review. Enter cancel to discard. No keyboard recording, file edits or native execution. |
| `skyvektor compare --fixture` | Compare one addition with a second attempt using a fresh ID. Reject a second effect even if its own assertions pass. |
| `python3 tools/matrix.py` | Run the scripted decision matrix without AMK. Reports stay under target. |

The initial lab used AMK checkout cf78e9e and ECC b5aa19e. Each matrix runs 20 cases in six orders across three arms. The AMK replay captures review statuses once and reuses them. It does not query a newly restored vault for every arm. The decision rule is programmed. B and C both scored 120/120 and A scored 90/120 because every withdrawn case still looked usable without the evidence. C ran 270 additional checks. This establishes no incremental advantage for C. The separate scripted run under Linux `unshare -Urn` traced only Python and 750 simulator launches, with no IP socket calls. No hosted model participated.

Keep the learning track experimental. Missing evidence includes a blinded response corpus, independent client handoffs, human correction review, defect injection against candidate versions and real Windows and Linux desktop qualification. See the [pilot protocol](learning-pilot.md) before interpreting results.
