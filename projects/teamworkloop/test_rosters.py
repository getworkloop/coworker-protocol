"""Exercise distinct two-member Protocol rooms without using live credentials."""

import json
import subprocess
import tempfile
from pathlib import Path

APP = Path(__file__).resolve().parent
BINARY = APP.parent / "rbel-log/target/debug/rbel-log"


def run(db, role, requests):
    return subprocess.run(
        [BINARY, "--project", APP, db, role],
        input="".join(json.dumps(request) + "\n" for request in requests),
        capture_output=True,
        text=True,
        timeout=30,
    )


with tempfile.TemporaryDirectory() as folder:
    for role, owner in [("protocol-prod", "dan"), ("protocol-eng", "randall")]:
        db = Path(folder) / (role + ".sqlite")
        names = [owner, "jose"]
        sends = [["send", name, name, name, 1, 1] for name in names]
        run(db, role, sends).check_returncode()
        assert run(db, "assistant", []).returncode != 0
        result = run(db, role, [["history", name, "", "", 1] for name in names])
        result.check_returncode()
        ready, first, second = map(json.loads, result.stdout.splitlines())
        assert ready == ["ready"]
        assert first == second and [row[1] for row in first] == names
        print(role, "verified both authors, replay and rejection of the default roster")
