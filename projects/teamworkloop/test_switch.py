"""Run only with a disposable graph and a unique transient macOS user agent."""

from contextlib import closing, contextmanager
import hashlib
from io import BytesIO
import json
import os
from pathlib import Path
import plistlib
import shlex
import shutil
import socket
import ssl
import sqlite3
import subprocess
import sys
import tempfile
import time
import uuid
from unittest.mock import patch

from switch import check_download, request, select, staged, switch

APP = Path(__file__).resolve().parent
DENO = shutil.which("deno")


def stage(root, name):
    release = root / name
    shutil.copytree(APP, release / "projects/teamworkloop")
    adapters = Path("areas/cwr/adapters")
    shutil.copytree(APP.parents[1] / adapters, release / adapters)
    binary = release / "projects/rbel-log/target/debug/rbel-log"
    binary.parent.mkdir(parents=True)
    shutil.copy2(APP.parent / "rbel-log/target/debug/rbel-log", binary)
    return release


@contextmanager
def service(root, room, port):
    label = "test.graph-switch." + uuid.uuid4().hex
    domain = "gui/" + str(os.getuid())
    entry = root / "switch.py"
    shutil.copy2(APP / "switch.py", entry)
    shutil.copy2(APP / "store_wire.py", root)
    agent = root / (label + ".plist")
    worker = root / "codex"
    fake = shlex.join([DENO, "run", "-A", str(root / "old/projects/teamworkloop/fake_codex.ts")])
    worker.write_text("#!/bin/sh\nexec " + fake + ' "$@"\n')
    worker.chmod(0o700)
    log = root / "service.log"
    agent.write_bytes(
        plistlib.dumps(
            {
                "Label": label,
                "KeepAlive": True,
                "ThrottleInterval": 1,
                "ProgramArguments": [
                    sys.executable,
                    "-B",
                    str(entry),
                    "serve",
                    str(room),
                    DENO,
                    "--port",
                    str(port),
                    "--bind",
                    "127.0.0.1",
                ],
                "StandardErrorPath": str(log),
                "StandardOutPath": str(log),
                "EnvironmentVariables": {
                    "PATH": str(root) + ":/usr/bin:/bin",
                    "TEAMWORKLOOP_CODEX_HOME": str(root),
                },
            }
        )
    )
    subprocess.run(["launchctl", "bootstrap", domain, str(agent)], check=True)
    try:
        yield domain + "/" + label
    except Exception:
        if log.exists():
            print(log.read_text()[-1700:], file=sys.stderr)
        raise
    finally:
        subprocess.run(["launchctl", "bootout", domain + "/" + label], check=True)


def wait(room, state):
    for _ in range(150):
        try:
            status = request(room)
            if status["state"] == state:
                return status
        except OSError:
            pass
        time.sleep(0.2)
    raise RuntimeError("Expected " + state)


def client(room, endpoint, text, receipt, blocked=False, files=None, stop=False):
    invite = json.loads((room / "randall.invite").read_text())
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    ctx.load_verify_locations(cadata=invite["cert"])
    with (
        socket.create_connection(endpoint, timeout=10) as tcp,
        ctx.wrap_socket(tcp, server_hostname="launch.local") as tls,
        tls.makefile("rb") as reader,
    ):
        tls.sendall(("desktop-v2 " + invite["token"] + "\n").encode())
        if blocked:
            assert not reader.readline()
            return
        for line in reader:
            if json.loads(line)[0] == "ready":
                break
        else:
            raise RuntimeError("Join failed")
        frame = [receipt, text, 1]
        if files:
            frame.append(files)
        tls.sendall((json.dumps(frame) + "\n").encode())
        reply = json.loads(reader.readline())
        if stop:
            assert reply[0] == "message"
            source = reply[1][2]
            tls.sendall(b"subscribe-stop\n")
            while json.loads(reader.readline())[0] != "stops-ready":
                pass
            key = "stop-" + receipt
            tls.sendall((json.dumps([key, "stop", 1, "stop", source]) + "\n").encode())
            assert json.loads(reader.readline()) == ["stopped", 1, source]
            assert json.loads(reader.readline()) == ["stop-result", key, "stopped"]
        return reply


@contextmanager
def standalone(room):
    with subprocess.Popen(
        [
            DENO,
            "run",
            "-A",
            str(APP / "io.ts"),
            "chat",
            "host",
            str(room),
            "--port",
            "0",
            "--assistant",
        ],
        env={**os.environ, "TEAMWORKLOOP_CODEX_HOME": str(room.parent)},
        stdout=subprocess.PIPE,
    ) as child:
        try:
            line = child.stdout.readline()
            assert line.startswith(b"Listening on")
            yield ("127.0.0.1", int(line.split()[-1]))
        finally:
            child.terminate()


def verify_restore(room, backup, database):
    restored = room.parent / "restored"
    restored.mkdir(mode=0o700)
    shutil.copy2(backup, restored / database)
    for name in ("host.pem", "host.key", "randall.invite", "dan.invite"):
        shutil.copy2(room / name, restored / name)
    invite = json.loads((restored / "dan.invite").read_text())
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    ctx.load_verify_locations(cadata=invite["cert"])
    with (
        standalone(restored) as endpoint,
        socket.create_connection(endpoint, timeout=10) as tcp,
        ctx.wrap_socket(tcp, server_hostname="launch.local") as tls,
        tls.makefile("rb") as reader,
    ):
        tls.sendall(("desktop-v2 " + invite["token"] + "\n").encode())
        files = []
        for line in reader:
            frame = json.loads(line)
            if frame[0] == "ready":
                break
            if frame[0] == "message":
                for index, (_, _, size, key) in enumerate(frame[8]):
                    files.append((frame[6], frame[1][2], index, int(size), key))
        assert [check_download(tls, reader, file) for file in files] == [
            hashlib.sha256(data).digest() for data in (bytes([1, 2, 3]), bytes([4, 5, 6]))
        ]


def check_control_reply(room):
    # A failed read cannot tell us whether the host applied the command.
    for invalid in (b"", b"(object", b'{"graph":"wrong socket"}'):
        with patch("switch.socket.socket") as socket_factory:
            client = socket_factory.return_value.__enter__.return_value
            client.makefile.return_value = BytesIO(invalid)
            try:
                request(room, "drain")
                raise AssertionError("Accepted an invalid control reply")
            except (ConnectionResetError, ValueError):
                pass
            socket_factory.assert_called_once()
            client.connect.assert_called_once_with(str(room / "c.rbel"))
            client.sendall.assert_called_once_with(bytes([1]))


def check(root):
    room = root / "room"
    check_control_reply(room)
    old, new, broken = [stage(root, name) for name in ("old", "new", "broken")]
    # Upgrade from a JSON-only release, then return to it with stale RBel
    # sockets left by the new host. The new host sends only RBel replies.
    for release, enabled in ((old, "false"), (new, "true")):
        status = release / "projects/teamworkloop/status.ts"
        listeners = "for (const rbel of [true, false])"
        assert listeners in status.read_text()
        status.write_text(status.read_text().replace(listeners, f"for (const rbel of [{enabled}])"))
    chat = broken / "projects/teamworkloop/chat.rbel.md"
    delivery = '(io "desktop-history" store peer name (second row))'
    assert delivery in chat.read_text()
    chat.write_text(chat.read_text().replace(delivery, "nil"))
    # Exercise the first upgrade from a host that prepends live stops.
    legacy = new / "projects/teamworkloop/cwr.rbel.md"
    append_stop = "(append launch/stopped (list row))"
    assert append_stop in legacy.read_text()
    legacy.write_text(legacy.read_text().replace(append_stop, "(bel/cons row launch/stopped)"))
    # Initialize the room once without the service manager.
    with standalone(room):
        pass
    # A stale host document must fail even when launched directly,
    # bypassing release preflight. No store or public listener may start.
    mixed = stage(root, "mixed")
    select(room, mixed)
    doc = mixed / "projects/teamworkloop/chat.rbel.md"
    doc.write_text(doc.read_text().replace('(io "recovery" folder (path (third room)))', "0"))
    try:
        staged(mixed)
        raise AssertionError("Mixed release passed preflight")
    except RuntimeError:
        pass
    refused = subprocess.run(
        [
            DENO,
            "run",
            "-A",
            str(doc.parent / "io.ts"),
            "chat",
            "host",
            str(room),
            "--assistant",
            "--control",
            "--managed",
            "--port",
            "0",
        ],
        env={**os.environ, "TEAMWORKLOOP_CODEX_HOME": str(root)},
        capture_output=True,
        timeout=15,
    )
    assert refused.returncode and b"Missing recovery handshake" in refused.stderr
    assert b"Listening" not in refused.stdout
    print("Rejected host without recovery handshake", flush=True)
    select(room, old)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        endpoint = sock.getsockname()
    before = [["before.bin", "application/octet-stream", "AQID"]]
    after = [["after.bin", "application/octet-stream", "BAUG"]]
    with service(root, room, endpoint[1]) as agent:
        wait(room, "running")
        assert client(room, endpoint, "@assistant first", "one", files=before)[0] == "message"
        request(room, "drain")
        first = wait(room, "drained")
        try:
            switch(room, first, new, endpoint, 30)
            raise AssertionError("Skipped remote check implicitly")
        except RuntimeError as e:
            assert "Choose remote" in str(e)
        legacy = stage(root, "legacy")
        chat = legacy / "projects/teamworkloop/chat.rbel.md"
        chat.write_text(chat.read_text().replace(' "attachments-v1"', ""))
        try:
            switch(room, first, legacy, endpoint, 30, local_only=True)
            raise AssertionError("Sealed a switch to an incompatible release")
        except RuntimeError as e:
            assert "attachments-v1" in str(e)
            assert request(room)["state"] == "drained"
        (legacy / "areas/cwr/adapters/codex-model.rbel.md").unlink()
        try:
            staged(legacy)
            raise AssertionError("Accepted an incomplete worker adapter")
        except RuntimeError as e:
            assert "Missing worker adapter" in str(e)
        old_worker = stage(root, "old-worker")
        io = old_worker / "projects/teamworkloop/io.ts"
        io.write_text(io.read_text().replace("codex-hosted.rbel.md", "legacy"))
        try:
            switch(room, first, old_worker, endpoint, 30, local_only=True)
            raise AssertionError("Accepted a worker without CWR checkpoint support")
        except RuntimeError as e:
            assert "CWR checkpoints" in str(e)
            assert request(room)["state"] == "drained"
        for field, value in (
            ("instance", str(uuid.uuid4())),
            ("drainId", 999),
            ("graph", str(root)),
            ("frozenPosition", 999),
        ):
            try:
                switch(room, dict(first, **{field: value}), new, endpoint, 30, local_only=True)
                raise AssertionError("Accepted stale " + field)
            except RuntimeError:
                assert request(room)["state"] == "drained"
        request(room, "resume")
        operator = [DENO, "run", "-A", str(APP / "status.ts"), str(room)]
        subprocess.check_output([*operator, "drain"])
        try:
            request(room, "seal", first)
            raise AssertionError("Host accepted a cancelled drain")
        except RuntimeError:
            first = wait(room, "drained")
        print("Rejected stale tickets", flush=True)
        ticket = room / "ticket.json"
        ticket.write_bytes(subprocess.check_output([*operator, "wait", "30000"]))
        helper = root / "verify"
        helper.write_text(
            "#!/bin/sh\nexec "
            + shlex.join(
                [
                    sys.executable,
                    "-B",
                    str(root / "switch.py"),
                    "probe",
                    str(room / "randall.invite"),
                    endpoint[0],
                    str(endpoint[1]),
                ]
            )
            + "\n"
        )
        helper.chmod(0o700)
        result = json.loads(
            subprocess.check_output(
                [
                    sys.executable,
                    "-B",
                    str(root / "switch.py"),
                    "switch",
                    str(room),
                    str(ticket),
                    str(new),
                    endpoint[0],
                    str(endpoint[1]),
                    "--remote-check",
                    str(helper),
                    "--timeout",
                    "30",
                ]
            )
        )
        assert result["state"] == "running"
        assert result["instance"] != first["instance"]
        assert client(room, endpoint, "@assistant first", "one", files=before)[0] == "replay"
        assert (root / "calls").read_text() == "done\n"
        assert client(room, endpoint, "second", "two", files=after)[0] == "message"
        for receipt in ("three", "four"):
            client(room, endpoint, "@assistant hold", receipt, stop=True)
        request(room, "drain")
        second = wait(room, "drained")
        assert second["frozenPosition"] > first["frozenPosition"]
        print("Switched and accepted a new write", flush=True)
        switch(room, second, old, endpoint, 30, local_only=True)
        assert client(room, endpoint, "second", "two", files=after)[0] == "replay"
        request(room, "drain")
        third = wait(room, "drained")
        assert third["frozenPosition"] == second["frozenPosition"]
        print("Rolled back on the latest log", flush=True)
        try:
            switch(room, third, broken, endpoint, 30, local_only=True)
            raise AssertionError("Reopened with missing history")
        except RuntimeError as e:
            assert "history differs" in str(e), e
        held = request(room, "resume")
        assert held["state"] == "restarting"
        duplicate = subprocess.run(
            [
                sys.executable,
                "-B",
                str(root / "switch.py"),
                "serve",
                str(room),
                DENO,
                "--port",
                "0",
            ],
            timeout=15,
            env={**os.environ, "TEAMWORKLOOP_CODEX_HOME": str(root)},
            capture_output=True,
        )
        assert duplicate.returncode and b"already hosted" in duplicate.stderr
        # Only this temporary, already frozen agent is signalled.
        subprocess.run(["launchctl", "kill", "SIGTERM", agent], check=True)
        for _ in range(120):
            time.sleep(0.25)
            try:
                fresh = request(room)
            except OSError:
                continue
            if fresh["instance"] != held["instance"]:
                break
        else:
            raise AssertionError("launchd did not restart the test service")
        assert fresh["state"] == "restarting"
        try:
            request(room, "open", held)
            raise AssertionError("Stale activation accepted")
        except RuntimeError:
            assert request(room)["state"] == "restarting"
        print("Excluded second writer and stayed closed across launchd restart", flush=True)
        client(room, endpoint, "", "", blocked=True)
        archive = room / ("switch-" + third["instance"] + "-" + str(third["drainId"]))
        copy = archive / "backup.sqlite"
        verify_restore(room, copy, third["database"])
        print("Downloaded both files from an isolated switch backup", flush=True)
        baseline = copy.read_bytes()
        copy.write_bytes(b"corrupt")
        try:
            switch(room, third, None, endpoint, 30, rollback=True, local_only=True)
            raise AssertionError("Rollback trusted a corrupt backup")
        except sqlite3.DatabaseError:
            assert request(room)["state"] == "restarting"
        # Both mutations leave a valid SQLite database and an identical
        # message log. Neither can authorize a rollback.
        for statement, problem in [
            ("UPDATE attachments SET content=x'010204'", "content hash mismatch"),
            ("DELETE FROM attachments", "Graph changed before switch"),
        ]:
            copy.write_bytes(baseline)
            with closing(sqlite3.connect(copy)) as db:
                assert db.execute(statement).rowcount == 2
                db.commit()
                assert db.execute("PRAGMA integrity_check").fetchone() == ("ok",)
            try:
                switch(room, third, None, endpoint, 30, rollback=True, local_only=True)
                raise AssertionError("Accepted damaged attachments")
            except RuntimeError as e:
                assert problem in str(e), e
            assert request(room)["state"] == "restarting"
        print("Rejected modified or missing backup attachments", flush=True)
        copy.write_bytes(baseline)
        switch(room, third, None, endpoint, 30, rollback=True, local_only=True)
        assert client(room, endpoint, "second", "two", files=after)[0] == "replay"
        print("Failed closed on history mismatch and corrupt backup, then recovered", flush=True)

        missing_stop = stage(root, "missing-stop")
        chat = missing_stop / "projects/teamworkloop/chat.rbel.md"
        stops = '(store/query store "stops" name)'
        assert stops in chat.read_text()
        chat.write_text(chat.read_text().replace(stops, f"(rest {stops})"))
        request(room, "drain")
        ticket = wait(room, "drained")
        try:
            switch(room, ticket, missing_stop, endpoint, 30, local_only=True)
            raise AssertionError("Reopened with a missing stop")
        except RuntimeError as e:
            assert "history differs" in str(e), e
        assert request(room)["state"] == "restarting"
        switch(room, ticket, None, endpoint, 30, rollback=True, local_only=True)
        print("Rejected a missing stop and recovered", flush=True)

        # A release that recovers phantom pending work must never start workers.
        pending = stage(root, "pending")
        cwr = pending / "projects/teamworkloop/cwr.rbel.md"
        job_count = "(list (length launch/queue))"
        assert job_count in cwr.read_text()
        cwr.write_text(cwr.read_text().replace(job_count, "(list 1)"))
        request(room, "drain")
        fourth = wait(room, "drained")
        try:
            switch(room, fourth, pending, endpoint, 6, local_only=True)
            raise AssertionError("Admitted pending release")
        except RuntimeError as e:
            assert "startup timed out" in str(e), e
        assert (room / "restart.json").exists()
        # The operator timeout can expire before launchd has started the candidate.
        for _ in range(120):
            if "unexpected-recovery-state" in (root / "service.log").read_text():
                break
            time.sleep(0.25)
        else:
            raise AssertionError("Candidate did not reject pending work")
        switch(room, fourth, None, endpoint, 30, rollback=True, local_only=True)
        assert client(room, endpoint, "second", "two", files=after)[0] == "replay"
        print("Recovered from failed startup without running pending work")
        request(room, "drain")
        fifth = wait(room, "drained")
        mismatch = root / "remote-check"
        mismatch.write_text("""#!/bin/sh
read nonce
echo '{"member":"randall","response":"different"}'
""")
        mismatch.chmod(0o700)
        try:
            switch(room, fifth, new, endpoint, 30, remote_check=mismatch)
            raise AssertionError("Ignored failed remote check")
        except RuntimeError as e:
            assert "Remote Desktop history differs" in str(e), e
        assert request(room)["state"] == "restarting"
        client(room, endpoint, "", "", blocked=True)
        switch(room, fifth, None, endpoint, 30, rollback=True, local_only=True)
        print("Rejected mismatched remote proof before admission")
        bad_files = stage(root, "bad-files")
        adapter = bad_files / "projects/teamworkloop/io.ts"
        adapter.write_text(
            adapter.read_text().replace("content = attachments.read(d[c][3])", 'content = "AAAA"')
        )
        request(room, "drain")
        sixth = wait(room, "drained")
        try:
            switch(room, sixth, bad_files, endpoint, 30, local_only=True)
            raise AssertionError("Reopened with broken file downloads")
        except RuntimeError as e:
            assert "Downloaded attachment differs" in str(e), e
        assert request(room)["state"] == "restarting"
        switch(room, sixth, None, endpoint, 30, rollback=True, local_only=True)
        print("Rejected wrong bytes from the candidate and recovered")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="/private/tmp") as temp:
        check(Path(temp))
