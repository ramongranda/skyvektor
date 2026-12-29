---
name: skyvektor-teach
description: "Draft a SkyVektor mock test from an explicit semantic demo. Use when asked to teach a repeatable checkout example."
---

# SkyVektor teaching

Explain the supported demonstration first. `skyvektor teach --fixture` consumes start, add and stop on separate lines. Enter cancel instead of the next event to discard. No global recording, real form input or desktop capture is supported.

For an explicitly requested offline example run `printf 'start\nadd\nstop\n' | skyvektor teach --fixture`. Inspect the review_required result and both positive and refusal drafts. Validate them on fresh mocks with skyvektor-test. Check one effect on a reordered fixture and no action on ambiguity. A cancellation must return no draft.

Present a diff for human review. Keep drafts out of active skill directories. One demonstration supplies neither independent recipe evidence nor a native grant. Use ECC ai-regression-testing when available for corrections.
