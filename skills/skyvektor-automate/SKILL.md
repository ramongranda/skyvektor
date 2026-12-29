---
name: skyvektor-automate
description: "Preview SkyVektor actions or explain supervised fixture invocation. Use for one checkout addition and permission handling."
---

# SkyVektor automation

Use skyvektor-inspect within the same MCP connection. For a unique Add button, send `skyvektor_act` a fresh operation ID and the actual observed references. Example shape only.

```json
{"operation_id":"preview_1","action":"invoke","mode":"preview","target":{"snapshot_id":"replace_me","control_id":12}}
```

The CLI equivalent is one JSON line inside `skyvektor act --fixture`. Expect preview and an unchanged counter. MCP execution is disabled. Never fabricate consent or use a mock grant on a native target.

For an explicitly requested native demonstration, explain `skyvektor native invoke` to the operator. They must confirm ADD themselves in their terminal. Never pipe or simulate acceptance. A separate terminal can issue `skyvektor native stop`. Pay, ambiguous targets and arbitrary apps are outside scope. If the reply is lost switch to skyvektor-recover without retrying.
