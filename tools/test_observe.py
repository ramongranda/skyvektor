"""Run with --live for a disposable real AMK and Basic Memory round trip."""

import json
import os
import subprocess
import sys
import tempfile
import uuid
from pathlib import Path
from unittest.mock import patch

from observe import ROOT, describe, observe

suite = (ROOT / "examples/checkout.skytest.toml").read_text().split("[[step]]")[0:3]
raw = "[[step]]".join(suite).replace("checkout_requires_a_person", "unregistered_pair")
variant = "[[step]]".join([suite[0], suite[1], suite[1], suite[2]])
assert describe(variant.encode())["context"] == describe(raw.encode())["context"]
assert (
    describe(raw.replace("Add to cart", "Pay").encode())["context"]
    != describe(raw.encode())["context"]
)
bad = raw.replace("counter = 0", "counter = 5")
assert describe(raw.encode()) == describe(bad.encode())
assert describe(raw.encode())["steps"] == ["inspect", "invoke-preview"]
assert describe((ROOT / "examples/lost-reply.skytest.toml").read_bytes()) != describe(
    (ROOT / "examples/unresolved.skytest.toml").read_bytes()
)


def check(repo):
    real = subprocess.run
    writes = []

    def intercept(cmd, **kwargs):
        if cmd == ["amk", "record"]:
            writes.append(json.loads(kwargs["input"]))
            return subprocess.CompletedProcess(cmd, 0, '{"status":"created"}')
        return real(cmd, **kwargs)

    path = repo / "custom.skytest.toml"
    with patch("observe.subprocess.run", side_effect=intercept):
        for text, expected in [(raw, "passed"), (bad, "failed")]:
            path.write_text(text)
            assert (
                observe(repo, path, "fixture-a", str(uuid.uuid4()))["test"] == expected
            )
        for invalid in [
            raw.replace('"mock"', '"desktop"'),
            "broken",
            raw.replace('"inspect"', '"unknown"'),
        ]:
            path.write_text(invalid)
            try:
                observe(repo, path, "fixture-b", str(uuid.uuid4()))
            except ValueError:
                continue
            raise AssertionError("invalid test accepted")
    assert [w["workflow"]["outcome"] for w in writes] == ["verified", "failed"]
    assert "Add to cart" not in json.dumps(writes)
    assert "unregistered_pair" not in json.dumps(writes)


def live(repo):
    home = repo.parent
    env = {
        "HOME": str(home),
        "PATH": os.environ["PATH"],
        "LANG": "C.UTF-8",
        "HF_HUB_OFFLINE": "1",
        "BASIC_MEMORY_NO_PROMOS": "1",
    }

    def run(*cmd):
        return subprocess.run(
            cmd,
            env=env,
            cwd=repo,
            capture_output=True,
            check=True,
            text=True,
            timeout=120,
        ).stdout

    run("git", "init", "-q")
    vault = home / "vault"
    vault.mkdir()
    run("basic-memory", "project", "add", "sky-pattern-lab", str(vault), "--local")
    run("amk", "bind", "--project", "sky-pattern-lab")
    owner = repo / "skills/skyvektor-test/SKILL.md"
    owner.parent.mkdir(parents=True)
    owner.write_bytes((ROOT / "skills/skyvektor-test/SKILL.md").read_bytes())
    for i in range(3):
        path = repo / f"case-{i}.skytest.toml"
        path.write_text(
            (variant if i == 2 else raw).replace("unregistered_pair", f"example_{i}")
        )
        result = observe(repo, path, f"synthetic-{i}", str(uuid.uuid4()), env)
        assert ("skill_proposal" in result) == (i == 2)
    assert result["skill_proposal"]["variant"] == [
        "inspect",
        "inspect",
        "invoke-preview",
    ]
    assert result["skill_proposal"]["review_existing"] == ["skyvektor-test"]
    pin = result["skill_proposal"]["pin"]
    draft = json.loads(run("amk", "draft-skill", pin))
    assert draft["status"] == "review_required"
    content = Path(draft["path"]).read_text()
    assert "invoke-preview" in content and "Add to cart" not in content
    owner.write_text(owner.read_text() + "changed")
    assert json.loads(run("amk", "draft-skill", pin))["status"] == "stale"
    path = repo / "negative.skytest.toml"
    path.write_text(bad)
    assert observe(repo, path, "negative", str(uuid.uuid4()), env)["test"] == "failed"
    assert not json.loads(run("amk", "patterns"))["candidates"]
    print("PASS real AMK proposal, draft and failed assertion veto")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        repo = Path(tmp) / "repo"
        repo.mkdir()
        check(repo)
        print("PASS mock observations, privacy and refusal")
        if sys.argv[1:] == ["--live"]:
            live(repo)
