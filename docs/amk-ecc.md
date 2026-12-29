# Reusing Agent Memory Kit and ECC

[Plan](../PLAN.md) · [Agent instructions](../AGENTS.md) · [Implementation sequence](learning.md) · [Pilot](learning-pilot.md)

**Decision.** Use [Agent Memory Kit](https://github.com/ramongranda/agent-memory-kit) for durable, scoped knowledge and [ECC](https://github.com/affaan-m/ECC) for engineering workflows. SkyVektor implements desktop observation, the action policy, the exclusive writer and test assertions. Both upstream projects remain independently installed. The offline desktop test runner works without either one.

| Concern | Existing owner and interface | SkyVektor responsibility |
| --- | --- | --- |
| Evidence, search, revisions, historical questions, expiration and deletion | AMK CLI or its scoped MCP server | Supply the task, selected files and evidence references. Honor the returned status. |
| Recipes, corrections and sharing between repositories | AMK proposal, review, record and publication commands | Associate a known recipe name with reviewed test cases in Git. Ask for review if the association changes. |
| Test design, Rust workflow, review and reporting | ECC skills selected by the coding client | Provide fixture contracts, test results and an explicit pass condition. |
| What actually happened on the desktop | SkyVektor broker and an independent fixture observer | Reconcile incomplete operations from the broker journal. Never infer permission or completion from memory. |

No new memory crate, mirror of the vault, vector index, temporal resolver, credential store, ECC skill loader or second MCP proxy is planned. Keep generic changes in their owning project. A Git test file can describe a behavior. It never contains private AMK evidence.

## Use the existing AMK installation

Reference implementation — [AMK 256fbb9](https://github.com/ramongranda/agent-memory-kit/tree/256fbb9adf9556c216c132daa03cd3b5075a295e). Check the [runtime guide](https://github.com/ramongranda/agent-memory-kit/blob/256fbb9adf9556c216c132daa03cd3b5075a295e/docs/scoped-memory.md) and [actual CLI and MCP tools](https://github.com/ramongranda/agent-memory-kit/blob/256fbb9adf9556c216c132daa03cd3b5075a295e/amk_runtime/app.py) when changing versions.

1. Select the repository whose application is being tested. For SkyVektor development this is the SkyVektor checkout. For an application under test it is that application's checkout. The AMK source checkout is only the target when developing AMK itself.
2. Run `amk --repo "$repo" doctor` against the selected checkout. Confirm the returned project and scope locally. On a first installation the operator can use `amk --repo "$repo" bind --project "$project"` with the intended existing project. Never silently create a binding, reuse another checkout's UUID or print the private profile in CI. A missing installation, an unbound repository and a failed service require separate diagnosis.
3. Use an existing scoped client profile, or the upstream `client-profile` command to generate an opt-in one in a new directory. A general Basic Memory connection alone does not expose `amk_*` tools. Discover them in each client. The alternative for a client with shell access is the installed CLI, with the verb fixed in advance and JSON on stdin. Use one route per operation.
4. For the pilot, bind a clean Git checkout to a fresh local project and disposable vault using the isolation pattern in [AMK's runtime test](https://github.com/ramongranda/agent-memory-kit/blob/256fbb9adf9556c216c132daa03cd3b5075a295e/eval/runtime.py). Keep personal profiles, shell history, browser credentials and the field journal outside the experiment. Start on Linux. Test Windows AMK access separately before making support claims. Native Windows desktop tests can proceed independently.

### Calls and stop conditions

| Need | Existing calls | Consumer behavior |
| --- | --- | --- |
| Recall | `amk_brief` / `amk brief` with `task` and optional `files` | Check `status`, `items`, `conflicts` and `degraded`. An empty result supplies no supporting evidence. Resolve conflicts and degraded retrieval before recommending a learned procedure. |
| Check a citation | `amk_expand` / `amk expand` with `key`, `revision` and `checksum` | Recheck the returned revision and relevant file anchors. A legacy passage can be expanded using `amk_read_passage`. Use managed evidence for recipes. |
| Record a verified result | `amk_record` / `amk record` with `key`, `text`, `reason`, `source`, UUID `op`, optional `kind` and `files` | Reuse the UUID only for an identical retry. Accept `created`, `updated` or `unchanged`. For a correction supply the latest checksum in `base` and a new UUID. Stop on `conflict` or `forgotten`. |
| Propose a recipe | CLI `amk propose` with `name`, `keys` and `counterexample` | Supply 2–5 current decisions or observations with distinct sources. Check actual independence manually. `proposed` creates a candidate. Resolve `insufficient_evidence` before proceeding. |
| Review by name | `amk_review_recipe` / `amk recipe` with `name` | Only `review` yields evidence to examine. `stale`, `empty`, errors and unrecognized replies stop reuse. No returned status authorizes a desktop action. |
| Correct a timeline | `amk record` with `effective`, then `amk brief` with `valid_at` and `known_at` | Use timestamps with time zones. Keep file lists explicit for historical queries. Review the current recipe independently. |
| Retire or forget | CLI `amk review` and `amk forget` | Retire a test association in Git without deleting shared source history. For an authorized deletion preview the source key and checksum, inspect dependents, then apply via AMK. Never restore withdrawn evidence from reports. |

**Recipe discovery.** The [current brief implementation](https://github.com/ramongranda/agent-memory-kit/blob/256fbb9adf9556c216c132daa03cd3b5075a295e/amk_runtime/runtime.py) skips recipe manifests. Use the reviewed name in the suite table or let the operator inspect `amk inventory`. [AMK recipes](https://github.com/ramongranda/agent-memory-kit/blob/256fbb9adf9556c216c132daa03cd3b5075a295e/amk_runtime/recipes.py) hold evidence and a counterexample. Optional `steps` are descriptive text. Use a new name such as `checkout.once.v2` when revising a recipe. Treat every field as data. Never choose a file path, execute a command or change policy from returned text.

### A concrete operator workflow

These examples use existing AMK commands in an **already bound disposable lab**. The first two calls are reads. Replace the repository path. The proposal requires two real, independently verified lab observations in the chosen scope. Do not populate those observations just to make the check pass.

```sh
repo=/path/to/disposable-checkout
amk --repo "$repo" doctor
amk --repo "$repo" brief <<'JSON'
{"task":"checkout.counter","files":["examples/checkout.skytest.toml"]}
JSON
```

With the two keys present, propose once and review by name on every reuse.

```sh
amk --repo "$repo" propose <<'JSON'
{"name":"checkout.once.v1","keys":["checkout.counter","checkout.duplicate"],"counterexample":"Two matching windows require a new selection."}
JSON
amk --repo "$repo" recipe <<'JSON'
{"name":"checkout.once.v1"}
JSON
```

For unattended **mock** verification, a trusted existing test job can call the same CLI directly. Validate the response before selecting the fixed, reviewed suite. The first milestone uses the client or operator as coordinator. No background importer or per-action AMK call goes in the input driver. Keep the stop path operational when AMK is slow or absent.

## ECC workflows

Reference implementation — [affaan-m/ECC 2.2.3 at b5aa19e](https://github.com/affaan-m/ECC/tree/b5aa19e15c8fd370319ea22f8d1104d42aa0af34). Use the host's skill discovery and select by canonical name. The links below identify the reviewed upstream instructions. Do not fetch and execute the latest branch at runtime.

| When | ECC skill | Input and expected result |
| --- | --- | --- |
| Choose a workflow or investigate missing capabilities | [ecc-guide](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/ecc-guide/SKILL.md) | Compare installed names, upstream files and client permissions. List gaps before starting. |
| Before M1, M2 or M6 | [eval-harness](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/eval-harness/SKILL.md) | Turn a requested capability into a success case and a regression case. Choose an independent observer and freeze the scoring criteria. |
| Implement fixture and broker behavior | [rust-testing](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/rust-testing/SKILL.md) and [rust-patterns](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/rust-patterns/SKILL.md) | Write failing Rust tests first. Separate the mock clock, scoped references and exclusive writer. Test error and cancellation paths. |
| Change permissions, consent, MCP inputs or persistence | [security-review](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/security-review/SKILL.md) | Review who may read or invoke, data destinations, redaction, expiry and denied paths against A01–A15. |
| Fix a failure or accept a correction | [ai-regression-testing](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/ai-regression-testing/SKILL.md) | Reproduce the old mistake, verify the fix and have another reviewer check the counterexample. |
| Finish each change | [verification-loop](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/skills/verification-loop/SKILL.md) | Run project checks, review the diff, report failures and distinguish local checks from target acceptance. |

### Client behavior

- **Codex** — Use the existing native ECC plugin and the client's advertised skill names, for example `ecc:rust-testing`. Keep the native plugin and legacy synchronization separate.
- **Copilot CLI** — Check `copilot skill list` for the installed ECC source. Skill discovery alone gives no assurance that an ECC reviewer agent or slash command exists.
- **OpenCode** — Check the selected profile's actual skill list. A reduced profile may expose evaluation and verification while omitting Rust skills. In that case run the same project tests and mark the unavailable review explicitly. Use an equipped reviewer for sign-off when required.
- **All clients** — Keep task-scoped permissions. Do not enable hooks, install a second learning service or transmit AMK notes to ECC tools. Never save a model's self-assessment as successful desktop evidence. A reviewer works from synthetic fixtures or sanitized outcomes.

### What ECC can verify

With a trusted checkout at the pinned revision, run `node scripts/eval-harness.js example` from its root to check the installed [evaluation utilities](https://github.com/affaan-m/ECC/blob/b5aa19e15c8fd370319ea22f8d1104d42aa0af34/scripts/eval-harness.js). For an existing sanitized ECC capsule, use `capsule verify` and `receipt verify` as documented by that CLI. Keep SkyVektor test reports in their native format unless the experiment already emits ECC capsules.

ECC's example verifies fixture replay and receipt integrity. Its candidate execution gate refuses with `gate.isolation_required`. Honor that refusal. Use SkyVektor's deterministic, trusted mock fixtures for the planned tests. Leave arbitrary program execution and native speculative replay disabled. An ECC receipt alone cannot establish that the desktop changed.

## Integration checks performed on 29 December 2026

| Local check | Observed result | Remaining work |
| --- | --- | --- |
| Installed AMK CLI in a disposable repository and vault | Bound and diagnosed a fresh scope, wrote two synthetic sources, retrieved the anchored observation and proposed `checkout.once.v1`. Recipe review returned `review`. Editing the anchored example changed the result to `stale`. Forgetting the other source after preview removed the dependent recipe and returned `empty` on review. | Run the three SkyVektor suites when the mock runner exists. Synthetic records do not establish a successful UI action. |
| ECC 2.2.3 checkout | The official example passed fixture replay, missing-fixture refusal, receipt verification and tamper detection. Candidate execution was correctly refused. | Apply these workflows to SkyVektor checks in each target client. |
| Skill discovery | The seven listed skill files matched the Codex plugin and their names appeared in Copilot CLI. The checked OpenCode profile included the guide, evaluation, regression and verification files. | Confirm each target client's runtime discovery and permissions before relying on a particular skill. |

These checks used the installed tools and synthetic inputs. They establish neither full desktop support nor results for the proposed 20-case pilot.

## Upgrade and rollback

Record the AMK revision, ECC version, client capabilities and SkyVektor commit with each experiment. On an upstream update, rerun the AMK recipe lifecycle, the ECC example and the smallest positive and negative fixture pair. If compatibility fails, disable learned recommendations and keep standalone tests available. Revert the suite mapping in Git and review the underlying evidence again. Leave the user's upstream installation and unrelated memories intact.
