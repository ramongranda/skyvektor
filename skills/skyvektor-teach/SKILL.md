---
name: skyvektor-teach
description: "Draft a SkyVektor mock test from an explicit semantic demo. Use when asked to teach a repeatable checkout example."
---

# SkyVektor teaching

Explain the supported demonstration first. `skyvektor teach --fixture` consumes start, add and stop on separate lines. Enter cancel instead of the next event to discard. No global recording, real form input or desktop capture is supported.

For an explicitly requested offline example run `printf 'start\nadd\nstop\n' | skyvektor teach --fixture`. Inspect the review_required result and both positive and refusal drafts. Validate them on fresh mocks with skyvektor-test. Check one effect on a reordered fixture and no action on ambiguity. A cancellation must return no draft.

Present a diff for human review. Keep drafts out of active skill directories. One demonstration supplies neither independent recipe evidence nor a native grant. Use ECC ai-regression-testing when available for corrections.

For authorized recurring mock observations in a bound checkout, use `python3 tools/observe.py SUITE --source SOURCE --op UUID` with a stable non-sensitive origin label and one UUID per attempt. Reuse the UUID on identical retry. Never manufacture independent sources. A failed assertion counts against the workflow. Use amk-learn to review `skill_proposal` or `amk patterns` and draft privately. No registry entry, native action or automatic installation is needed.
