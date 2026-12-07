"""Compare first-call latency on alternating fresh Bel VMs."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import tempfile

BENCH = Path(__file__).resolve().parents[2] / "bench/evaluator-cases.mjs"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkpoint", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("-o", "--output", required=True, type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    modules = {"checkpoint": args.checkpoint.resolve(), "candidate": args.candidate.resolve()}
    if output.suffix != ".json" or output in modules.values():
        parser.error("choose a .json output distinct from the Wasm inputs")
    results = {
        "seed": args.seed,
        "node": subprocess.check_output(["node", "--version"], text=True).strip(),
        "machine": platform.machine(),
        "moduleSha256": {name: hashlib.sha256(path.read_bytes()).hexdigest() for name, path in modules.items()},
        "runs": [],
    }
    operations = ("character", "digits")
    for reverse in (False, True, True, False):
        for op in operations:
            order = reversed(modules) if reverse else iter(modules)
            for name in order:
                data = subprocess.check_output(["node", BENCH, modules[name], str(args.seed),
                                                "--first=" + op, "--time-link"])
                run = json.loads(data)
                results["runs"].append({"build": name, "operation": op, **run})
                print(f"{name:<10} {op:<10} {run['samples'][0]['ms']:9.2f} ms", flush=True)
    results["medianMs"] = {
        build: {op: median(run["samples"][0]["ms"] for run in results["runs"]
                           if run["build"] == build and run["operation"] == op) for op in operations}
        for build in modules
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode="w", dir=output.parent, delete=False) as staged:
        json.dump(results, staged, indent=2)
        staged.write("\n")
    os.replace(staged.name, output)
    print(json.dumps(results["medianMs"], indent=2))


if __name__ == "__main__":
    main()
