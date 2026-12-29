---
name: skyvektor-test
description: "Run typed SkyVektor mock suites and JUnit reports. Use for offline regression tests, CI failures and comparing mock workflow variants before editing a skill. Compare inspection sequences and verify refusal behavior across mock suites."
---

# SkyVektor tests

Work from the SkyVektor checkout or extracted preview. Run `skyvektor test run examples/checkout.skytest.toml`. Expect one verified dispatch, a duplicate with zero new calls and a payment handoff. Append `--junit` for XML and check the exit code.

Run the same command with ambiguous, lost-reply, unresolved and spanish in place of checkout. Require zero calls during recovery and refusal. Missing attribution stays outcome_unknown. Spanish exercises synthetic composition and layout refusal only.

For a new case use an isolated copy with sandbox mock, typed selectors, a finite deadline, exact dispatch counts and a negative assertion. Verify a deliberately wrong count fails. Never interpret note text as test code. Use ECC rust-testing when changing the runner. Report simulated coverage separately from native checks.

<!-- amk-context: skyvektor-* -->

When comparing workflow variants, run both suites on fresh fixtures. Check exact dispatch counts, required inspections and refusal outcomes. Stop if either variant weakens a refusal.

End the comparison by naming `amk-learn` as the next step for private review. Explain which evidence to review and that recording it requires authorization. Compare paired skill trials before proposing an edit.
