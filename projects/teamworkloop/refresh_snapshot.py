"""Refresh one managed launch-v4 cache from an isolated SQLite backup on macOS."""

from contextlib import closing
import fcntl
import hashlib
import json
import os
from pathlib import Path
import resource
import secrets
import sqlite3
import subprocess
import sys
import tempfile
import time

from switch import database, digest, require, snapshot_dir, staged


def head(db):
    return db.execute("SELECT coalesce(max(position), 0) FROM log").fetchone()[0]


def fingerprint(cache):
    with (cache / "state").open("rb") as stream:
        state = hashlib.file_digest(stream, "sha256").hexdigest()
    return [state, hashlib.sha256((cache / "key").read_bytes()).hexdigest()]


def current(cache, position):
    try:
        meta = json.loads((cache / "verified.json").read_text())
        return (0 <= position - meta["position"] < 10
                and meta["files"] == fingerprint(cache))
    except (OSError, ValueError, TypeError, KeyError):
        return False


def worker(root, copy, stage, build):
    # No host, provider, network or live database handle is passed to the worker.
    env = dict(HOME=str(stage), TMPDIR=str(stage), RBEL_GRAPH_CACHE=str(stage))
    if build:
        env["RBEL_BUILD_CACHE"] = "1"
    projects = root / "projects"
    profile = '(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (subpath "' + str(stage) + '"))'
    start = time.monotonic()
    result = subprocess.run(
        ["/usr/bin/sandbox-exec", "-p", profile,
         "/bin/sh", "-c", 'ulimit -S -s 61440 || exit 1; exec "$@"', "snapshot",
         projects / "rbel-log/target/debug/rbel-log",
         "--project", projects / "teamworkloop", copy, "launch"],
        input=b"", capture_output=True, env=env, cwd=stage, timeout=1800,
    )
    marker = b"snapshot saved " if build else b"snapshot verified"
    # The operator also verifies older releases during a rollback.
    ready = result.stdout.strip() in (b'(ready)', b'(array "ready")', b'["ready"]')
    require(result.returncode == 0 and ready
            and marker in result.stderr, "Snapshot worker failed verification")
    return round(time.monotonic() - start, 3)


def refresh(room):
    root = staged(room / "current")
    cache = snapshot_dir(room, root)
    cache.mkdir(mode=0o700, parents=True, exist_ok=True)
    require(cache.resolve() == cache and cache.stat().st_uid == os.getuid()
            and not cache.stat().st_mode & 0o077, "Cache must be private")
    source = room / "launch-v4.sqlite"
    with (cache / "lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        def record(status):
            temp = cache / "refresh.tmp"
            temp.write_text(json.dumps(status))
            temp.replace(cache / "refresh.json")

        try:
            previous = json.loads((cache / "refresh.json").read_text())
            last_failure = previous.get("lastFailure")
            failures = int(previous.get("failures", 0))
        except (OSError, ValueError, TypeError, AttributeError):
            last_failure, failures = None, 0
        attempt = dict(started=int(time.time()), lastFailure=last_failure, failures=failures)
        record(dict(attempt, status="running"))
        try:
            result = refresh_locked(room, root, cache, source)
        except Exception:
            now = int(time.time())
            record(dict(attempt, status="failed", finished=now,
                        lastFailure=now, failures=failures + 1))
            raise
        record(dict(attempt, status=result["status"], finished=int(time.time()), failures=0))
        return result


def refresh_locked(room, root, cache, source):
    if (cache / "disabled").exists():
        return dict(status="disabled")
    with database(source) as db:
        position = head(db)
    if current(cache, position):
        return dict(status="current", head=position)
    with tempfile.TemporaryDirectory(dir=cache) as temp:
        stage = Path(temp)
        copy = stage / "copy.sqlite"
        with database(source) as src, closing(sqlite3.connect(copy)) as out:
            src.backup(out, pages=256)
            position = head(out)
        before = digest(copy, position)
        key = cache / "key"
        secret = key.read_bytes() if key.is_file() else b""
        (stage / "key").write_bytes(secret if len(secret) == 32 else secrets.token_bytes(32))
        build = worker(root, copy, stage, True)
        with (stage / "state").open("rb") as stream:
            require(int.from_bytes(stream.read(8), "little") == position, "Wrong snapshot position")
        verify = worker(root, copy, stage, False)
        require(before == digest(copy, position), "Worker changed log")
        meta = dict(position=position, files=fingerprint(stage), built=int(time.time()),
                    build_seconds=build, verify_seconds=verify)
        (stage / "verified.json").write_text(json.dumps(meta))
        require(staged(room / "current") == root and not (cache / "disabled").exists(),
                "Release or cache settings changed")
        for name in ("key", "state", "verified.json"):
            (stage / name).replace(cache / name)
        return dict(status="published", position=position, build=build, verify=verify)


if __name__ == "__main__":
    os.umask(0o077)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    print(json.dumps(refresh(Path(sys.argv[1]).resolve(strict=True))))
