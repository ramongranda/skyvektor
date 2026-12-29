# Proposed architecture

[Plan](../PLAN.md) · [Technical review](review.md) · [Acceptance tests](acceptance.md)

These are proposals for the first implementation. Each decision below has a test that can change it. Record the chosen alternative and evidence when the corresponding milestone closes.

## 1. One service owns desktop effects

An agent host can launch its own stdio process. A lock inside each process would allow several simultaneous writers. Once native actions exist, start one broker per interactive user and desktop session. Every local client goes through it, including CLI commands and test runs.

```mermaid
flowchart LR
    CLI[CLI] --> B[User session broker]
    MCP[MCP stdio adapters] --> B
    T[Test runner] --> B
    B --> R[Scoped inspection]
    R --> P[Policy and preconditions]
    P -->|Preview or denial| O[Redacted result]
    P -->|Eligible action| H[Local human decision]
    H -->|Allow once| W[Exclusive writer]
    S[Independent stop] --> W
    W --> V[Verify fresh state]
    V --> O
```

The domain library owns typed requests, policy, results and testable state transitions. OS adapters implement observation and invocation behind separate interfaces. Only the broker can construct a short-lived write permit. A native accessibility action has the same effect boundary as a generated keystroke. The mock can run in process with no native adapter linked.

Use a user-owned runtime directory and restricted Unix socket or a local Windows named pipe with a user-specific ACL. Check the peer and interactive session, reject remote endpoints and prevent duplicate brokers. Validate the caller's scope on every request. A client label, process name or environment variable grants no rights. Consider same-user applications capable of imitating agent clients. This design cannot protect a compromised user session.

**Trade-off** — Another process adds lifecycle and recovery work. It also makes exclusion testable across independent clients. A shared library alone suffices for the mock. Before opening native writes, run A07 and A14 from [the matrix](acceptance.md#behavioral-cases).

## 2. Scope control references to one observation

`inspect` returns a bounded list for a locally authorized window. Resolve password metadata before reading any name, description, text or value. Omit sensitive or uncertain branches. Return only permitted labels, marked as untrusted. Avoid raw values, screenshots, clipboard and document text. Treat all accessible text as data, including instructions displayed by the fixture.

An example of the proposed domain response is shown below. Handles are synthetic.

```json
{
  "snapshot_id": "snap_41",
  "controls": [
    {"control_id": 12, "role": "button", "untrusted_ui_content": {"name": "Add to cart"}},
    {"control_id": 13, "role": "button", "untrusted_ui_content": {"name": "Pay"}}
  ]
}
```

The broker maps `snapshot_id` to the caller scope, desktop, process instance, window, tree generation, expiry and control map. An integer alone cannot identify a control. Invalidate references when the tree, focus, active modal, session or policy changes. If the broker opens its own consent dialog, invalidate public handles and retain only the pending operation internally. On return, independently re-resolve the original target and require the same application, window, control, policy and preconditions. Refuse any unexpected focus transition or ambiguous match. Never choose a nearby control automatically.

The [act request schema](../contracts/act.schema.json) describes the client's entire authority to **request** an invocation. The following preview leaves the application untouched.

```json
{
  "operation_id": "preview_01",
  "mode": "preview",
  "action": "invoke",
  "target": {"snapshot_id": "snap_41", "control_id": 12}
}
```

| Local profile | Inspect | Preview | Execute |
| --- | --- | --- | --- |
| `readonly` | Authorized window only | Denied | Denied |
| `dry_run` (default) | Authorized window only | Evaluate and show the proposed effect | Denied |
| `supervised` | Authorized window only | Same as dry run | One eligible action after local approval |

Use an empty allowlist initially. Treat an unknown profile or malformed configuration as a startup failure. Only the operator can enable a profile or authorize a target. A request to execute after a preview is a separate operation with a fresh ID. UI identity, sensitivity, policy version, agent identity, audit fields, lease and approval are server-owned. Reject undeclared fields.

**Trade-off** — Re-inspecting after a change costs a round trip. It prevents reference reuse after navigation. A visual hash can help schedule a read but cannot establish identity or prove an effect.

## 3. Separate permission, dispatch and outcome

1. **Validate.** Bound the input, resolve the caller and check duplicate operations before looking up a live reference. Scope the operation ledger by broker session and authorized caller. Reusing an ID with changed arguments is a conflict. An exact completed retry returns `duplicate` and its prior outcome, with no new dispatch. A pending retry observes the same pending operation. Keep consumed keys for at least the lifetime of every associated handle and grant. Require a fresh inspection after a broker restart.
2. **Evaluate.** Fetch fresh target metadata and apply the local profile, allowlist and action rules. The fixture policy maps Add to cart to a counter increment of exactly one. Unknown effects are denied. Pay returns a terminal `approval_required` handoff with no grant, resumption or payment handler.
3. **Request approval.** Show the person the application, window, intended change and action in a trusted local surface. Keep consent out of the model's control. Bind a one-use grant to the operation, normalized arguments, caller, target generation, expected effect, policy revision and expiry. Hold no writer while waiting. Cancellation, changed state or expiry voids the grant.
4. **Commit to one attempt.** Acquire the exclusive permit or return `busy`. Revalidate the target, approval, stop state and permissions. Record a minimal durable intent before any effect. If that fails, deny the action. Serialize grant consumption and the final stop check with dispatch admission. The driver accepts only a valid internal permit.
5. **Observe.** Invoke once. Re-read the pinned application under a deadline. Report `verified` only after the expected transition. When dispatch may have occurred and the result cannot be established, report `outcome_unknown`. Invalidate old handles, preserve the unresolved intent and prohibit automatic replay. A missing final audit record also suspends further writes.
6. **Recover.** Stop immediately closes admission, cancels pending grants and discards queued work. Keep exclusion while any earlier native call could still act. Reconcile unresolved intents on restart before enabling writes. Require a fresh observation and explicit operator resume. Escalate an unresolved outcome to the person. A timeout cannot undo a dispatched operation.

Allow only broker-generated identifiers, timestamps, action class, bounded reason codes, durations and outcome in the local journal. Keep the journal user-only, rotate it, define retention and preserve unresolved entries until reconciliation. Keep raw labels, payloads, approval state, audio, images and secrets out of logs, traces and reports. The journal supports recovery. An append-only file on a user-controlled machine provides no independent proof of integrity.

**Trade-off** — Local consent and reconciliation reduce throughput. A blind retry could apply an effect twice. Test real cancellation, audit failure and a late provider return before enabling writes.

## How memory and engineering tools enter the workflow

The coding client consults [AMK](amk-ecc.md#use-the-existing-amk-installation) for scoped evidence and applies an [ECC workflow](amk-ecc.md#ecc-workflows) while developing or reviewing a test. It submits ordinary typed SkyVektor requests. Neither dependency belongs in the writer, the cancellation path or the desktop protocol. The existing act schema remains closed. Requests carrying note contents, skill names or inherited approval fields are invalid.

Extend `inspect` for a locally authorized target with a proposed `write_status` value of `clear`, `unresolved` or `operator_required`. This field reveals no prior caller, action, identifier or history. `clear` means only that no unresolved effect blocks the target. An absent status cannot clear a pending operation. The broker enforces the block across clients and new IDs. Only the originating principal or a trusted local operator can reconcile a particular operation. A new client may request that review without learning its details. If the broker cannot safely establish scope, withhold target details and require the operator.

The AMK write UUID deduplicates memory updates. The SkyVektor operation ID identifies a desktop intent. The JSON-RPC ID correlates one transport request. Never substitute one for another. [Cross-client recovery](learning.md#5-resume-across-clients-without-repeating-work) consults the broker even when an agent supplies a different operation ID.

## Protocol boundary

Use the [Rust SDK](https://github.com/modelcontextprotocol/rust-sdk/discussions/969) behind a thin adapter. Pin a compatible release after the build and wire tests. Keep MCP metadata and client configuration outside the domain schema.

| Topic | Proposed contract |
| --- | --- |
| [Modern MCP](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) | Support `server/discover` and direct first calls. Validate version, client info and capabilities in request `_meta`. Return `-32022` with supported versions for an unsupported revision. |
| [Legacy MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) | Exercise the `initialize` and `notifications/initialized` sequence separately for clients that need it. Never advertise modern features just because initialization succeeds. |
| [Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) | Expose `skyvektor_doctor`, `skyvektor_inspect`, `skyvektor_act` and `skyvektor_stop` as supported. Use declared schemas, structured results and consistent text for older clients. Separate malformed protocol requests from tool errors. Modern final results use `resultType = complete`. |
| [Interactive requests](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/mrtr) | For compatible clients, a multi round-trip request may return `resultType = input_required`, negotiated `inputRequests` and opaque `requestState`. On retry require a new RPC ID, the same domain operation, intact state and a matching pending challenge. Recheck local consent before dispatch. A client response alone never authorizes dispatch. Without compatible interaction, return a final handoff with no effect. |
| [Caching](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/caching) | For complete modern discovery and tool listings start with `ttlMs = 0` and `cacheScope = private`. Keep UI freshness separate from catalog caching. Never cache approval exchanges or replay a tool call from a cache. |
| [Standard I/O](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) | Parse bounded messages. Handle `notifications/cancelled` by request ID and send no further messages for that request. Reconcile any possible side effect internally. On EOF revoke that connection's pending work. Keep the local stop path independent of this stream. |

**Trade-off** — Supporting two wire formats expands the test matrix. Ship only tested combinations. Defer HTTP, remote workers and frame streaming until there is an independently reviewed use case.
