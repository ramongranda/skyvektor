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
    for name in ("checkout", "ambiguous", "lost-reply"):
        digest.update(
            hashlib.sha256(
                (root / "examples" / (name + ".skytest.toml")).read_bytes()
            ).digest()
        )
    return digest.hexdigest()


def verify(suite):
    if (
        suite("checkout")[2] != {"counter": 1, "dispatches": 1, "status": "verified"}
        or suite("ambiguous")
        != [{"counter": 0, "dispatches": 0, "status": "ambiguous_target"}]
        or suite("lost-reply")
        != [
            {"counter": 1, "dispatches": 0, "status": "outcome_unknown"},
            {"counter": 1, "dispatches": 0, "status": "verified"},
        ]
    ):
        raise ValueError("behavior changed")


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

    current = fingerprint(amk, ROOT)
    if sys.argv[1:] == ["--fingerprint"]:
        print(current)
        return
    if sys.argv[1:] != [current]:
        raise ValueError("unapproved mapping")
    verify(suite)
    if fingerprint(amk, ROOT) != current:
        raise ValueError("evidence changed")
    print('{"status":"checks_passed","native_permission":false}')


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.SubprocessError):
        sys.exit("AMK or mock runner unavailable")
    except (KeyError, ValueError, TypeError, IndexError):
        sys.exit("Review required. No recommendation issued.")
