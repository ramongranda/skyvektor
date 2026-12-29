# SkyVektor

**A plan for accessibility-first desktop automation and testing on Windows and Linux.**

SkyVektor will let a person or a coding agent inspect a chosen window, identify a control by role and name, preview an action and verify the resulting change. A Rust CLI and a local [Model Context Protocol](https://modelcontextprotocol.io/specification/2026-07-28) server will share the same rules.

**Project status · Design review, 29 December 2026.** This repository contains the plan, proposed contracts and test cases. There is no installable binary or verified desktop support yet.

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

The first engineering decision is how much of an existing desktop adapter can be reused. [Milestone M0](PLAN.md#m0-establish-the-baseline) defines the comparison, the minimum Rust workspace and the evidence needed to proceed. The original implementation sketches are assessed in the [review](docs/review.md).
