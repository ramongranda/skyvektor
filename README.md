# SkyVektor

**Accessibility-first desktop testing for Windows and Linux, starting with an offline simulator.**

SkyVektor lets a person or a coding agent inspect a simulated checkout, identify a control by role and name and preview an action. Local mock suites can verify the resulting change. A Rust CLI and a local [Model Context Protocol](https://modelcontextprotocol.io/specification/2026-07-28) server share the same rules.

**Developer preview.** Run checkout tests, inspect the mock through MCP, or start a disposable native fixture from the CLI. The native adapters are experimental. The optional labs use the existing AMK and ECC installations.

[Setup, supported commands, evidence and limitations](docs/preview.md) · [Agent skills and client integration](docs/skills.md)

## Agent ecosystem

Agent is a family of tools for coding agents. Choose the components that fit your workflow.

| Project | Role |
| --- | --- |
| [Agent Memory Kit](https://github.com/ramongranda/agent-memory-kit) | Share scoped Markdown memory across coding agents and manage local credentials. |
| [SkyVektor](https://github.com/ramongranda/skyvektor) **(this repository)** | Test desktop workflows in a simulator and compare scripted runs. |
| [Agent Memory Studio](https://github.com/ramongranda/agent-memory-studio) | Monitor Agent activity on the web, Windows, Linux and macOS. Pair Android or iOS for live reports and individual reviews. |
| [Agent DevOps Kit](https://github.com/ramongranda/agent-devops-kit) | Connect agents to Jenkins, Jira, Confluence, GitHub Actions and SonarQube through MCP. |
| [Agent Model Router](https://github.com/ramongranda/agent-model-router) | Zero-config Rust local model router with auto-discovery and 16-task evaluation across connected providers. |

The simulator runs independently. The optional labs reuse AMK for project memory and [ECC](https://github.com/affaan-m/ECC) for agent workflows. Studio reads scripted comparison results from the local SkyVektor checkout.

## Run locally

With Rust 1.91.1 installed, run from the repository root.

```sh
cargo build --locked
cargo run --locked -- doctor
cargo run --locked -- inspect --fixture
cargo run --locked -- test run examples/checkout.skytest.toml
cargo test --locked --workspace
```

Try [the Spanish input regression](examples/spanish.skytest.toml) to check a synthetic dead key sequence, a protected field and a different keyboard layout. This is an in-memory exercise with no OS input.

The checkout report should show five steps ending in `approval_required` for Pay. The single approved mock invocation increments the counter once. Try [ambiguous](examples/ambiguous.skytest.toml), [lost reply](examples/lost-reply.skytest.toml) and [unresolved](examples/unresolved.skytest.toml) with the same command. Invalid suites and failing assertions exit nonzero. The runner accepts a single UTF-8 TOML file up to 64 KiB with 1–256 steps.

For an interactive preview, run `cargo run --locked -- act --fixture`. Copy the initial snapshot ID into the request below and send one line at a time.

```json
{"operation_id":"demo","mode":"preview","action":"invoke","target":{"snapshot_id":"REPLACE_ME","control_id":12}}
```

Type `inspect` to replace the current snapshot or `stop` to end the session. A snapshot belongs to its process. Interactive execution requests are denied. Only mock suites can simulate consent. Without explicit fixture selection, `inspect` denies access.

[Development plan](PLAN.md) · [Technical review](docs/review.md) · [Architecture](docs/architecture.md) · [Acceptance tests](docs/acceptance.md) · [GitHub milestones](https://github.com/ramongranda/skyvektor/milestones)

## One procedure across agents

Suppose Codex adds an item but loses the reply. Copilot needs to know whether the action took effect before doing anything else. The proposed integration uses [Agent Memory Kit](https://github.com/ramongranda/agent-memory-kit) to recall the goal and its evidence. SkyVektor checks the actual operation and refuses a second write while the outcome is uncertain. [ECC](https://github.com/affaan-m/ECC) helps developers turn the failure into a regression test.

Read the [AMK and ECC guide](docs/amk-ecc.md), [eight planned capabilities](PLAN.md#how-the-three-projects-work-together) and [comparison pilot](docs/learning-pilot.md). The optional learning track starts with the mock runner. Desktop tests remain usable without a memory service or model.

## The first demonstration

A small, offline checkout fixture has an **Add to cart** button, a counter, a password field and a simulated **Pay** button.

| What the operator tries | What counts as a pass |
| --- | --- |
| Inspect the fixture | The two buttons are identifiable. The password value is never requested. |
| Preview adding one item | The preview names the intended change. The counter stays at zero. |
| Approve one addition in the test session | The counter changes from zero to one. Repeating the request leaves it at one. |
| Select Pay | The policy requires a person. The test stops at that decision with zero payment actions. |
| Change windows before dispatch | The old reference is rejected. The new window receives no input. |

The [example suite](examples/checkout.skytest.toml) covers the first four cases against a simulated desktop. [Case A03](docs/acceptance.md#behavioral-cases) covers unexpected window changes. The same observations will be checked against native applications before any platform is marked supported.

## Where to start

See [the preview guide](docs/preview.md) for client setup and troubleshooting. The [plan](PLAN.md) tracks remaining qualification work and the [review](docs/review.md) explains the initial design choices.
