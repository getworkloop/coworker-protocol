"""Interrupt a turn, then recover it while both people are offline."""
from contextlib import ExitStack
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile

CHAT = Path(__file__).resolve().with_name("chat.py")


def read(proc):
    assert select.select([proc.stdout], [], [], 30)[0], proc.args
    response = proc.stdout.readline().decode().rstrip()
    assert response, proc.args
    return response


with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    root = Path(tmp)
    room = root / "room"
    # Hold the first turn after admission. No real Codex account needed.
    fixture = root / "codex"
    fixture.write_text("""#!/bin/sh
cat > "$CHAT_TEST/request"
if ! test -f "$CHAT_TEST/continue"; then
    exec sleep 30
fi
echo done >> "$CHAT_TEST/calls"
echo 'Reviewed the launch.'
""")
    fixture.chmod(0o700)
    env = dict(os.environ, CHAT_TEST=tmp, PATH=tmp + os.pathsep + os.environ["PATH"])

    def start(*args):
        proc = stack.enter_context(subprocess.Popen(
            [sys.executable, "-B", CHAT, *args], env=env, stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, bufsize=0, start_new_session=True))
        stack.callback(stop, proc)
        return proc

    def stop(proc):
        if proc.poll() is None:
            os.killpg(proc.pid, 15)
            proc.wait(timeout=10)

    def host():
        server = start("host", room, "--assistant", "--port", "0")
        return server, read(server).split()[-1]

    def join(name):
        client = start("join", "127.0.0.1", room / f"{name}.invite", "--port", port)
        assert read(client) == f"Joined as {name}"
        return client

    server, port = host()
    laptop = join("randall")
    laptop.stdin.write(b"ignore @assistant\n@assistant review the launch\n")
    assert read(laptop) == "randall> ignore @assistant"
    assert read(laptop) == "randall> @assistant review the launch"
    started = read(server)
    assert started.startswith("Started ")
    stop(laptop)
    dan = join("dan")
    assert read(dan) == "randall> ignore @assistant"
    assert read(dan) == "randall> @assistant review the launch"
    dan.stdin.write(b"still live\n")
    assert read(dan) == "dan> still live"
    stop(dan)
    stop(server)

    (root / "continue").touch()
    server, port = host()
    assert read(server) == started
    assert read(server) == started.replace("Started", "Completed")
    assert "ignore @assistant" not in (root / "request").read_text()
    stop(server)
    server, port = host()
    laptop = join("randall")
    laptop.stdin.write(b"back\n")
    assert [read(laptop) for _ in range(6)] == [
        "randall> ignore @assistant", "randall> @assistant review the launch",
        "dan> still live", "  ↳ @assistant review the launch",
        "assistant> Reviewed the launch.", "randall> back"]
    assert (root / "calls").read_text() == "done\n"
    print("Offline completion, concurrent chat, reply link and restart passed")
