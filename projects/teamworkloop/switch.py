"""Local release operator for one managed, drained assistant graph."""

import argparse
import base64
from contextlib import closing, contextmanager
import fcntl
import hashlib
import hmac
import secrets
import sys
import json
import os
from pathlib import Path
import socket
import sqlite3
import ssl
import struct
import subprocess
import time
import uuid


def require(ok, reason):
    if not ok:
        raise RuntimeError(reason)


def staged(root):
    """Only switch between prepared releases that support the startup guard."""
    root = root.resolve(strict=True)
    app = root / "projects/teamworkloop"
    require(
        (app / "restart.ts").is_file()
        and "checkAdmission(e)" in (app / "io.ts").read_text()
        and '(io "recovery"' in (app / "chat.rbel.md").read_text()
        and os.access(root / "projects/rbel-log/target/debug/rbel-log", os.X_OK),
        "Stage a managed release with a built log host",
    )
    require(
        "codex-hosted.rbel.md" in (app / "io.ts").read_text()
        and (app / "codex_checkpoint.ts").is_file(),
        "Stage a host that understands CWR checkpoints",
    )
    adapters = root / "areas/cwr/adapters"
    for name in ("codex-hosted", "codex-model", "codex-app-server"):
        require((adapters / f"{name}.rbel.md").is_file(), f"Missing worker adapter {name}")
    return root


def snapshot_dir(room, root):
    # Managed releases are immutable. Never share keys across rooms or releases.
    name = hashlib.sha256(os.fsencode(room) + b"\0" + os.fsencode(root)).hexdigest()
    return Path.home() / ".teamworkloop-launch-host" / "snapshots" / name


def serve(room, deno, args):
    # launchd starts this stable entry point. Resolve once, before loading
    # any modules, so an atomic pointer change cannot mix releases.
    root = staged(room / "current")
    cache = snapshot_dir(room, root)
    os.environ.pop("RBEL_BUILD_CACHE", None)
    if (cache / "state").is_file() and not (cache / "disabled").exists():
        os.environ["RBEL_GRAPH_CACHE"] = str(cache)
    os.execv(
        deno,
        [
            str(deno),
            "run",
            "-A",
            str(root / "projects/teamworkloop/io.ts"),
            "chat",
            "host",
            str(room),
            "--assistant",
            "--control",
            "--managed",
            *args,
        ],
    )


@contextmanager
def operator_socket(room, control):
    # Only retry the connection. A command may already have taken effect
    # if the host disconnects or returns an invalid reply.
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(30)
        try:
            client.connect(str(room / ("c.rbel" if control else "s.rbel")))
        except (FileNotFoundError, ConnectionRefusedError):
            pass
        else:
            yield client, True
            return
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(30)
        client.connect(str(room / ("control.sock" if control else "status.sock")))
        yield client, False


def request(room, action="status", ticket=None):
    # The launcher and remote Desktop probe can still run as standalone scripts.
    from store_wire import status_record

    with operator_socket(room, action != "status") as (client, rbel):
        if action in ("drain", "resume"):
            client.sendall(bytes([1 if action == "drain" else 2]))
        elif ticket:
            op = {"seal": 3, "exit": 4, "open": 5}[action]
            client.sendall(
                struct.pack(
                    ">B36sQQ",
                    op,
                    ticket["instance"].encode(),
                    ticket["drainId"],
                    ticket["frozenPosition"],
                )
            )
        with client.makefile("rb") as stream:
            line = stream.readline(16384)
        if action == "exit":
            require(line == b"exiting\n", "Host did not acknowledge exit")
            return
        if not line:
            raise ConnectionResetError("Host disconnected")
        status = status_record(line.decode("utf-8")) if rbel else json.loads(line)
        require(status["graph"] == str(room), "Wrong graph")
        if ticket:
            require(
                status["instance"] == ticket["instance"]
                and status["state"] == {"seal": "restarting", "open": "running"}.get(action),
                "Host refused transition",
            )
        return status


def settled(status, state, position):
    require(
        status["state"] == state
        and status["frozenPosition"] == position
        and all(
            status[key] == 0
            for key in ("durableJobs", "activeSlots", "waitingDeliveries", "pendingWrites")
        ),
        "Unexpected state, position or pending work",
    )


def database(path):
    return closing(sqlite3.connect(path.as_uri() + "?mode=ro", uri=True))


def has_attachments(db):
    return db.execute(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name='attachments'"
    ).fetchone()


def digest(path, position):
    with database(path) as db:
        require(
            db.execute("PRAGMA integrity_check").fetchall() == [("ok",)],
            "SQLite integrity check failed",
        )
        h = hashlib.sha256()
        n = 0
        for n, (index, entry) in enumerate(
            db.execute("SELECT position, entry FROM log ORDER BY position"), 1
        ):
            require(n == index, "Non-contiguous log")
            h.update(hashlib.sha256(entry.encode()).digest())
        require(n == position and n > 0, "Unexpected log position")
        # Uploads can outlive a failed publication. Include every stored
        # blob, even if no message references it, and bound memory to one row.
        if has_attachments(db):
            for key, content in db.execute("SELECT hash, content FROM attachments ORDER BY hash"):
                actual = hashlib.sha256(content).digest()
                require(actual.hex() == key, "Attachment content hash mismatch")
                h.update(actual)
        return h.hexdigest()


def backup(source, destination, position):
    with database(source) as src, closing(sqlite3.connect(destination)) as dst:
        src.backup(dst)
    require(
        digest(source, position) == digest(destination, position),
        "Backup differs from frozen graph",
    )


def check_download(tls, stream, sample):
    room, message, index, size, key = sample
    receipt = uuid.uuid4().hex
    request = [receipt, "file", room, "file", message, index]
    tls.sendall((json.dumps(request) + "\n").encode())
    frame = json.loads(stream.readline())
    require(frame[:2] == ["file", receipt] and isinstance(frame[2], str), "Attachment unavailable")
    content = base64.b64decode(frame[2], validate=True)
    actual = hashlib.sha256(content).digest()
    require(
        len(content) == size and actual.hex() == key,
        "Downloaded attachment differs",
    )
    return actual


def probe(room, endpoint, hold, invitation=None):
    """Exercise the Desktop v2 TLS path for every member, without saving frames."""
    roster = {
        "launch.sqlite": ["randall", "dan"],
        "launch-v3.sqlite": ["randall", "dan", "justin"],
        "launch-v4.sqlite": ["randall", "dan", "justin", "jose"],
        "protocol-prod.sqlite": ["dan", "jose"],
        "protocol-eng.sqlite": ["randall", "jose"],
    }[hold["database"]]
    # The remote client needs only its invitation. The local probe also
    # checks all visible references against the verified SQLite inventory.
    sizes = None
    if not invitation:
        with database(room / hold["database"]) as db:
            sizes = (
                dict(db.execute("SELECT hash,length(content) FROM attachments"))
                if has_attachments(db)
                else {}
            )
    results = {}
    for member in [invitation.stem] if invitation else roster:
        require(member in roster, "Unknown probe member")
        invite = json.loads((invitation or room / (member + ".invite")).read_text())
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
        context.load_verify_locations(cadata=invite["cert"])
        h = hashlib.sha256()
        with (
            socket.create_connection(endpoint, timeout=120) as conn,
            context.wrap_socket(conn, server_hostname="launch.local") as tls,
            tls.makefile("rb") as stream,
        ):
            tls.sendall(
                ("probe " + hold["nonce"] + " desktop-v2 " + invite["token"] + "\n").encode()
            )
            welcome = json.loads(stream.readline())
            require(
                welcome[:4] == ["desktop-v2", member, roster, True]
                and "read-positions" in welcome
                and "stop" in welcome
                and "attachments-v1" in welcome,
                "Unexpected Desktop identity or capabilities",
            )
            tls.sendall(b"subscribe-reads\nsubscribe-stop\n")
            rooms, reads, ready = set(), set(), False
            sample = None
            # Older hosts prepended live stops but replayed them in commit order.
            # Only the final block of stopped sources is unordered.
            stops = {}
            for line in stream:
                frame = json.loads(line)
                kind = frame[0]
                if kind == "stops-ready":
                    break
                if kind == "stopped":
                    require(
                        ready and rooms == reads and len(frame) == 3
                        and all(type(n) is int and n > 0 for n in frame[1:])
                        and frame[1] in rooms,
                        "Invalid stopped source",
                    )
                    key = (frame[1], frame[2])
                    require(key not in stops, "Duplicate stopped source")
                    stops[key] = line
                    continue
                require(not stops, "Unexpected frame after stopped sources")
                if kind == "conversation":
                    rooms.add(frame[1][0])
                elif kind == "message":
                    for index, (_, _, length, key) in enumerate(frame[8]):
                        size = int(length)
                        require(
                            size > 0 and (sizes is None or sizes.get(key) == size),
                            "Missing or truncated attachment",
                        )
                        if sample is None:
                            sample = (frame[6], frame[1][2], index, size, key)
                elif kind == "ready":
                    ready = True
                elif kind == "read-position":
                    reads.add(frame[1])
                else:
                    raise RuntimeError("Pending work or unknown frame")
                h.update(line)
            else:
                raise RuntimeError("Incomplete Desktop probe")
            require(ready and rooms and rooms == reads, "Incomplete recovery")
            for key in sorted(stops):
                h.update(stops[key])
            if sample:
                h.update(check_download(tls, stream, sample))
        results[member] = h.hexdigest()
    return results


def response(challenge, digest):
    return hmac.digest(bytes.fromhex(challenge), bytes.fromhex(digest), "sha256").hex()


def select(room, release):
    temp = room / (".current-" + uuid.uuid4().hex)
    temp.symlink_to(release)
    temp.replace(room / "current")


def await_host(room, target, position, timeout):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            status = request(room)
        except (FileNotFoundError, ConnectionRefusedError, ConnectionResetError):
            time.sleep(0.25)
            continue
        settled(status, "restarting", position)
        if status["release"] == str(target):
            return status
        time.sleep(0.25)
    raise RuntimeError("Release startup timed out. Check the service and recovery marker")


def switch(
    room,
    ticket,
    target,
    endpoint,
    timeout=1200,
    rollback=False,
    remote_check=None,
    *,
    local_only=False,
):
    require(
        (remote_check is not None) != local_only, "Choose remote verification or a local rehearsal"
    )
    require(
        ticket["graph"] == str(room) and ticket["state"] == "drained",
        "Expected a drained ticket for this room",
    )
    if remote_check is not None:
        require(
            Path(remote_check).is_file() and os.access(remote_check, os.X_OK),
            "Choose an executable remote check",
        )
    position = ticket["frozenPosition"]
    with (room / "switch.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if not rollback:
            live = request(room)
            settled(live, "drained", position)
            require(
                all(live[k] == ticket[k] for k in ("instance", "drainId", "database", "release")),
                "Stale ticket",
            )
            previous = staged(room / "current")
            target = staged(target)
            for release in (previous, target):
                app = release / "projects/teamworkloop"
                require(
                    (app / "attachments.ts").is_file()
                    and '"attachments-v1"' in (app / "chat.rbel.md").read_text(),
                    "Both managed releases must support attachments-v1",
                )
            require(
                str(previous) == live["release"] and target != previous, "Invalid release selection"
            )
            require((room / "current").is_symlink(), "Missing managed release pointer")
            request(room, "seal", live)
        marker = room / "restart.json"
        hold = json.loads(marker.read_text())
        require(
            all(
                hold[k] == ticket[k]
                for k in ("instance", "graph", "database", "release", "frozenPosition", "drainId")
            ),
            "Wrong recovery marker",
        )
        source = room / hold["database"]
        archive = room / ("switch-" + hold["instance"] + "-" + str(hold["drainId"]))
        copy = archive / "backup.sqlite"
        proof = archive / "history.json"
        if rollback:
            target = staged(Path(hold["release"]))
        if not rollback or not proof.exists():
            # A failed first probe may be retried on the original host only.
            require(
                (room / "current").resolve() == Path(hold["release"]),
                "Missing original history proof",
            )
            archive.mkdir(mode=0o700, exist_ok=rollback)
            backup(source, copy, position)
            history = probe(room, endpoint, hold)
            temp = archive / "history.tmp"
            temp.write_text(json.dumps(history))
            temp.replace(proof)
        expected = json.loads(proof.read_text())
        original = digest(copy, position)
        require(digest(source, position) == original, "Graph changed before switch")
        try:
            status = request(room)
        except (FileNotFoundError, ConnectionRefusedError, ConnectionResetError):
            if not rollback:
                raise
            status = None
        if status:
            settled(status, "restarting", position)
            if not rollback:
                require(status["instance"] == hold["instance"], "Host restarted during switch")
        select(room, target)
        if status and status["release"] != str(target):
            request(room, "exit", status)
        recovered = await_host(room, target, position, timeout)
        require(recovered["database"] == hold["database"], "Wrong recovered store")
        require(probe(room, endpoint, hold) == expected, "Recovered Desktop history differs")
        if remote_check is not None:
            # The trusted helper owns its invitation. Never put invitations
            # or the recovery nonce on a command line.
            challenge = secrets.token_hex(32)
            payload = dict(nonce=hold["nonce"], database=hold["database"], challenge=challenge)
            result = subprocess.run(
                [remote_check],
                input=json.dumps(payload) + "\n",
                stdout=subprocess.PIPE,
                text=True,
                check=True,
                timeout=180,
            )
            proof = json.loads(result.stdout)
            member = proof["member"]
            require(
                member in expected
                and hmac.compare_digest(proof["response"], response(challenge, expected[member])),
                "Remote Desktop history differs",
            )
        require(digest(source, position) == original, "Graph changed during recovery")
        return request(room, "open", recovered)


if __name__ == "__main__":
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    remote = sub.add_parser("probe")
    remote.add_argument("invitation", type=Path)
    remote.add_argument("host")
    remote.add_argument("port", type=int)
    for name in ("serve", "switch", "rollback"):
        p = sub.add_parser(name)
        p.add_argument("room", type=Path)
        if name == "serve":
            p.add_argument("deno", type=Path)
            p.add_argument("args", nargs=argparse.REMAINDER)
        else:
            p.add_argument("ticket", type=Path)
            if name == "switch":
                p.add_argument("release", type=Path)
            p.add_argument("host")
            p.add_argument("port", type=int)
            p.add_argument("--timeout", type=int, default=1200)
            verification = p.add_mutually_exclusive_group(required=True)
            verification.add_argument("--remote-check", type=Path)
            verification.add_argument(
                "--local-only", action="store_true", help="Disposable rehearsal only"
            )
    a = parser.parse_args()
    if a.action == "probe":
        data = json.load(sys.stdin)
        history = probe(a.invitation.parent, (a.host, a.port), data, a.invitation)
        member = a.invitation.stem
        print(
            json.dumps(dict(member=member, response=response(data["challenge"], history[member])))
        )
        sys.exit(0)
    room = a.room.resolve(strict=True)
    if a.action == "serve":
        serve(room, a.deno, a.args)
    else:
        result = switch(
            room,
            json.loads(a.ticket.read_text()),
            getattr(a, "release", None),
            (a.host, a.port),
            a.timeout,
            a.action == "rollback",
            a.remote_check.resolve(strict=True) if a.remote_check else None,
            local_only=a.local_only,
        )
        print(json.dumps(result))
