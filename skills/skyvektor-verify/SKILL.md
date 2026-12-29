---
name: skyvektor-verify
description: "Verify SkyVektor effects and AMK recipe evidence. Use before recommending checkout.once.v1 or reviewing a regression."
---

# SkyVektor verification

Separate dispatch, observed change and attribution. A successful response alone is insufficient. Verify the approved target, counter transition and number of calls. On missing attribution use skyvektor-recover.

For the reviewed mapping use amk-recipes from the intended SkyVektor checkout. Run `python3 tools/review.py --fingerprint` only with the scoped binding available. Compare the digest against a separately reviewed private pin. Never approve a digest by feeding the fresh output straight back. Run `python3 tools/review.py "$APPROVED_DIGEST"` with the existing pin. Block on a missing control, changed source, failed test or unavailable service.

Run `python3 tools/test_review.py` for negative controls. If ECC is installed, `node tools/ecc_replay.cjs` uses the trusted sibling checkout or ECC_ROOT. Verify replay and receipt independently. No result authorizes native input.
