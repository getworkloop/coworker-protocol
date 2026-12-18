"""Validate only disposable, closed launch logs. Never emit customer data."""

import json
import collections
import sqlite3


def inventory(db):
    states = {}
    counts = collections.Counter()

    def check(e):
        if e[1] == ["symbol", "batch"]:
            for x in e[2:]:
                check(x)
        elif e[1] == ["symbol", "commit"]:
            for r in e[3][1:]:
                if ["symbol", "response"] in r[1]:
                    for f in r[4][1:]:
                        if f[1] == ["symbol", "state"]:
                            states[str(r[1])] = f[2][-1]
                if ["symbol", "message"] in r[1]:
                    counts["message"] += 1

    for i, (n, x) in enumerate(
        db.execute("select position,entry from log order by position"), 1
    ):
        assert i == n
        check(json.loads(x))
    assert set(states.values()) <= {"completed", "stopped"}
    return i, dict(collections.Counter(states.values())), dict(counts)


if __name__ == "__main__":
    from pathlib import Path
    import sys

    for p in sys.argv[1:]:
        print(
            inventory(
                sqlite3.connect(Path(p).resolve().as_uri() + "?mode=ro", uri=True)
            )
        )
