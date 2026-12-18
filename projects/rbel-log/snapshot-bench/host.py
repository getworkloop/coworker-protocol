from pathlib import Path
from verify import inventory
from concurrent.futures import ThreadPoolExecutor
import threading
import tempfile
import os
import secrets
import sys
import shutil
import subprocess
import ssl
import socket
import time
import json
import hashlib
import collections
import sqlite3
import signal

root = Path.cwd()
source = Path(sys.argv[1]).resolve()
binary = Path(sys.argv[2]).resolve()
with tempfile.TemporaryDirectory() as d:
    t = Path(d)
    release = t / "release"
    room = t / "room"
    room.mkdir()
    (release / "projects/rbel-log/target/debug").mkdir(parents=True)
    shutil.copytree(os.environ["APP"], release / "projects/teamworkloop")
    (release / "bin").mkdir()
    (release / "bin/deno").symlink_to(shutil.which("deno"))
    # Extend only the harness wait for slow results. The budget stays 30s.
    io = release / "projects/teamworkloop/io.ts"
    io.write_text(io.read_text().replace("ms = 300000", "ms = 3600000"))
    exe = release / "projects/rbel-log/target/debug/rbel-log"

    # Deno drains stderr. Preserve the hit/miss marker privately.
    import shlex

    shutil.copy2(binary, exe.with_suffix(".native"))
    marker = t / "worker.err"
    exe.write_text(
        '#!/bin/sh\nexec "$0.native" "$@" 2>>' + shlex.quote(str(marker)) + "\n"
    )
    exe.chmod(0o700)
    db = room / "launch-v4.sqlite"
    src = sqlite3.connect(source.as_uri() + "?mode=ro", uri=True)
    dst = sqlite3.connect(db)
    src.backup(dst)

    def digest(c):
        assert c.execute("pragma integrity_check").fetchone() == ("ok",)
        return hashlib.sha256(
            str(c.execute("select * from log order by position").fetchall()).encode()
        ).digest()

    inventory(dst)
    before = digest(dst)
    dst.close()
    subprocess.run(
        [
            "openssl",
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-addext",
            "subjectAltName=DNS:launch.local",
            "-subj",
            "/CN=launch.local",
            "-keyout",
            "host.key",
            "-out",
            "host.pem",
        ],
        cwd=room,
        check=True,
        stderr=subprocess.DEVNULL,
    )
    cert = (room / "host.pem").read_text()
    for name in ["randall", "dan", "justin", "jose"]:
        (room / (name + ".invite")).write_text(
            json.dumps(dict(cert=cert, token=secrets.token_hex(32)))
        )
    (release / "bin/codex").unlink(missing_ok=True)
    (t / "codex").symlink_to("/usr/bin/false")
    env = dict(HOME=d, TEAMWORKLOOP_CODEX_HOME=d, PATH=d + ":/usr/bin:/bin")
    if os.environ.get("RBEL_GRAPH_CACHE"):
        env["RBEL_GRAPH_CACHE"] = os.environ["RBEL_GRAPH_CACHE"]
    start = time.monotonic()
    with subprocess.Popen(
        [
            "/usr/bin/sandbox-exec",
            "-p",
            '(version 1)(allow default)(deny network*)(allow network-bind network-inbound network-outbound (local ip "localhost:*"))',
            release / "bin/deno",
            "run",
            "-A",
            "projects/teamworkloop/io.ts",
            "chat",
            "host",
            room,
            "--port",
            "0",
            "--bind",
            "127.0.0.1",
            "--assistant",
        ],
        env=env,
        cwd=release,
        stdout=subprocess.PIPE,
        stderr=open(root / "artifacts" / (Path(sys.argv[3]).name + ".err"), "wb"),
        start_new_session=True,
    ) as p:
        try:
            line = p.stdout.readline().split()
            if not line:
                raise RuntimeError("Host exited before listen. Check private stderr.")
            port = int(line[-1])
            print("cold", round(time.monotonic() - start, 3))
            if "RBEL_GRAPH_CACHE" in env:
                expected = (
                    b"snapshot miss"
                    if sys.argv[4] in ("miss", "fallback")
                    else b"snapshot verified"
                )
                assert expected in marker.read_bytes(), "unexpected worker path"
            ctx = ssl.create_default_context(cadata=cert)
            def credential(person):
                return json.loads((room / (person + ".invite")).read_text())["token"]

            barrier = threading.Barrier(2, timeout=10)

            def join(i, token, post=None, expect=None):
                if i > 1:
                    barrier.wait()
                t0 = time.monotonic()
                counts = collections.Counter()
                h = hashlib.sha256()
                with (
                    socket.create_connection(("127.0.0.1", port), 180) as sock,
                    ctx.wrap_socket(sock, server_hostname="launch.local") as c,
                ):
                    c.sendall(("desktop-v2 " + token + "\n").encode())
                    with c.makefile("rb") as f:
                        for line in f:
                            frame = json.loads(line)
                            kind = frame[0]
                            counts[kind] += 1
                            h.update(line)
                            if kind == "message" and expect is not None and frame[3] == expect:
                                counts["matched-post"] += 1
                            if kind == "desktop-v2":
                                assert frame[4:6] == ["progress", "stop"]
                                assert frame[7] == "read-positions"
                                c.sendall(
                                    b"subscribe-reads\nsubscribe-stop\nsubscribe-progress\n"
                                )
                            if kind == "stops-ready":
                                elapsed = time.monotonic() - t0
                                if post is not None:
                                    request = json.dumps([post, post, 1]) + "\n"
                                    c.sendall(request.encode())
                                    ack = json.loads(f.readline())
                                    assert ack[0] == "message" and ack[5] == post
                                break
                assert (
                    counts["ready"] == 1
                    and counts["stops-ready"] == 1
                    and counts["read-position"] == counts["conversation"]
                    and counts["message"]
                    and counts["conversation"]
                )
                return h.digest(), elapsed, counts

            if sys.argv[4] == "pairs":
                # Check both identities against their own full replay streams.
                expected = {}
                for line in Path(sys.argv[5]).read_text().splitlines():
                    if line.startswith("proof "):
                        _, person, digest_hex = line.split()
                        expected[person] = bytes.fromhex(digest_hex)
                for names in (("randall", "dan"), ("justin", "jose"), ("dan", "randall")):
                    with ThreadPoolExecutor(2) as pool:
                        pair = list(pool.map(join, (2, 3), map(credential, names)))
                    for name, (proof, _, _) in zip(names, pair):
                        assert proof == expected[name]
                    print("pair", *(round(elapsed, 4) for _, elapsed, _ in pair))
            if sys.argv[4] in ("joins", "compare", "fallback"):
                for name in ("randall", "dan", "justin", "jose"):
                    token = credential(name)
                    one = join(1, token)
                    checks = [one]
                    if name == "randall" and sys.argv[4] == "joins":
                        with ThreadPoolExecutor(2) as pool:
                            checks.extend(pool.map(join, (2, 3), (token, token)))
                    for i, (proof, elapsed, counts) in enumerate(checks):
                        assert proof == one[0]
                        print(
                            "join",
                            name,
                            i,
                            round(elapsed, 4),
                            counts["conversation"],
                            counts["message"],
                        )
                    print("proof", name, one[0].hex())
            if sys.argv[4] == "post":
                token = credential("randall")
                text = secrets.token_hex(16)
                _, initial, old = join(1, token, post=text)
                _, elapsed, new = join(1, token, expect=text)
                print("before and after post", round(initial, 3), round(elapsed, 3))
                assert new["message"] == old["message"] + 1 and new["matched-post"] == 1
                with sqlite3.connect(db) as check:
                    assert check.execute("pragma integrity_check").fetchone() == ("ok",)
                    rows = "select * from log order by position"
                    writes = check.execute(rows).fetchall()
                    assert writes[:-1] == src.execute(rows).fetchall()
                assert max(initial, elapsed) < 30
            else:
                assert before == digest(sqlite3.connect(db))
            assert before == digest(src)
            print("verified log")
        finally:
            os.killpg(p.pid, signal.SIGTERM) if p.poll() is None else None
