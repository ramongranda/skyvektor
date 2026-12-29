"""Mutate observed mock reports to verify that the recommendation fails closed."""

import json
import subprocess
import unittest

from review import ROOT, verify


def suite(name):
    result = subprocess.check_output(
        [
            ROOT / "target/debug/skyvektor",
            "test",
            "run",
            ROOT / "examples" / (name + ".skytest.toml"),
        ],
        timeout=5,
    )
    return json.loads(result)["steps"]


class ReviewTests(unittest.TestCase):
    def test_all_controls(self):
        verify(suite)

    def test_reject_faults(self):
        for case, index, field, value in (
            ("checkout", 4, "dispatches", 1),
            ("ambiguous", 0, "status", "preview"),
            ("lost-reply", 1, "counter", 2),
            ("unresolved", 1, "status", "verified"),
        ):
            with self.subTest(case=case):

                def faulty(name, case=case, index=index, field=field, value=value):
                    steps = suite(name)
                    if name == case:
                        steps[index][field] = value
                    return steps

                with self.assertRaises(ValueError):
                    verify(faulty)

    def test_missing_check(self):
        with self.assertRaises(ValueError):
            verify(lambda name: [] if name == "unresolved" else suite(name))


if __name__ == "__main__":
    unittest.main()
