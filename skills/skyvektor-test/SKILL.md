---
name: skyvektor-test
description: "Run typed SkyVektor mock suites and JUnit reports. Use for offline regression tests, CI failures and comparing mock workflow variants before editing a skill. Compare inspection sequences and verify refusal behavior across mock suites."
---

# SkyVektor tests

Work from the SkyVektor checkout or extracted preview. Run `skyvektor test run examples/checkout.skytest.toml`. Expect one verified dispatch, a duplicate with zero new calls and a payment handoff. Append `--junit` for XML and check the exit code.

Run the same command with ambiguous, lost-reply, unresolved and spanish in place of checkout. Require zero calls during recovery and refusal. Missing attribution stays outcome_unknown. Spanish exercises synthetic composition and layout refusal only.

For a new case use an isolated copy with sandbox mock, typed selectors, a finite deadline, exact dispatch counts and a negative assertion. Verify a deliberately wrong count fails. Never interpret note text as test code. Use ECC rust-testing when changing the runner. Report simulated coverage separately from native checks.

<!-- amk-context: skyvektor-* -->

For recurring mock workflows flagged by AMK, compare both sequences against the typed suite. Preserve required inspections and refusal checks. Explain the amk-learn handoff for private review and compare skill trials before proposing an edit. Run each case on a fresh fixture, check exact dispatch counts and fail if either variant weakens a refusal.
