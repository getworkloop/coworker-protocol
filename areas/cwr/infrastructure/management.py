"""Disposable Desktop v2 protocol check. Keep invitations in memory."""
from contextlib import contextmanager
import json
from pathlib import Path
import socket
import ssl
import sys
import uuid

from smoke import check, service


@contextmanager
def connect(address, ticket):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    context.load_verify_locations(cadata=ticket["cert"])
    with socket.create_connection((address, int(service["privatePort"])), timeout=60) as tcp:
        if "route" in ticket:
            check(ticket["host"] == service["loopback"] and
                  ticket["port"] == int(service["desktopPort"]), "wrong tunnel endpoint")
            tcp.sendall(("CWR1 " + ticket["route"].removeprefix("cwp://") + "\n").encode())
        with context.wrap_socket(tcp, server_hostname="launch.local") as tls:
            with tls.makefile("rb") as events:
                def read():
                    return json.loads(events.readline())

                def send(frame):
                    tls.sendall((json.dumps(frame) + "\n").encode())
                    return read()

                tls.sendall(("desktop-v2 " + ticket["token"] + "\n").encode())
                greeting = read()
                history = []
                while (frame := read())[0] != "ready":
                    if frame[0] == "message":
                        history.append(frame[3])
                yield greeting, history, send


def exercise(state, address, replay):
    manager = state / service["manager"]
    invitation = manager / "Management.workloopgraph"
    check(invitation.stat().st_mode & 0o077 == 0, "invitation permissions")
    ticket = json.loads(invitation.read_text())
    check(ticket.get("route"), "missing management route")
    with connect(address, ticket) as (hello, history, send):
        check("graph-server-v1" in hello[9], "missing management capability")
        check(not history, "unexpected management history")

        def request(action, value="", key=None):
            key = key or str(uuid.uuid4())
            reply = send([key, "graph-server-v1", ["@graph_server--" + action, value]])
            check(reply[:2] == ["graph-server-v1", key] and reply[2], "failed " + action)
            return reply[2]

        before = request("list--graphs")
        check("invitation" not in before, "credential in list")
        check(len(before["rows"]) == (3 if replay else 0), "unexpected catalog")
        ids = set()
        for i, name in enumerate(["Coworker Labs, PBC", "coworkerprotocol.org", "Workloop"]):
            result = request("create--graph", name, "package-" + str(i))
            row, = result["rows"]
            check(row["name"] == name and len(row["organization"]) == 3, "missing pack")
            ids.add(row["id"])
            child = json.loads(result["invitation"])
            check(child.get("route") == row["id"], "wrong route")
            with connect(address, child) as (greeting, messages, post):
                check(greeting[12] == row["id"] and "graph-server-v1" not in greeting[9],
                      "wrong child identity or authority")
                marker = "synthetic " + str(i)
                if replay:
                    check(messages == [marker], "wrong child history")
                else:
                    check(post([str(uuid.uuid4()), marker, 1])[3] == marker, "post failed")
        check(len(ids) == 3 and {r["id"] for r in request("list--graphs")["rows"]} == ids,
              "catalog mismatch")
        print("PASS management chat, private delivery, three Labs graphs, catalog and routed TLS")


if __name__ == "__main__":
    exercise(Path(sys.argv[1]), sys.argv[2], sys.argv[3:] == ["replay"])
