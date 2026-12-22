"""Exercise distinct two-member Protocol rooms without using live credentials."""

import subprocess
import tempfile
from pathlib import Path

from store_wire import command, reply

APP = Path(__file__).resolve().parent
BINARY = APP.parent / "rbel-log/target/debug/rbel-log"


def run_lines(db, role, lines):
    return subprocess.run(
        [BINARY, "--project", APP, db, role],
        input=lines,
        capture_output=True,
        text=True,
        timeout=30,
    )


def run(db, role, requests):
    return run_lines(db, role, "".join(command(request) + "\n" for request in requests))


with tempfile.TemporaryDirectory() as folder:
    for role, owner in [("protocol-prod", "dan"), ("protocol-eng", "randall")]:
        db = Path(folder) / (role + ".sqlite")
        names = [owner, "jose"]
        messages = [owner, 'José "hello" \\ test\r\nnext']
        sends = [["send", name, name, body, 1, 1797552000123]
                 for name, body in zip(names, messages)]
        run(db, role, sends).check_returncode()
        rejected = run_lines(db, role, '["send","jose","legacy","unexpected",1,2]\n')
        assert rejected.returncode and rejected.stdout.splitlines() == ['(array "ready")']
        assert run(db, "assistant", []).returncode != 0
        result = run(db, role, [["history", name, "", "", 1] for name in names])
        result.check_returncode()
        ready, first, second = map(reply, result.stdout.splitlines())
        assert ready == ["ready"]
        assert first == second and [row[1] for row in first] == messages
        print(role, "verified both authors, replay and rejection of the default roster")
