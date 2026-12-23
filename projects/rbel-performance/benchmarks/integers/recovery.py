"""Drive the checked Hello Assistant restart fixture against disposable SQLite files."""

import os
import subprocess
import tempfile
import time
import sys
from pathlib import Path

host = Path(sys.argv[1]).resolve()
os.environ["DYLD_LIBRARY_PATH"] = str(host.parent)
fixture = Path("projects/teamworkloop/recovery.rbel.md")
print("pass\tstage\tms\tbytes\tstatus", flush=True)
for i in range(1, 4):
    with tempfile.TemporaryDirectory(dir="tmp") as d:
        db = Path(d) / "graph.sqlite"
        for stage, expected in zip(
            ("create", "resume", "retry"), ("model 2", "model 4", "4")
        ):
            t = time.monotonic()
            p = subprocess.run(
                [host, db, fixture], capture_output=True, text=True, timeout=60
            )
            elapsed = round((time.monotonic() - t) * 1000, 2)
            if p.returncode or p.stdout.strip() != expected:
                raise RuntimeError((p.stdout[:150], p.stderr[:350]))
            print(i, stage, elapsed, db.stat().st_size, "ok", sep="\t", flush=True)
