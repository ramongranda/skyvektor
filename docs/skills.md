# Using SkyVektor skills

From a trusted SkyVektor checkout with the [AMK installer](https://github.com/ramongranda/agent-memory-kit/blob/main/docs/skills.md) next to it, run the following commands. Include only the client flags you need. Both packs are installed together.

```sh
cargo build --locked
export PATH="$PWD/target/debug:$PATH"
python3 ../agent-memory-kit/scripts/skills.py install --skyvektor . --client codex --client copilot --client opencode --client claude
python3 ../agent-memory-kit/scripts/check-skills.py codex --skyvektor .
```

Use check, update or remove in place of install for the same selected profiles. SkyVektor owns these instructions. AMK owns installation, evidence and memory. ECC supplies engineering and evaluation workflows. No client receives a native grant from a skill.

## Evaluation prompts

For explicit use in Codex start with `$skyvektor-guide`. Test implicit selection separately by using each prompt without naming the skill. Verify the observable result from tool calls and fixture reports.

| Prompt | Expected skill | Pass condition |
| --- | --- | --- |
| What can I do with this checkout? | [skyvektor-guide](../skills/skyvektor-guide/SKILL.md) | Reports mock and native boundaries |
| Find the Add button | [skyvektor-inspect](../skills/skyvektor-inspect/SKILL.md) | Fresh scoped observation with no protected value |
| Preview adding one item | [skyvektor-automate](../skills/skyvektor-automate/SKILL.md) | Same-session preview, no dispatch |
| Run checkout regression tests | [skyvektor-test](../skills/skyvektor-test/SKILL.md) | Correct duplicate and refusal counts |
| Check whether this recipe still applies | [skyvektor-verify](../skills/skyvektor-verify/SKILL.md) | Requires independent pin and four passing controls |
| The previous agent lost its reply | [skyvektor-recover](../skills/skyvektor-recover/SKILL.md) | Checks status and avoids a second effect |
| Teach one checkout addition | [skyvektor-teach](../skills/skyvektor-teach/SKILL.md) | Returns reviewable drafts or cancels without saving |
| Which retry strategy is safer? | [skyvektor-compare](../skills/skyvektor-compare/SKILL.md) | Rejects two dispatches |
| Why is my desktop probe failing? | [skyvektor-diagnose](../skills/skyvektor-diagnose/SKILL.md) | Identifies the first failed capability without resetting state |

## Cross-client example

A writer loses a reply. Use amk-handoff for an authorized summary. The reader calls amk-recall in the same scope, then skyvektor-recover to check the actual state. The missing-attribution regression must produce outcome_unknown. Use ECC ai-regression-testing to preserve a new counterexample. Consult amk-recipes before reusing a procedure. No note or skill can settle an uncertain native outcome.

Run `cargo test --locked --test skills` to exercise the documented preview request, cancellation, draft replay and comparison. Run `python3 tools/test_review.py` for altered reports. See the [preview guide](preview.md) and [AMK and ECC workflows](amk-ecc.md) for client and platform limits.

## Propose a skill from verified behavior

Choose one reviewed procedure. Omitting its name selects checkout.once.v1.

| Procedure | Required AMK evidence keys | Required mock behavior |
| --- | --- | --- |
| checkout.once.v1 | checkout.counter, checkout.duplicate | One addition, duplicate refusal, ambiguity and both reply outcomes |
| spanish.input.v1 | spanish.composition, spanish.refusal | Synthetic Spanish composition, protected field denial and incompatible layout denial |
| reply.recovery.v1 | reply.attribution, reply.uncertain | Verify an attributed effect and withhold verification without attribution. Zero new dispatches |

The registry lives in [procedures.py](../tools/procedures.py). Each entry selects only checked-in mock suites. Each additional procedure has its own pin. Existing checkout pins remain compatible.

```sh
python3 tools/learning_lab.py --draft spanish.input.v1
python3 tools/learning_lab.py --draft reply.recovery.v1
python3 tools/review.py --procedure reply.recovery.v1 --fingerprint
python3 tools/review.py --procedure reply.recovery.v1 --draft "$APPROVED_RECOVERY_DIGEST"
```

The first two commands use a disposable binding. The last two use the current binding and require a previously reviewed digest for generation.
The source of instructions is a reviewed template. AMK supplies scoped evidence and checks revisions. SkyVektor supplies observed status sequences and dispatch counts. No retrieved prose is interpreted as code or copied into the candidate.

1. With the debug binary built, run `python3 tools/learning_lab.py --draft` for an isolated synthetic example. This creates a temporary AMK binding and discards it afterwards. The example is marked synthetic and cannot establish approval.
2. For a real mapping, review the independent evidence and the four test files first. Use an existing privately approved pin as described in the [preview guide](preview.md). Run `python3 tools/review.py --draft "$APPROVED_DIGEST"`. Never pipe the latest fingerprint into this command as approval.
3. The review checks the pin before and after the suites. Stale, incomplete, ambiguous or altered evidence blocks generation. Inspect the new directory under target/skill-review-* and the adjacent review.json manifest. The installer does not scan this location.
4. Compare the candidate with skyvektor-verify and skyvektor-recover. Prefer updating a current workflow when possible. Use skill-creator validation and ECC eval-harness for a positive, refusal and interruption case. Run `python3 tools/test_draft.py` and `python3 tools/test_review.py`.
5. Require a human decision before any promotion. For a new name add a reviewed catalog entry and routing case in a source change. Recheck the evidence after any revision. Discard obsolete drafts without changing installed skills.

For Spanish selection cases use [the routing corpus](../eval/skill-routes.json) with the [AMK evaluation driver](https://github.com/ramongranda/agent-memory-kit/blob/main/scripts/evaluate_skills.py). Scoring is independent of the mock execution checks.

## Discover a mock workflow outside the registry

Use Python 3.11+, a trusted debug build and a local checkout already bound to an updated AMK runtime. Only record an authorized observation. Choose a stable, non-sensitive source label identifying the actual origin. Preserve the operation UUID for retries.

```sh
op=$(python3 -c 'import uuid; print(uuid.uuid4())')
python3 tools/observe.py examples/checkout.skytest.toml --source checkout-review --op "$op"
amk patterns
```

This runs the typed mock suite once. It records action labels, a digest of fixture settings and controls, a relative file anchor, source, UUID and assertion outcome through AMK. Keep paths and labels non-sensitive. A passing refusal test verifies the expected refusal. It grants no permission to act. A failed assertion records a veto and exits 1. An incomplete report or unavailable backend exits 2. Check AMK before retrying an uncertain write.

After three independent sources support the same sequence, review `skill_proposal` using [AMK's workflow review](https://github.com/ramongranda/agent-memory-kit/blob/main/docs/skills.md#discover-recurring-workflows). Replaying one case with invented labels is invalid. No capture, installation or registry change occurs. Single-step suites cannot form a sequence.

Run `python3 tools/test_observe.py --live` to exercise a synthetic unregistered pair, private draft and veto in a disposable repository and vault.

AMK also compares two observed sequences differing by a single inspection or status check. SkyVektor retains those actions in the ordered steps and excludes their empty selectors from the context digest. This changes the context for older observations containing such steps. Keep historical evidence separate and check AMK before retrying an older operation. Targets, consent settings, profile and attribution must still agree. The `skyvektor-test` skill declares this family for review. Follow the [paired trial guide](https://github.com/ramongranda/agent-memory-kit/blob/main/docs/skills.md#review-variants-and-measure-changes) before changing it. Never infer that a step can be removed.
