"""Exercise real processes against one disposable SQLite log."""
from contextlib import ExitStack
import os
from pathlib import Path
import select
import sqlite3
import subprocess
import tempfile
import time

PROJECT = Path(__file__).resolve().parent
CLI = PROJECT.parents[1] / "coworkers/bin/rbel"


def stop(proc):
    if proc.poll() is None:
        proc.kill()
    proc.wait(timeout=10)
    proc.stdin.close()
    proc.stdout.close()


def line(proc):
    if not select.select([proc.stdout], [], [], 90)[0]:
        raise TimeoutError(proc.args)
    data = proc.stdout.readline()
    assert data, (proc.args, proc.poll())
    return data.decode().rstrip()


def send(proc, form):
    proc.stdin.write((form + "\n").encode())
    proc.stdin.flush()
    return line(proc)


def exercise(root, stack):
    path = root / "shared.sqlite"
    # Pay the cold host build cost outside the worker readiness timeout.
    subprocess.run([CLI, "run", PROJECT, "console"], stdin=subprocess.DEVNULL,
                   env=dict(os.environ, RBEL_LOG=str(root / "warmup.sqlite")),
                   check=True, timeout=600)

    def start(role):
        proc = subprocess.Popen([CLI, "run", PROJECT, role], stdin=subprocess.PIPE,
                                stdout=subprocess.PIPE, bufsize=0,
                                env=dict(os.environ, RBEL_LOG=str(path)))
        stack.callback(stop, proc)
        if role != "console":
            assert line(proc) == role + " ready"
        return proc

    # Stop after post--message returns and before admission.
    crash = start("console")
    assert send(crash, r"""(do (def runner/admit args (do (rbel/write-text (append "staged" (list \lf)) rbel/stdout) (rbel/read-line rbel/stdin))) (submit 'echo "lost"))""") == "staged"
    stop(crash)
    console = start("console")
    assert send(console, "(history)") == "=> nil"
    print("Interrupted admission exposed no partial message", flush=True)

    echo = start("echo")
    mirror = start("mirror")
    stop(echo)
    work = send(console, """(submit 'echo "hello")""")
    assert "response" in work, work
    assert send(console, """(ask 'mirror "abc")""") == '=> "cba"'
    echo = start("echo")
    assert send(console, f"(runner/wait-for runner/owner '{work[3:]})") == '=> "HELLO"'
    stop(echo)
    expected = '(console "hello") (console "abc") (mirror "cba") (echo "HELLO")'
    assert send(console, "(history)") == f"=> ({expected})"
    print("Mirror stayed live and Echo recovered the queued request", flush=True)

    stop(mirror)
    echo = start("echo")
    with sqlite3.connect(path) as db:
        def head():
            return db.execute("SELECT max(position) FROM log").fetchone()[0]

        before = head()
        parent = send(console, """(submit 'echo "?abc")""")
        deadline = time.monotonic() + 60
        while head() < before + 2:
            assert echo.poll() is None and time.monotonic() < deadline
            time.sleep(.05)
        stop(echo)
    db.close()
    mirror = start("mirror")
    echo = start("echo")
    assert send(console, f"(runner/wait-for runner/owner '{parent[3:]})") == '=> "CBA?"'
    expected += ' (console "?abc") (mirror "cba?") (echo "CBA?")'
    assert send(console, "(history)") == f"=> ({expected})"
    assert echo.poll() is None and mirror.poll() is None
    print("Restarted delegation returned one child reply and one parent reply", flush=True)

    # Force an obsolete append. Another console commits while this one
    # holds a staged post. Its retry must allocate a new checkpoint.
    stop(echo)
    stop(mirror)
    rival = start("console")
    gate = r"""(do (set admit runner/admit paused nil)
      (def runner/admit (name key post)
        (unless paused
          (set paused t)
          (rbel/write-text (append "paused" (list \lf)) rbel/stdout)
          (rbel/read-line rbel/stdin))
        (admit name key post))
      (submit 'echo "second"))"""
    assert send(rival, gate.replace("\n", " ")) == "paused"
    first = send(console, """(submit 'mirror "first")""")
    second = send(rival, "continue")
    assert "response" in first and "response" in second and first != second
    assert send(console, "(history)") == f'=> ({expected} (console "first") (console "second"))'
    print("Competing writer retried with a distinct request", flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable assertions")
    with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
        exercise(Path(tmp), stack)
