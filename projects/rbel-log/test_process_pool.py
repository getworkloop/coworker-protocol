"""Exercise real project reader pipes against a disposable, local project."""
import os
from pathlib import Path
import select
import sqlite3
import subprocess
import sys
import tempfile
import time

READER = r"""```rbel code
(namespace nil)
(define-function reply (value)
  (rbel/write-text (append value (list \lf)) rbel/stdout))
(define-function project/open-reader () (reply "(ready)"))
(define-function project/read-turn ()
  (let line (rbel/read-line rbel/stdin)
    (when line
      ; The line reader includes the terminator.
      (if (= line (append "(pin)" (list \lf))) (reply "(pin 7)")
          (= line (append "hold" (list \lf)))
          (do (rbel/write-text (append "parked" (list \lf)) rbel/stderr)
              (rbel/read-line rbel/stdin))
          (rbel/write-text line rbel/stdout))
      t)))
```
"""


def line(stream):
    assert select.select([stream], [], [], 30)[0], "reader stalled"
    return stream.readline().decode().strip()


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def check(binary):
    with tempfile.TemporaryDirectory() as tmp:
        project = Path(tmp)
        (project / "cwr.rbel.md").write_text(READER)
        db = project / "empty.sqlite"
        sqlite3.connect(db).close()
        with subprocess.Popen(
            [binary, "--project-pool", project, db],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            bufsize=0,
        ) as pool:
            try:
                ready = line(pool.stdout).split()
                assert ready[0] == "ready" and len(ready) == 4, ready
                first, second, background = map(int, ready[1:])
                pool.stdin.write(b"1 7 hold\n")
                assert line(pool.stderr) == "parked"
                pool.stdin.write(b"2 7 sibling\n")
                assert line(pool.stdout) == "2 sibling"
                assert alive(first) and alive(second)
                pool.stdin.write(b"cancel 1\n")
                end = time.monotonic() + 10
                while alive(first) and time.monotonic() < end:
                    time.sleep(0.01)
                assert not alive(first) and alive(second) and alive(background)
                # Reuse the caller's ID. The cancelled job must stay silent.
                pool.stdin.write(b"1 6 stale\n")
                assert line(pool.stdout) == "1 busy"
                pool.stdin.write(b"1 7 fresh\n")
                assert line(pool.stdout) == "1 fresh"
                pool.stdin.close()
                assert pool.wait(timeout=15) == 0
                assert pool.stdout.read() == b""
                assert not alive(second) and not alive(background)
            finally:
                if pool.poll() is None:
                    pool.stdin.close()
                    try:
                        pool.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        pool.terminate()
                        pool.wait(timeout=5)
        print("PASS pin mismatch, blocked sibling, cancel, reap, ID reuse and shutdown")


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve())
