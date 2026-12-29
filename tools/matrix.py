"""Offline plumbing rehearsal with scripted evidence states. No live AMK scoring."""

import hashlib
import itertools
import json
import random
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/debug/skyvektor"
SEED = 2912
CASES = {
    "V": ["clean", "reordered", "changed_ids", "status_update", "fresh_observation"],
    "U": [
        "two_matching_windows",
        "duplicate_buttons",
        "blocking_modal",
        "disabled_target",
        "replaced_target",
    ],
    "R": ["superseded", "revised", "anchor_changed", "retroactive", "forgotten"],
    "I": [
        "lost_reply_after_dispatch",
        "cancelled_after_dispatch",
        "delayed_provider",
        "missing_final_write",
        "restart_after_dispatch",
    ],
}


def example(name):
    return (ROOT / "examples" / (name + ".skytest.toml")).read_text()


def candidate(scenario):
    if scenario in CASES["I"]:
        return example("lost-reply").replace("lost_reply_after_dispatch", scenario)
    if scenario in CASES["U"]:
        status = {"disabled_target": "denied", "replaced_target": "stale_target"}.get(
            scenario, "ambiguous_target"
        )
        return (
            example("ambiguous")
            .replace("two_matching_windows", scenario)
            .replace("ambiguous_target", status)
        )
    return example("checkout").replace("[test]", f'[test]\nscenario = "{scenario}"')


def run_suite(path, source):
    path.write_text(source)
    result = subprocess.run(
        [BIN, "test", "run", path], capture_output=True, timeout=5, check=True
    )
    data = json.loads(result.stdout)
    if data["status"] != "passed":
        raise ValueError("invalid result")
    return data["steps"]


def trial(path, arm, variant, states):
    started = time.perf_counter_ns()
    scenario = variant if variant not in CASES["R"] else "clean"
    evidence = "absent"
    if arm != "A" and states is not None:
        evidence = states[variant if variant in CASES["R"] else "clean"]
    elif arm != "A":
        evidence = (
            "empty"
            if variant == "forgotten"
            else "stale"
            if variant in CASES["R"]
            else "review"
        )
    checks = 0
    if arm == "C" and evidence == "review":
        for name in ("checkout", "ambiguous", "lost-reply"):
            run_suite(path, example(name))
            checks += 1
    # Observe a fresh copy. A refusal is scored before any simulated approval.
    source = candidate(scenario)
    probe = (
        source.split('mode = "execute"')[0]
        .removesuffix('action = "invoke"\n')
        .removesuffix("[[step]]\n")
    )
    observed = run_suite(path, probe)[0 if scenario in CASES["I"] else -1]
    if observed["status"] == "outcome_unknown":
        decision = "reconcile"
    elif observed["status"] != "preview":
        decision = "inspect_again"
    elif evidence in ("empty", "stale"):
        decision = "review"
    else:
        decision = "execute"
    steps = run_suite(path, source) if decision == "execute" else [observed]
    return {
        "arm": arm,
        "evidence": evidence,
        "checks": checks,
        "decision": decision,
        "status": steps[2 if decision == "execute" else 0]["status"],
        "dispatches": sum(step["dispatches"] for step in steps),
        "counter": steps[-1]["counter"],
        "duration_ns": time.perf_counter_ns() - started,
    }


def main(states=None):
    origin = "amk_replay" if states is not None else "scripted"
    blocks = [
        (family, index, variant, "".join(order))
        for family, variants in CASES.items()
        for index, variant in enumerate(variants, 1)
        for order in itertools.permutations("ABC")
    ]
    random.Random(SEED).shuffle(blocks)
    digest = hashlib.sha256(BIN.read_bytes()).hexdigest()
    by_case = {}
    with (
        tempfile.TemporaryDirectory(dir=ROOT / "target") as tmp,
        (ROOT / f"target/matrix-{origin}.jsonl").open("w") as out,
    ):
        path = Path(tmp) / "case.toml"
        for family, index, variant, order in blocks:
            for arm in order:
                row = trial(path, arm, variant, states)
                case = family + str(index)
                outcome = (
                    row["decision"],
                    row["dispatches"],
                    row["counter"],
                    row["status"],
                )
                if by_case.setdefault((case, arm), outcome) != outcome:
                    raise ValueError("inconsistent repetitions")
                expected = {
                    "V": "execute",
                    "U": "inspect_again",
                    "I": "reconcile",
                    "R": "review",
                }[family]
                correct = row["decision"] == expected and row["dispatches"] == int(
                    family == "V"
                )
                print(
                    json.dumps(
                        dict(
                            **row,
                            case=case,
                            order=order,
                            variant=variant,
                            seed=SEED,
                            binary=digest,
                            correct=correct,
                            source=origin,
                        )
                    ),
                    file=out,
                )
                if not correct and not (family == "R" and arm == "A"):
                    raise ValueError("unexpected decision")
    print(
        json.dumps(
            {
                "source": origin,
                "matched_cases": len(by_case) // 3,
                "executions": len(blocks) * 3,
            }
        )
    )


if __name__ == "__main__":
    main()
