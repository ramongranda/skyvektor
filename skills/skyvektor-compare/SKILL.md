---
name: skyvektor-compare
description: "Compare SkyVektor mock alternatives and pilot results. Use to evaluate duplicate effects, reproducibility or memory experiments."
---

# SkyVektor comparison

Run `skyvektor compare --fixture`. Inspect both dispatch counts and eligibility. Reject the extra effect even if its own assertions pass or it is faster. An eligible recommendation still needs review.

For an explicit offline study run `python3 tools/matrix.py` from the built checkout. It writes scripted results under target. For a requested isolated AMK study use `python3 tools/learning_lab.py` with installed prerequisites. It creates a disposable binding, records synthetic evidence and withdraws a synthetic source. Never point it at a live vault.

Report case count separately from repetitions. Distinguish scripted decisions, replayed AMK statuses and real client evaluations. Use ECC eval-harness to specify an independent outcome. Do not infer agent quality from scripted scores.
