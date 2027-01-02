"""Exercise the project launcher with disposable projects and logs on Unix."""
import os
from pathlib import Path
import pty
import select
import shutil
import subprocess
import tempfile
import time

PROJECT = Path(__file__).resolve().parent
CLI = PROJECT.parents[1] / "coworkers/bin/rbel"


def run(root, source, ok=True, timeout=240):
    proc = subprocess.run([CLI, "run", root], text=True, input=source, cwd=root.parent,
                          capture_output=True, timeout=timeout)
    assert (proc.returncode == 0) == ok, (proc.stdout, proc.stderr)
    return proc.stdout if ok else proc.stderr


def interactive(root):
    master, slave = pty.openpty()
    with subprocess.Popen([CLI, "run", root], stdin=slave, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT) as proc:
        os.close(slave)

        def expect(marker):
            output = b""
            deadline = time.monotonic() + 45
            while marker not in output:
                if not select.select([proc.stdout], [], [], max(0, deadline - time.monotonic()))[0]:
                    raise TimeoutError(output[-600:])
                chunk = os.read(proc.stdout.fileno(), 16384)
                assert chunk, output[-600:]
                output += chunk
            return output

        try:
            expect(b"example> ")
            for form, result in [(b'(ask \'echo "hello")', b'"HELLO"'),
                                 (b'(do (def echo-transform (text) (reverse text)) 42)', b'42'),
                                 (b'(ask \'echo "hello")', b'"olleh"')]:
                start = time.monotonic()
                os.write(master, form + b"\r")
                expect(b"=> " + result + b"\n")
                print(form.decode(), f"{time.monotonic() - start:.2f}s", flush=True)
            os.write(master, b"\x04")
            assert proc.wait(timeout=10) == 0
        finally:
            os.close(master)
            if proc.poll() is None:
                proc.terminate()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable assertions")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / "example project"
        root.mkdir()
        os.environ["RBEL_LOG"] = str(root / ".rbel.sqlite")
        for name in ("cwp", "cwr", "echo", "mirror"):
            shutil.copy(PROJECT / f"{name}.rbel.md", root)
        # The first invocation may build and train the native host.
        assert run(root, "(coworkers)\n", timeout=600) == "=> (echo mirror)\n"
        interactive(root)
        print("Interactive ask and redefinition passed", flush=True)
        error = run(root, """(do (def echo-transform (text) (error 'interrupted)) (ask 'echo "retry"))
""", ok=False)
        assert "interrupted" in error, error
        expected = '=> ((console "hello") (echo "HELLO") (console "hello") (echo "olleh") (console "retry") (echo "RETRY"))\n'
        assert run(root, "(history)\n") == expected
        assert "unknown-coworker" in run(root, """(ask 'missing "no")""", ok=False)
        assert run(root, "(history)\n") == expected
        print("Pending recovery and no duplicate replies passed", flush=True)
        os.environ["RBEL_LOG"] = str(root / "new.sqlite")
        (root / "third.rbel.md").write_text("""```rbel code=worker
(namespace nil)
(define-function greet (text) (append "Hi " text))
```
""")
        pack = root / "cwp.rbel.md"
        pack.write_text(pack.read_text().replace("(echo mirror)", "(echo mirror greeter)"))
        setup = root / "cwr.rbel.md"
        setup.write_text(setup.read_text().replace("(define-function project/open", '(require "third.rbel.md")\n(define-function project/open')
                         .replace("'mirror (function (text) (mirror-transform text))",
                                  "'mirror (function (text) (mirror-transform text)) 'greeter greet"))
        assert run(root, """(ask 'mirror "abc")
(ask 'greeter "Sam")
""") == '=> "cba"\n=> "Hi Sam"\n'
        print("Project-only extension passed")
