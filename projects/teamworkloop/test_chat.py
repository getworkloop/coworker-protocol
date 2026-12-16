"""Two independent terminal clients and one real CWR host over loopback TLS."""
from contextlib import ExitStack
import json
from pathlib import Path
import select
import socket
import ssl
import subprocess
import sys
import tempfile
import time

CHAT = Path(__file__).with_name("chat.py").resolve()


def stop(proc):
    if proc.poll() is None:
        proc.terminate()
    proc.wait(timeout=10)


def read(proc):
    if not select.select([proc.stdout], [], [], 30)[0]:
        raise TimeoutError(proc.args)
    output = proc.stdout.readline()
    assert output, (proc.args, proc.poll())
    return output.decode().rstrip()


def send(proc, text):
    proc.stdin.write((text + "\n").encode())


with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    room = Path(tmp) / "launch"

    def start(*args):
        proc = stack.enter_context(subprocess.Popen(
            [sys.executable, "-B", CHAT, *args], stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, bufsize=0))
        stack.callback(stop, proc)
        return proc

    def host():
        proc = start("host", room, "--port", "0")
        return proc, read(proc).split()[-1]

    def join(name):
        proc = start("join", "127.0.0.1", room / f"{name}.invite", "--port", port)
        assert read(proc) == f"Joined as {name}"
        return proc

    server, port = host()
    bad = json.loads((room / "dan.invite").read_text())
    bad["token"] = "not-a-member"
    (room / "invalid.invite").write_text(json.dumps(bad))
    rejected = start("join", "127.0.0.1", room / "invalid.invite", "--port", port)
    assert rejected.wait(timeout=10) != 0 and not rejected.stdout.read()

    randall, dan = join("randall"), join("dan")
    first = 'Launch “today” 🐈 (err \'never-evaluate)'
    before = time.monotonic()
    send(randall, first)
    assert read(dan) == read(randall) == "randall> " + first
    print(f"Both terminals received the first message in {time.monotonic()-before:.3f}s")
    send(dan, "yes")
    send(randall, "yes")
    replies = [read(dan), read(dan)]
    assert replies == [read(randall), read(randall)]
    assert sorted(replies) == ["dan> yes", "randall> yes"]

    stop(dan)
    send(randall, "offline")
    assert read(randall) == "randall> offline"
    dan = join("dan")
    send(randall, "back")
    history = ["randall> " + first, *replies, "randall> offline", "randall> back"]
    assert [read(dan) for _ in history] == history
    assert read(randall) == history[-1]
    stop(server)
    assert randall.wait(timeout=10) == dan.wait(timeout=10) == 0
    server, port = host()
    dan, randall = join("dan"), join("randall")
    send(dan, "after restart")
    history.append("dan> after restart")
    for client in (randall, dan):
        assert [read(client) for _ in history] == history
    print("Identities, ordering, live delivery, reconnect and host restart passed")

    def desktop(name):
        invite = json.loads((room / f"{name}.invite").read_text())
        context = ssl.create_default_context(cadata=invite["cert"])
        tcp = socket.create_connection(("127.0.0.1", int(port)), timeout=10)
        tls = stack.enter_context(context.wrap_socket(tcp, server_hostname="launch.local"))
        stream = stack.enter_context(tls.makefile("rwb", buffering=0))
        stream.write(("desktop-v1 " + invite["token"] + "\n").encode())
        count = json.loads(stream.readline())[-1]
        return stream, [json.loads(stream.readline()) for _ in range(count)]

    # Observe the commit from another client, but lose the sender's receipt.
    sender, _ = desktop("randall")
    sender.write(b'["request-1","saved"]\n')
    assert read(dan) == "randall> saved"
    stop(server)
    server, port = host()
    sender, saved = desktop("randall")
    observer, _ = desktop("dan")
    assert len(saved) == len(history) + 1 and saved[-1][3] == "saved"
    sender.write(b'["request-1","saved"]\n')
    assert json.loads(sender.readline()) == ["replay", "request-1", saved[-1][1]]
    sender.write(b'["request-1","changed"]\n')
    assert json.loads(sender.readline()) == ["conflict", "request-1"]
    observer.write(b'["request-1","saved"]\n')
    assert json.loads(observer.readline())[2:] == ["dan", "saved", None, "request-1"]
    sender.write(b'["request-2","saved"]\n')
    assert json.loads(observer.readline())[2:] == ["randall", "saved", None, None]
    assert len(desktop("dan")[1]) == len(saved) + 2
    print("Lost receipts, actor isolation and distinct identical sends passed")
