---
name: skyvektor-guide
description: "Choose a SkyVektor desktop testing workflow. Use for capability discovery, checkout demos and agent setup."
---

# SkyVektor guide

Run `skyvektor doctor`. For a trusted source checkout build with `cargo build --locked` and use the binary under target/debug. Report actual tools and capabilities. The fixture CLI flag indicates a compiled path, not a successful platform probe.

| Goal | Skill |
| --- | --- |
| Read controls or preview one action | skyvektor-inspect or skyvektor-automate |
| Run a suite or evaluate evidence | skyvektor-test or skyvektor-verify |
| Investigate a missing reply or installation problem | skyvektor-recover or skyvektor-diagnose |
| Draft a teaching example or compare alternatives | skyvektor-teach or skyvektor-compare |

For MCP use an absolute executable with arguments `["mcp","--fixture"]`. Only the simulator is available over stdio. Native CLI access is restricted to a disposable checkout. Explain this boundary for requests involving real applications. Consult amk-recall for scoped knowledge and ECC eval-harness for evaluations if installed.
