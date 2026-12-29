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
