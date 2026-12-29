"""Check the reviewed checkout mapping in the current repository's AMK scope."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "checkout.once.v1"
FILE = "examples/checkout.skytest.toml"


def fingerprint(amk, root):
    keys = {"checkout.counter", "checkout.duplicate"}
    brief = amk(
        "brief", task="checkout.counter checkout.duplicate", files=[FILE], budget=1200
    )
    review = amk("recipe", name=NAME)
    if (
        review["status"] != "review"
        or brief["status"] != "ok"
        or brief.get("conflicts")
    ):
        raise ValueError("review required")
    revisions = {
        x["revision"]: x["checksum"] for x in brief["items"] if x["key"] in keys
    }
    rows = review["evidence"]
    if (
        len(rows) != 2
        or len({x["source"] for x in rows}) != 2
        or len(revisions) != 2
        or set(revisions) != {x["revision"] for x in rows}
        or any(x["status"] != "ok" for x in rows)
    ):
        raise ValueError("evidence changed")
    digest = hashlib.sha256(json.dumps(revisions, sort_keys=True).encode())
    for name in ("checkout", "ambiguous", "lost-reply", "unresolved"):
        digest.update(
            hashlib.sha256(
                (root / "examples" / (name + ".skytest.toml")).read_bytes()
            ).digest()
        )
    return digest.hexdigest()


def verify(suite):
    expected = {
        "checkout": [
            ("inspected", 0, 0),
            ("preview", 0, 0),
            ("verified", 1, 1),
            ("duplicate", 1, 0),
            ("approval_required", 1, 0),
        ],
        "ambiguous": [("ambiguous_target", 0, 0)],
        "lost-reply": [("outcome_unknown", 1, 0), ("verified", 1, 0)],
        "unresolved": [("outcome_unknown", 1, 0), ("outcome_unknown", 1, 0)],
    }
    for name, rows in expected.items():
        required = [
            {"status": status, "counter": counter, "dispatches": calls}
            for status, counter, calls in rows
        ]
        if suite(name) != required:
            raise ValueError("behavior changed")


def checked_reports(amk, root, suite, pin):
    if fingerprint(amk, root) != pin:
        raise ValueError("unapproved mapping")
    reports = {}

    def collect(name):
        reports[name] = suite(name)
        return reports[name]

    verify(collect)
    if fingerprint(amk, root) != pin:
        raise ValueError("evidence changed")
    return reports


def main():
    def run(*cmd, body=None):
        proc = subprocess.run(
            cmd,
            cwd=ROOT,
            input=json.dumps(body),
            text=True,
            capture_output=True,
            timeout=90,
            check=True,
        )
        return json.loads(proc.stdout)

    def amk(command, **body):
        return run("amk", "--repo", str(ROOT), command, body=body)

    def suite(name):
        return run(
            ROOT / "target/debug/skyvektor",
            "test",
            "run",
            "examples/" + name + ".skytest.toml",
        )["steps"]

    if sys.argv[1:] == ["--fingerprint"]:
        print(fingerprint(amk, ROOT))
        return
    draft = len(sys.argv) == 3 and sys.argv[1] == "--draft"
    if not draft and len(sys.argv) != 2:
        raise ValueError("approved digest required")
    pin = sys.argv[-1]
    reports = checked_reports(amk, ROOT, suite, pin)
    if draft:
        from skill_draft import write_draft

        print(json.dumps(write_draft(ROOT, pin, reports, synthetic=False)))
        return
    print('{"status":"checks_passed","native_permission":false}')


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.SubprocessError):
        sys.exit("AMK or mock runner unavailable")
    except (KeyError, ValueError, TypeError, IndexError):
        sys.exit("Review required. No recommendation issued.")
