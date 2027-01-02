"""Compare Desktop opening reads on a synthetic launch log, without networking.

Run python3 bench_open.py --seed /tmp/open.sqlite once, then run
python3 bench_open.py /tmp/open.sqlite in each checkout with a built rbel-log.
Add --uuid-ids when seeding to model Desktop's 36-character send IDs.
Each measurement uses a private copy and reports digests for comparison.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import statistics
import tempfile
from time import monotonic

from test_coworkers import store_session


def seed(path, uuid_ids=False):
    with store_session(path, "launch") as call:
        call("catalog", "dan")
        for i in range(180):
            if i % 10 == 0:
                room = call("create", "dan", f"r{i}", f"Topic {i}", 1, 0)[1]
            author = "dan" if i % 3 else "randall"
            body = f"@dan question {i}" if i % 15 == 0 else f"test message {i}"
            # A fixed UUID prefix and varied suffix make comparisons repeatable.
            key = f"01948209-39ff-7a0c-9d18-{i * 982451653:012x}" if uuid_ids else f"m{i}"
            sent = call("send", author, key, body, room, i + 1)
            if i % 50 == 0:
                message = sent[1][1][3][2]
                result = call("reactions", "dan", f"react{i}", [message, "add", "👍"], room)
                if result[1] != "reacted":
                    raise RuntimeError(f"Could not seed reaction {result}")


def measure(path):
    operations = ("desktop-catalog", "history-index", "positions", "schedules", "stops",
                  "pending", "history-attention", "reaction-history")
    samples = {op: [] for op in operations}
    digests = {}
    start = monotonic()
    with store_session(path, "launch") as call:
        startup = monotonic() - start
        position = call("log-position")
        for _ in range(3):
            for op in operations:
                start = monotonic()
                result = call(op, "dan")
                samples[op].append(monotonic() - start)
                digest = hashlib.sha256(json.dumps(result).encode()).hexdigest()
                if result[0] != op or digests.setdefault(op, digest) != digest:
                    raise RuntimeError(f"Inconsistent {op} response")
        if position != call("log-position"):
            raise RuntimeError("Opening reads advanced the graph")
    print(json.dumps(dict(startup=round(startup, 4), digests=digests,
                          first_seconds={k: round(v[0], 4) for k, v in samples.items()},
                          median_seconds={k: round(statistics.median(v), 4)
                                          for k, v in samples.items()})))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument("--seed", action="store_true")
    parser.add_argument("--uuid-ids", action="store_true")
    args = parser.parse_args()
    if args.uuid_ids and not args.seed:
        parser.error("--uuid-ids requires --seed")
    with tempfile.TemporaryDirectory() as folder:
        copy = Path(folder) / "open.sqlite"
        if args.seed:
            seed(copy, args.uuid_ids)
            with copy.open("rb") as source, args.path.open("xb") as target:
                shutil.copyfileobj(source, target)
        else:
            shutil.copyfile(args.path, copy)
            measure(copy)
