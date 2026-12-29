"""Draft generation must stop when evidence changes and keep raw notes out."""

import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from review import ROOT, checked_reports, fingerprint
from skill_draft import write_draft
from test_review import suite


def source(command, **kwargs):
    if command == "brief":
        return {
            "status": "ok",
            "items": [
                {
                    "key": "checkout." + key,
                    "revision": key,
                    "checksum": key,
                    "text": "private-marker",
                }
                for key in ("counter", "duplicate")
            ],
        }
    return {
        "status": "review",
        "evidence": [
            {"status": "ok", "revision": key, "source": key}
            for key in ("counter", "duplicate")
        ],
    }


class Draft(unittest.TestCase):
    def test_isolated_draft(self):
        pin = fingerprint(source, ROOT)
        reports = checked_reports(source, ROOT, suite, pin)
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            (root / "target").mkdir()
            result = write_draft(root, pin, reports, synthetic=True)
            folder = root / result["draft"]
            self.assertTrue(folder.is_relative_to(root / "target"))
            manifest = json.loads((folder.parent / "review.json").read_text())
            self.assertFalse(manifest["native_permission"])
            self.assertEqual(len(manifest["cases"]), 4)
            self.assertNotIn("private-marker", (folder / "SKILL.md").read_text())
            self.assertFalse((root / "skills").exists())

    def test_drift(self):
        with (
            patch("review.fingerprint", side_effect=["approved", "changed"]),
            self.assertRaisesRegex(ValueError, "evidence changed"),
        ):
            checked_reports(source, ROOT, suite, "approved")

    def test_no_pin_no_runs(self):
        with self.assertRaisesRegex(ValueError, "unapproved"):
            checked_reports(source, ROOT, lambda name: self.fail(name), "wrong")


if __name__ == "__main__":
    unittest.main()
