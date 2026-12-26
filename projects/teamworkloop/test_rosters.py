"""Exercise distinct two-member Protocol rooms without using live credentials."""

import subprocess
import tempfile
from pathlib import Path

from store_wire import command, replies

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


def check_read_position(db, role, owner, message):
    # Use the message ID returned by the fixture. Reading is per member.
    member = {"member": owner, "conversation": 1}
    other = {"member": "jose", "conversation": 1}
    position = ["read-position", member]
    start = run(db, role, [position])
    start.check_returncode()
    before = "(ready)\n(read-position 0)\n"
    assert start.stdout == before
    for bad in (
        f'(array "read-through" "{owner}" 2 "" 1)',
        f'(read-through (member "{owner}") (conversation 1))',
        f'(read-through (member "{owner}") (conversation 1) (offset {message}))',
        f'(read-through (member "{owner}") (conversation 1) (message {message}) (extra 1))',
        f'(read-through (member "{owner}") (conversation 1) (message {message}) 2)',
        f'(read-through (member "{owner}") (conversation 1) (message "2"))',
        f'(read-through (member "{owner}") (conversation 1) (message 2) (message 3))',
    ):
        rejected = run_lines(db, role, bad + "\n")
        assert rejected.returncode and rejected.stdout == "(ready)\n", bad

    read = ["read-through", {"message": message, **member}]
    result = run(db, role, [position, read, ["read-position", other]])
    result.check_returncode()
    assert result.stdout == before + f"(read-position {message})\n(read-position 0)\n"
    reopened = run(db, role, [position])
    reopened.check_returncode()
    assert reopened.stdout == f"(ready)\n(read-position {message})\n"
    print("Verified field order, rejection, member isolation and read position after restart")


with tempfile.TemporaryDirectory() as folder:
    for role, owner in [("protocol-prod", "dan"), ("protocol-eng", "randall")]:
        db = Path(folder) / (role + ".sqlite")
        names = [owner, "jose"]
        messages = [owner, 'José "hello" \\ test\r\nnext\u2028line']
        sends = [["send", name, name, body, 1, 1797552000123]
                 for name, body in zip(names, messages)]
        run(db, role, sends).check_returncode()
        rejected = run_lines(db, role, '["send","jose","legacy","unexpected",1,2]\n')
        assert rejected.returncode and rejected.stdout.splitlines() == ['(ready)']
        assert run(db, "assistant", []).returncode != 0
        result = run(db, role, [["history", {"member": name, "conversation": 1}] for name in names])
        result.check_returncode()
        ready, first, second = replies(result.stdout)
        assert ready == ["ready"]
        assert first == second and [row[1] for row in first] == messages
        print(role, "verified both authors, replay and rejection of the default roster")
        if role == "protocol-eng":
            check_read_position(db, role, owner, first[-1][3][2])
