"""Build offline on a synthetic prefix. The source stays read only."""

import secrets
import sqlite3
import subprocess
import sys
import time
from pathlib import Path

n = int(sys.argv[1])
folder = Path(f"cache-{n}").resolve()
folder.mkdir(mode=0o700, exist_ok=True)
if not (folder / "key").exists():
    (folder / "key").write_bytes(secrets.token_bytes(32))
db = folder / "prefix.sqlite"
source = Path(f"workloads/{n}.sqlite").resolve()
with (
    sqlite3.connect(source.as_uri() + "?mode=ro", uri=True) as src,
    sqlite3.connect(db) as c,
):
    src.backup(c)
    c.execute("delete from log where position>?", (n - 10,))
t = time.monotonic()
r = subprocess.run(
    [
        "sandbox-exec",
        "-p",
        "(version 1)(allow default)(deny network*)",
        str(Path("binary").resolve()),
        "--project",
        "app",
        db,
        "launch",
    ],
    env=dict(HOME=str(folder), RBEL_GRAPH_CACHE=str(folder), RBEL_BUILD_CACHE="1"),
    input=b"",
    capture_output=True,
    timeout=1200,
)
print(n, round(time.monotonic() - t, 3), r.stderr.decode()[-300:], flush=True)
assert (
    r.returncode == 0
    and r.stdout.strip() == b'(array "ready")'
    and f"snapshot saved {n - 10} ".encode() in r.stderr
)
