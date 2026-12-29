---
name: skyvektor-recover
description: "Handle lost SkyVektor replies and interrupted writes. Use for outcome_unknown, stop requests and handoffs."
---

# SkyVektor recovery

For an urgent native stop run `skyvektor native stop` from a second terminal sharing the same user state. For MCP stop the current mock with `skyvektor_stop`. Neither reverses an earlier dispatch.

Read `skyvektor native status` for the local fixture. If outcome_unknown is true, preserve pending state, report uncertainty and stop. Never delete markers, switch home, retry under another ID or infer success from verified_before. An ordinary stop with no pending effect can be resumed by the operator via `skyvektor native resume`. This does not retry the action.

For simulation run the lost-reply and unresolved suites with skyvektor-test. The first can verify an attributable effect with zero new calls. The second must remain uncertain. Neither resolves a live incident. Use amk-handoff for an authorized transfer of the next read-only check.
