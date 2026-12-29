"""Check the reviewed checkout mapping in the current repository's AMK scope."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path

from procedures import DEFAULT, PROCEDURES

ROOT = Path(__file__).resolve().parents[1]


def fingerprint(amk, root, procedure=DEFAULT):
    spec = PROCEDURES[procedure]
    keys = spec.keys
    brief = amk("brief", task=" ".join(keys), files=[spec.anchor], budget=1200)
    review = amk("recipe", name=procedure)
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
        {x["key"] for x in brief["items"] if x["key"] in keys} != set(keys)
        or len(rows) != 2
        or len({x["source"] for x in rows}) != 2
        or len(revisions) != 2
        or set(revisions) != {x["revision"] for x in rows}
        or any(x["status"] != "ok" for x in rows)
    ):
        raise ValueError("evidence changed")
    digest = hashlib.sha256(json.dumps(revisions, sort_keys=True).encode())
    if procedure != DEFAULT:
        digest.update(procedure.encode())
    for name in spec.cases:
        digest.update(
            hashlib.sha256(
                (root / "examples" / (name + ".skytest.toml")).read_bytes()
            ).digest()
        )
    return digest.hexdigest()


def verify(suite, procedure=DEFAULT):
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
        "spanish": [("verified", 0, 0), ("denied", 0, 0), ("denied", 0, 0)],
    }
    for name in PROCEDURES[procedure].cases:
        rows = expected[name]
        required = [
            {"status": status, "counter": counter, "dispatches": calls}
            for status, counter, calls in rows
        ]
        if suite(name) != required:
            raise ValueError("behavior changed")


def checked_reports(amk, root, suite, pin, procedure=DEFAULT):
    if fingerprint(amk, root, procedure) != pin:
        raise ValueError("unapproved mapping")
    reports = {}

    def collect(name):
        reports[name] = suite(name)
        return reports[name]

    verify(collect, procedure)
    if fingerprint(amk, root, procedure) != pin:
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

    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument("--procedure", choices=PROCEDURES, default=DEFAULT)
    parser.add_argument("--fingerprint", action="store_true")
    parser.add_argument("--draft", action="store_true")
    parser.add_argument("pin", nargs="?")
    args = parser.parse_args()
    if args.fingerprint and not (args.draft or args.pin):
        print(fingerprint(amk, ROOT, args.procedure))
        return
    if not args.pin or args.fingerprint:
        parser.error("Provide a reviewed pin or request a fingerprint separately")
    pin = args.pin
    draft = args.draft
    reports = checked_reports(amk, ROOT, suite, pin, args.procedure)
    if draft:
        from skill_draft import write_draft

        print(
            json.dumps(
                write_draft(
                    ROOT, pin, reports, synthetic=False, procedure=args.procedure
                )
            )
        )
        return
    print('{"status":"checks_passed","native_permission":false}')


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.SubprocessError):
        sys.exit("AMK or mock runner unavailable")
    except (KeyError, ValueError, TypeError, IndexError):
        sys.exit("Review required. No recommendation issued.")
