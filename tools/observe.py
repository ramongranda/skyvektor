"""Opt-in AMK observations for typed mock suites, including unregistered ones."""

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target/debug/skyvektor"
ACTIONS = {
    "inspect",
    "repeat_previous_request",
    "check_status",
    "reconcile",
    "check_spanish_input",
}


def describe(raw):
    suite = tomllib.loads(raw.decode())
    test, steps = suite["test"], suite["step"]
    if (
        test["sandbox"] != "mock"
        or test["app"] != "checkout_fixture"
        or not 2 <= len(steps) <= 32
    ):
        raise ValueError("unsupported suite")
    labels, controls = [], []
    for step in steps:
        action = step["action"]
        if action == "invoke" and step["mode"] in ("preview", "execute"):
            labels.append("invoke-" + step["mode"])
        elif action in ACTIONS:
            labels.append(action.replace("_", "-"))
        else:
            raise ValueError("unsupported step")
        if not step.get("expect"):
            raise ValueError("missing assertion")
        # Observation-only steps remain in the ordered labels. They have no selector.
        if action in {"inspect", "check_status"}:
            continue
        controls.append(
            {k: step.get(k) for k in ("target", "layout", "field", "mock_consent")}
        )
    # Assertions are intentionally excluded so a mismatch blocks the same workflow.
    context = [test.get(k) for k in ("profile", "scenario", "attribution")]
    digest = hashlib.sha256(
        json.dumps([context, controls], sort_keys=True).encode()
    ).hexdigest()
    return {"context": "skyvektor-" + digest[:24], "steps": labels}


def observe(root, path, source, op, env=None):
    if not re.fullmatch(r"[a-z][a-z0-9.-]{1,63}", source):
        raise ValueError("invalid source identifier")
    op = str(uuid.UUID(op))
    path = (root / path).resolve(strict=True)
    relative = path.relative_to(root)
    if (
        not path.is_file()
        or not path.name.endswith(".skytest.toml")
        or path.stat().st_size > 65536
    ):
        raise ValueError("invalid suite")
    raw = path.read_bytes()
    workflow = describe(raw)
    run = subprocess.run(
        [BINARY, "test", "run", path],
        cwd=root,
        env=env,
        capture_output=True,
        timeout=15,
        check=False,
    )
    report = json.loads(run.stdout)
    if path.read_bytes() != raw:
        raise ValueError("suite changed")
    if (
        run.returncode == 0
        and report["status"] == "passed"
        and len(report["steps"]) == len(workflow["steps"])
    ):
        workflow["outcome"] = "verified"
    elif run.returncode == 1 and report["status"] == "failed" and "observed" in report:
        workflow["outcome"] = "failed"
    else:
        raise ValueError("incomplete test")
    data = {
        "key": "workflow." + op,
        "op": op,
        "source": source,
        "kind": "observation",
        "files": [relative.as_posix()],
        "text": "SkyVektor mock assertions " + report["status"],
        "reason": "Check recurring mock workflows",
        "workflow": workflow,
    }
    result = json.loads(
        subprocess.run(
            ["amk", "record"],
            cwd=root,
            env=env,
            input=json.dumps(data),
            text=True,
            capture_output=True,
            check=True,
            timeout=120,
        ).stdout
    )
    if result["status"] not in ("created", "unchanged"):
        raise ValueError("record rejected")
    return {
        "test": report["status"],
        "record": result["status"],
        "op": op,
        **{k: result[k] for k in ("skill_proposal", "pattern_status") if k in result},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suite")
    parser.add_argument("--source", required=True)
    parser.add_argument("--op", required=True, type=uuid.UUID)
    args = parser.parse_args()
    try:
        result = observe(ROOT, args.suite, args.source, str(args.op))
    except (
        ValueError,
        KeyError,
        TypeError,
        AttributeError,
        OSError,
        subprocess.SubprocessError,
    ):
        print(json.dumps({"status": "unavailable", "op": str(args.op)}))
        return 2
    print(json.dumps(result))
    return int(result["test"] != "passed")


if __name__ == "__main__":
    sys.exit(main())
