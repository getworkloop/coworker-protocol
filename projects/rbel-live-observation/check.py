#!/usr/bin/env python3
"""Exercise a built native RBel binary from independent observer connections."""
import os
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

binary = sys.argv[1]
calculation = "(do (def slow (n) (if (< n 2) n (+ (slow (- n 1)) (slow (- n 2))))) (slow 18))"
read = '(let (p out input err) (subprocess/start nil nil nil "/bin/sh" "-c" "sleep 3; echo ok") (list (subprocess/read-line out) (subprocess/wait p)))'

with tempfile.TemporaryDirectory() as directory:
    env = dict(os.environ, RBEL_OBSERVE_DIR=directory)

    def check(expression, expected_activity, expected_result):
        process = subprocess.Popen([binary, "--eval", expression], env=env,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        path = Path(directory) / f"rbel-{process.pid}.sock"
        snapshot = ""
        try:
            deadline = time.monotonic() + 2
            while time.monotonic() < deadline and process.poll() is None:
                if path.exists():
                    with socket.socket(socket.AF_UNIX) as client:
                        client.settimeout(2)
                        client.connect(str(path))
                        chunks = []
                        while chunk := client.recv(4096):
                            chunks.append(chunk)
                        snapshot = b"".join(chunks).decode()
                    if expected_activity in snapshot:
                        break
                time.sleep(.02)
            assert expected_activity in snapshot, snapshot
            assert "arguments, results and uninstrumented waits: unavailable" in snapshot
            output, error = process.communicate(timeout=60)
            assert process.returncode == 0, error
            assert expected_result in output, output
            assert not path.exists(), "socket was not removed after normal exit"
            print(snapshot, output, sep="\n")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()

    check(calculation, "evaluating do", "2584")
    check(read, "waiting for subprocess line", "ok")
    normal_env = dict(os.environ)
    normal_env.pop("RBEL_OBSERVE_DIR", None)
    result = subprocess.run([binary, "--eval", "'ready"], env=normal_env,
                            capture_output=True, text=True, check=True)
    assert result.stdout.strip() == "ready"
    print("unobserved evaluation:", result.stdout.strip())
