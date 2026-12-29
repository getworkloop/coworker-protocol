"""Exercise the native launcher or a loaded Podman image on Linux."""
import json
import os
from pathlib import Path
import selectors
import signal
import socket
import ssl
import subprocess
import sys
import tempfile
import uuid


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def chat(ticket, port, first):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.load_verify_locations(cadata=ticket["cert"])
    with socket.create_connection(("127.0.0.1", port), timeout=30) as tcp:
        with context.wrap_socket(tcp, server_hostname="launch.local") as tls:
            with tls.makefile("rb") as events:
                tls.sendall((ticket["token"] + "\n").encode())
                check(json.loads(events.readline()) == ["joined", "randall"], "join failed")
                if first:
                    tls.sendall(b"package smoke\n")
                check(json.loads(events.readline())[:2] == ["randall", "package smoke"],
                      "missing post or replay")


def exercise(state, target):
    name = "twl-test-" + uuid.uuid4().hex
    container = target.startswith("podman:")
    if container:
        command = ["podman", "run", "--rm", "--pull=never", "--name", name, "--network=host",
                   "--userns=keep-id", "--read-only", "--tmpfs=/tmp",
                   "-v", f"{state}:/state", target.removeprefix("podman:")]
        status = ["podman", "exec", name, "/bin/teamworkloop", "/state", "status"]
    else:
        command = [str(Path(target).resolve()), str(state)]
        status = [*command, "status"]
    room = state / "room"
    for first in (True, False):
        host = subprocess.Popen([*command, "0"], stdout=subprocess.PIPE,
                                start_new_session=True, env=None if container else {})
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(host.stdout, selectors.EVENT_READ)
                check(selector.select(120), "startup timed out")
            line = host.stdout.readline().decode().split()
            check(line[:3] == ["Listening", "on", "127.0.0.1"], "no loopback listener")
            report = json.loads(subprocess.check_output(
                status, timeout=30, env=None if container else {}))
            check(report["state"] == "running", "unhealthy")
            if first:
                instance = report["instance"]
                identity = (room / "uuid-graph").read_bytes()
                ticket = json.loads((room / "randall.invite").read_text())
            else:
                check(report["instance"] != instance, "same host instance")
                check((room / "uuid-graph").read_bytes() == identity, "graph changed")
            chat(ticket, int(line[3]), first)
            print("PASS", "status, TLS join and post" if first else
                  "restart, graph identity, original invitation and replay", flush=True)
        finally:
            if container:
                subprocess.run(["podman", "stop", "-t", "5", name], timeout=20, check=False)
            elif host.poll() is None:
                os.killpg(host.pid, signal.SIGTERM)
            host.wait(timeout=20)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="/tmp") as directory:
        exercise(Path(directory), sys.argv[1])
