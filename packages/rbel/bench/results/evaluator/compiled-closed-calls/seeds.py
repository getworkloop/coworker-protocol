"""Compare fresh-VM first results and eight following coins across fixed seeds."""

import json
from pathlib import Path
import subprocess
import sys


def main():
    package, previous, candidate, output = map(Path, sys.argv[1:])
    runner = Path(__file__).with_name("first.mjs")
    rows = []
    for index, seed in enumerate([*range(32), 42, 57, 99]):
        modules = [("checkpoint", previous), ("candidate", candidate)]
        row = {"seed": seed}
        for name, path in reversed(modules) if index % 2 else modules:
            row[name] = json.loads(subprocess.check_output([
                "node", runner, package, path, "digits", str(seed)]))
        assert row["checkpoint"]["digest"] == row["candidate"]["digest"], seed
        rows.append(row)
    output.write_text(json.dumps(rows, indent=2) + "\n")


if __name__ == "__main__":
    main()
