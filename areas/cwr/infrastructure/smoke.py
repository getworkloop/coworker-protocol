"""Exercise the native launcher or a loaded Podman image on Linux."""
import json
import os
import re
from pathlib import Path
import selectors
import signal
import socket
import ssl
import subprocess
import sys
import tempfile
import uuid


service = json.loads(Path(__file__).with_name("service.generated.json").read_text())


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def desktop_ticket(text):
    """Check the canonical printData subset used by the Desktop exporter."""
    match = re.fullmatch(
        r'\(object \("host" "([A-Za-z0-9.:-]+)"\) \("port" \(number "([0-9]+)"\)\)'
        r'(?: \("route" "(cwp://[0-9a-f-]+)"\))?'
        r' \("cert" \(text ("[A-Za-z0-9+/= -]*"(?: lf "[A-Za-z0-9+/= -]*")*)\)\)'
        r' \("token" "([0-9a-f]{64})"\)\)', text)
    check(match, "expected a data-only RBel invitation")
    host, port, route, cert, token = match.groups()
    ticket = dict(host=host, port=int(port), token=token,
                  cert=cert[1:-1].replace('" lf "', '\n'))
    if route:
        ticket["route"] = route
    return ticket


def chat(ticket, address, port, first):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.load_verify_locations(cadata=ticket["cert"])
    with socket.create_connection((address, port), timeout=30) as tcp:
        with context.wrap_socket(tcp, server_hostname="launch.local") as tls:
            with tls.makefile("rb") as events:
                tls.sendall((ticket["token"] + "\n").encode())
                check(json.loads(events.readline()) == ["joined", "randall"], "join failed")
                if first:
                    tls.sendall(b"package smoke\n")
                check(json.loads(events.readline())[:2] == ["randall", "package smoke"],
                      "missing post or replay")


def exercise(state, target, private=None, management=None):
    address = private or service["loopback"]
    args = ["--private", private] if private else ["0"]
    if management:
        check(private, "management test requires private interface")
        args.insert(0, "--manage")
        manager = state / service["manager"]
        manager.mkdir(mode=0o700)
        actions = ["create--graph", "list--graphs", "stop--graph", "start--graph"]
        (manager / "grants.json").write_text(json.dumps({
            "randall": ["@graph_server--" + action for action in actions],
            "dan": ["@graph_server--list--graphs"],
        }))
        original = {}
    name = "twl-test-" + uuid.uuid4().hex
    container = target.startswith("podman:")
    if container:
        image = target.removeprefix("podman:")
        info = json.loads(subprocess.check_output(["podman", "image", "inspect", image]))
        launcher, mount = info[0]["Config"]["Entrypoint"]
        command = ["podman", "run", "--rm", "--pull=never", "--name", name, "--network=host",
                   "--userns=keep-id", "--user", f"{os.getuid()}:{os.getgid()}",
                   "--read-only", "--tmpfs=/tmp",
                   "-v", f"{state}:{mount}", image]
        operator = ["podman", "exec", name, launcher, mount]
    else:
        command = [str(Path(target).resolve()), str(state)]
        operator = command
    room = state / service["room"]
    for first in (True, False):
        host = subprocess.Popen([*command, *args], stdout=subprocess.PIPE,
                                start_new_session=True, env=None if container else {})
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(host.stdout, selectors.EVENT_READ)
                check(selector.select(120), "startup timed out")
            line = host.stdout.readline().decode().split()
            if management:
                check(line[:4] == ["Listening", "on", service["loopback"], service["managementPort"]],
                      "wrong management listener")
                management(state, address, not first, original)
                continue
            check(line[:3] == ["Listening", "on", address], "wrong listener")
            if private:
                check(line[3] == service["privatePort"], "wrong VM port")
            report = json.loads(subprocess.check_output(
                [*operator, "status"], timeout=30, env=None if container else {}))
            check(report["state"] == service["healthy"], "unhealthy")
            if first:
                instance = report["instance"]
                identity = (room / "uuid-graph").read_bytes()
                ticket = json.loads((room / "randall.invite").read_text())
                export = [*operator, "desktop-invite", "randall"]
                subprocess.run(export, timeout=30, check=True)
                copy = state / "randall.desktop.invite"
                check(copy.stat().st_mode & 0o777 == 0o600, "invitation permissions")
                expected = dict(ticket, host="127.0.0.1", port=18401)
                check(desktop_ticket(copy.read_text()) == expected, "bad Desktop endpoint or credentials")
                check(json.loads((room / "randall.invite").read_text()) == ticket, "original changed")
            else:
                check(report["instance"] != instance, "same host instance")
                check((room / "uuid-graph").read_bytes() == identity, "graph changed")
            chat(ticket, address, int(line[3]), first)
            print("PASS", "status, TLS join and post" if first else
                  "restart, graph identity, original invitation and replay", flush=True)
        finally:
            if container and host.poll() is None:
                subprocess.run(["podman", "stop", "--ignore", "-t", "5", name], timeout=20, check=False)
            elif host.poll() is None:
                os.killpg(host.pid, signal.SIGTERM)
            host.wait(timeout=20)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="/tmp") as directory:
        exercise(Path(directory), *sys.argv[1:])
