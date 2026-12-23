"""Run Guide, Docs and Console separately. Set RBEL_MODEL for a live test."""
from contextlib import ExitStack
import os
from pathlib import Path
import select
import subprocess
import tempfile

PROJECT = Path(__file__).resolve().parent
CLI = PROJECT.parents[1] / "coworkers/bin/rbel"

with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    env = dict(os.environ, RBEL_LOG=str(Path(tmp) / "guide.sqlite"))
    model = env.pop("RBEL_MODEL", None)
    # Pay the cold host build cost outside the worker readiness timeout.
    subprocess.run([CLI, "run", PROJECT, "console"], stdin=subprocess.DEVNULL,
                   env=dict(env, RBEL_LOG=str(Path(tmp) / "warmup.sqlite")),
                   check=True, timeout=600)
    live = bool(model)
    if not live:
        fixture = Path(tmp) / "model"
        fixture.write_text('''#!/usr/bin/env python3
import json, sys
from pathlib import Path
args = json.load(sys.stdin)
if args == ["invalid reply"]:
    print('["answer",false]')
elif len(args) == 2:
    assert "coworkers/bin/rbel run projects/echo" in args[1]
    assert "Echo demo" in args[0]
    marker = Path(__file__).with_name("interrupted")
    if not marker.exists():
        marker.touch()
        sys.exit(17)
    print(json.dumps(["answer", "coworkers/bin/rbel run projects/echo"]))
elif "Echo demo" in args[0]:
    print('["docs"]')
else:
    print('["answer","Paris"]')
''')
        fixture.chmod(0o700)
        model = str(fixture)

    def start(role, stderr=None):
        worker = stack.enter_context(subprocess.Popen(
            [CLI, "run", PROJECT, role], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=stderr,
            env=dict(env, RBEL_MODEL=model) if role == "guide" else env))
        stack.callback(worker.kill)
        assert select.select([worker.stdout], [], [], 180)[0], role
        assert worker.stdout.readline().decode().strip() == role + " ready"

        return worker

    start("docs")
    if not live:
        invalid = subprocess.run(
            [CLI, "run", PROJECT, "console"], env=dict(env, RBEL_MODEL=model),
            input='(guide/decide "invalid reply")\n', capture_output=True, text=True, timeout=60)
        assert invalid.returncode and "did not match schema" in invalid.stderr, invalid
        failed = start("guide", stderr=subprocess.PIPE)
        request = subprocess.check_output(
            [CLI, "run", PROJECT, "console"], env=env, text=True, timeout=60,
            input="""(submit 'guide "How do I run the Echo demo?")\n""")
        out, err = failed.communicate(timeout=60)
        assert failed.returncode and b"17" in err, (out, err)
        start("guide")
        assert request.startswith("=> (guide-graph response "), request
        recovered = subprocess.check_output(
            [CLI, "run", PROJECT, "console"], env=env, text=True, timeout=60,
            input=f"(runner/wait-for runner/owner '{request[3:].strip()})\n")
        assert 'coworkers/bin/rbel run projects/echo' in recovered, recovered
        expected = "(console docs guide console guide console docs guide)"
    else:
        start("guide")
        expected = "(console guide console docs guide)"

    result = subprocess.run([CLI, "run", PROJECT, "console"], env=env, text=True,
                            input="""(ask 'guide "What is the capital of France?")
(ask 'guide "How do I run the Echo demo in one terminal?")
(map (history) first)
""", stdout=subprocess.PIPE, timeout=120, check=True)
    print(result.stdout)
    assert "Paris" in result.stdout
    assert "coworkers/bin/rbel run projects/echo" in result.stdout
    assert result.stdout.rstrip().endswith("=> " + expected)
