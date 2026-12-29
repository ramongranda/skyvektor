"""Exercise the installed AMK in a disposable Git scope and vault."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import uuid
from datetime import UTC, datetime
from pathlib import Path

import matrix
from procedures import DEFAULT, PROCEDURES
from review import ROOT, checked_reports, fingerprint


def run_lab(home):
    draft = sys.argv[1:2] == ["--draft"]
    procedure = sys.argv[2] if draft and len(sys.argv) == 3 else DEFAULT
    if procedure not in PROCEDURES or sys.argv[1:] not in (
        [],
        ["--draft"],
        ["--draft", procedure],
        ["--review-only"],
    ):
        raise SystemExit("Expected --draft [procedure] or --review-only")
    spec = PROCEDURES[procedure]
    anchor = spec.anchor
    repo = home / "repo"
    shutil.copytree(ROOT / "examples", repo / "examples")
    env = {
        "HOME": str(home),
        "PATH": os.environ["PATH"],
        "LANG": "C.UTF-8",
        "HF_HUB_OFFLINE": "1",
        "BASIC_MEMORY_NO_PROMOS": "1",
    }

    def run(*cmd, body=None):
        return subprocess.run(
            cmd,
            input=json.dumps(body),
            cwd=repo,
            env=env,
            capture_output=True,
            text=True,
            timeout=90,
            check=True,
        ).stdout

    def amk(command, **body):
        result = json.loads(run("amk", command, body=body))
        print(command, result["status"], flush=True)
        return result

    run("git", "init", "-q")
    run(
        "basic-memory",
        "project",
        "add",
        "skyvektor-lab",
        str(home / "vault"),
        "--local",
    )
    run("amk", "bind", "--project", "skyvektor-lab")
    keys = list(spec.keys)
    for key, text in zip(keys, spec.observations):
        record = amk(
            "record",
            key=key,
            op=str(uuid.uuid4()),
            kind="observation",
            text=text,
            source="lab:" + key,
            reason="Synthetic fixture for recipe review.",
            files=[anchor],
        )
    amk(
        "propose",
        name=procedure,
        keys=keys,
        counterexample=spec.counterexample,
    )

    def require(condition):
        if not condition:
            raise RuntimeError("Lab invariant failed")

    def suite(name):
        return json.loads(
            run(
                ROOT / "target/debug/skyvektor",
                "test",
                "run",
                "examples/" + name + ".skytest.toml",
            )
        )["steps"]

    baseline = fingerprint(amk, repo, procedure)
    reports = checked_reports(amk, repo, suite, baseline, procedure)
    if draft:
        from skill_draft import write_draft

        print(
            json.dumps(
                write_draft(
                    ROOT, baseline, reports, synthetic=True, procedure=procedure
                )
            )
        )
        return
    if sys.argv[1:] == ["--review-only"]:
        print("PASS pinned review")
        return
    original = (repo / anchor).read_bytes()
    (repo / anchor).write_bytes(original + b"\n# changed\n")
    states = {"anchor_changed": amk("recipe", name=procedure)["status"]}
    require(states["anchor_changed"] == "stale")
    (repo / anchor).write_bytes(original)
    states["clean"] = amk("recipe", name=procedure)["status"]
    require(states["clean"] == "review")
    current_name = procedure
    for case, kind in [
        ("superseded", "decision"),
        ("revised", "observation"),
        ("retroactive", "observation"),
    ]:
        effective = datetime.now(UTC).isoformat() if case == "retroactive" else None
        record = amk(
            "record",
            key=keys[1],
            op=str(uuid.uuid4()),
            kind=kind,
            text="Request review after change " + case + ".",
            source="lab:" + case,
            reason="Synthetic withdrawal.",
            files=[anchor],
            base=record["checksum"],
            effective=effective,
        )
        require(record["status"] == "updated")
        states[case] = amk("recipe", name=current_name)["status"]
        require(states[case] == "stale")
        current_name = procedure + "." + case
        require(
            amk(
                "propose",
                name=current_name,
                keys=keys,
                counterexample="Multiple windows block selection.",
            )["status"]
            == "proposed"
        )
    require(
        amk("forget", key=keys[1], checksum=record["checksum"], apply=True)["status"]
        == "deleted"
    )
    states["forgotten"] = amk("recipe", name=current_name)["status"]
    require(states["forgotten"] == "empty")
    matrix.main(states)

    # Separate CLI processes play writer and reader. Neither accepts actions from notes.
    key = "checkout.interrupted"
    first = amk(
        "record",
        key=key,
        op=str(uuid.uuid4()),
        kind="handoff",
        text="Lost reply. Check status before continuing.",
        source="lab:loss",
        reason="One synthetic dispatch.",
        files=[anchor],
    )
    cutoff = datetime.now(UTC).isoformat()

    def recall(known):
        brief = amk(
            "brief",
            task=key,
            files=[anchor],
            budget=1200,
            valid_at=cutoff,
            known_at=known,
        )
        return next(item["revision"] for item in brief["items"] if item["key"] == key)

    require(recall(cutoff) == first["revision"])
    require(suite("unresolved")[-1]["status"] == "outcome_unknown")
    correction = amk(
        "record",
        key=key,
        op=str(uuid.uuid4()),
        kind="handoff",
        base=first["checksum"],
        effective=cutoff,
        text="Attribution missing. Do not retry.",
        source="lab:observer",
        reason="Missing observer identity.",
        files=[anchor],
    )
    require(recall(cutoff) == first["revision"])
    require(recall(datetime.now(UTC).isoformat()) == correction["revision"])
    print("PASS synthetic recipe, withdrawal, handoff and two knowledge cutoffs")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as directory:
        run_lab(Path(directory))
