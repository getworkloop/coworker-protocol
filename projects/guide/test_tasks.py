"""Crash after committing a task but before the worker can acknowledge it."""
from contextlib import ExitStack, closing
import os
from pathlib import Path
import select
import sqlite3
import subprocess
import tempfile

PROJECT = Path(__file__).resolve().parent
CLI = PROJECT.parents[1] / "coworkers/bin/rbel"
QUESTION = "Please create a task to buy milk"

with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    root = Path(tmp)
    env = dict(os.environ, RBEL_LOG=str(root / "test.sqlite"))
    model = env.pop("RBEL_MODEL", None)
    # Pay the cold host build cost outside the worker readiness timeout.
    subprocess.run([CLI, "run", PROJECT, "console"], stdin=subprocess.DEVNULL,
                   env=dict(env, RBEL_LOG=str(root / "warmup.sqlite")),
                   check=True, timeout=600)
    if not model:
        fixture = root / "model"
        fixture.write_text("""#!/usr/bin/env python3
import json, sys
assert json.load(sys.stdin) == ["Please create a task to buy milk"]
print('["task", "buy milk"]')
""")
        fixture.chmod(0o700)
        model = str(fixture)

    # Only the first Tasks process pauses, after the real write returns.
    (root / "cwr.rbel.md").write_text((PROJECT / "cwr.rbel.md").read_text() + r"""
```rbel code=pause
(set original-save tasks/save)
(define-function tasks/save (title key)
  (let saved (original-save title key)
    (rbel/write-text (append "saved" (list \lf)) rbel/stdout)
    (rbel/read-line rbel/stdin)
    saved))
```
""")

    def line(proc):
        assert select.select([proc.stdout], [], [], 180)[0], proc.args
        result = proc.stdout.readline().decode().strip()
        assert result, (proc.args, proc.poll())
        return result

    def start(role, project=PROJECT, helper=None):
        proc = stack.enter_context(subprocess.Popen(
            [CLI, "run", project, role], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            bufsize=0, env=dict(env, RBEL_MODEL=helper) if helper else env))
        stack.callback(proc.kill)
        if role != "console":
            assert line(proc) == role + " ready"
        return proc

    console = start("console")

    def query(form):
        console.stdin.write((form + "\n").encode())
        return line(console)

    guide = start("guide", helper=model)
    tasks = start("tasks", root)
    request = query(f"""(submit 'guide "{QUESTION}")""")
    assert request.startswith("=> (guide-graph response "), request
    assert line(tasks) == "saved"
    tasks.kill()
    tasks.wait(timeout=10)
    guide.kill()
    guide.wait(timeout=10)
    assert query("(tasks)") == '=> ("buy milk")'
    assert query("(map (history) first)") == "=> (console)"
    print("Task persisted before either reply", flush=True)

    # Keep the route readable by earlier Guide builds.
    with closing(sqlite3.connect(env["RBEL_LOG"])) as db:
        routes = db.execute("SELECT value FROM records WHERE collection='routes'").fetchall()
    assert routes == [('["task","buy milk"]',)], routes

    # No model is available on recovery. The stored decision must suffice.
    recovered = start("guide")
    start("tasks")
    receipt = '=> "Created task: buy milk"'
    assert query(f"(runner/wait-for runner/owner '{request[3:]})") == receipt
    assert query("(tasks)") == '=> ("buy milk")'
    assert query("(map (history) first)") == "=> (console tasks guide)"
    print("Recovered one task, one Tasks reply and one Guide reply", flush=True)

    recovered.kill()
    recovered.wait(timeout=10)
    start("guide", helper=model)
    assert query(f"""(ask 'guide "{QUESTION}")""") == receipt
    assert query("(tasks)") == '=> ("buy milk" "buy milk")'
    print("A separate request with the same title created a second task")
