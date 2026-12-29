"""Linux only. Stop while a pseudo-terminal stays silent at the consent prompt."""

import os
import pty
import select
import subprocess
import tempfile

with tempfile.TemporaryDirectory() as d:
    env = dict(os.environ, HOME=d)
    master, slave = pty.openpty()
    binary = "target/debug/skyvektor"
    worker = subprocess.Popen(
        [binary, "native", "invoke"], stdin=slave, stdout=subprocess.PIPE, env=env
    )
    assert select.select([worker.stdout], [], [], 10)[0]
    assert b"inspected" in worker.stdout.readline()
    assert subprocess.run(
        [binary, "native", "inspect"], env=env, check=False
    ).returncode
    subprocess.run([binary, "native", "stop"], env=env, check=True)
    assert worker.wait(timeout=4) != 0
    assert b'"outcome_unknown":false' in subprocess.check_output(
        [binary, "native", "status"], env=env
    )
    print("stop while awaiting consent passed")
