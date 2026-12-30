"""Run one process per size. CSV is complete only after successful exit."""
import os
import pathlib
import subprocess
import sys
import time

os.chdir(pathlib.Path(__file__).parent)
pathlib.Path("raw").mkdir(exist_ok=True)
sizes = [1000, 10000, 100000, 1000000]
for n in map(int, sys.argv[1:] or sizes):
    if n not in sizes:
        raise ValueError(f"select one of {sizes}")
    path = pathlib.Path(f"raw/{n}")
    start = time.monotonic()
    print("start", n, time.ctime(), flush=True)
    with path.with_suffix(".log").open("w") as log, path.with_suffix(".partial").open("w") as out:
        print(time.ctime(), os.getloadavg(), file=log, flush=True)
        subprocess.run(["out/tree", str(n)], check=True, stdout=out, stderr=log, timeout=480)
        print(time.ctime(), os.getloadavg(), "wall", time.monotonic() - start, file=log)
    path.with_suffix(".partial").replace(path.with_suffix(".csv"))
    print("complete", n, time.ctime(), flush=True)
