# /// script
# dependencies = ["ruamel.yaml==0.19.1"]
# ///
"""Compare the same workflow in source order, sorted order and with host-decoded strings."""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import time

from ruamel.yaml import YAML

WORKFLOW = Path(__file__).resolve().parents[3] / ".github/workflows/rbel-tests.yml"
INPUT = runpy.run_path(str(Path(__file__).resolve().parents[3] / "experiments/rbel-yaml/input_values.py"))
CASES = ("source", "sorted", "bridge")


def literal(value):
    """Construct the records and lists used by the YAML writer without JSON decoding."""
    if isinstance(value, dict):
        fields = [f"({literal(k)} {literal(v)})" for k, v in value.items()]
        return "(" + " ".join(fields) + ")" if fields else "empty-record"
    if isinstance(value, list):
        INPUT["check_sequence"](value)
        return "(" + " ".join(map(literal, value)) + ")" if value else "empty-list"
    if value is True:
        return "t"
    return json.dumps(value, ensure_ascii=False).replace("\\n", "\n")


def document(case, workflow):
    if case == "bridge":
        expr = INPUT["expression"](workflow)
    else:
        expr = "'" + literal(workflow)
    return f"""```rbel code
(set start (rbel/warn "begin"))
(set input {expr})
(set ready (rbel/warn "ready"))
(set output (std/yaml/encode input))
(set done (rbel/warn "encoded"))
(set written (rbel/write-text output rbel/stdout))
```
"""


def parse(data):
    return YAML(typ="safe", pure=True).load(data)


def measure(binary, path, expected):
    with tempfile.TemporaryFile() as output:
        started = time.perf_counter()
        with subprocess.Popen([binary, path], stdout=output, stderr=subprocess.PIPE) as proc:
            marks = {}
            for line in proc.stderr:
                now = time.perf_counter()
                key = line.decode().strip()
                if key in ("begin", "ready", "encoded"):
                    marks[key] = now
                    if key == "ready":
                        print(f"{path.name.split('.')[0]}: input {now - marks['begin']:.3f}s", flush=True)
                else:
                    print(key, flush=True)
            proc.wait()
            elapsed = time.perf_counter() - started
            if proc.returncode:
                raise SystemExit(f"{path}: RBel exited with {proc.returncode}")
        output.seek(0)
        data = output.read()
    # JSON comparison preserves key order and distinguishes booleans from numbers.
    if json.dumps(parse(data)) != json.dumps(expected):
        raise SystemExit(f"{path}: workflow values or key order changed")
    print(f"{path.name.split('.')[0]}: YAML {marks['encoded'] - marks['ready']:.3f}s, "
          f"total {elapsed:.3f}s, {len(data)} bytes verified", flush=True)
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--case", choices=CASES, action="append")
    parser.add_argument("--workflow", type=Path, default=WORKFLOW)
    parser.add_argument("--emit", type=Path, help="write standalone profiler inputs instead of running")
    args = parser.parse_args()
    raw = args.workflow.read_bytes()
    workflow = parse(raw)
    ordered = json.loads(json.dumps(workflow, sort_keys=True))
    print(f"{args.workflow.name}: {len(raw)} bytes, SHA-256 {hashlib.sha256(raw).hexdigest()}", flush=True)
    with tempfile.TemporaryDirectory() as temp:
        directory = args.emit or Path(temp)
        directory.mkdir(parents=True, exist_ok=True)
        results = {}
        for case in args.case or CASES:
            path = directory / f"{case}.rbel.md"
            path.write_text(document(case, workflow if case == "source" else ordered))
            if not args.emit:
                results[case] = measure(args.binary.resolve(), path,
                                        workflow if case == "source" else ordered)
        if "sorted" in results and "bridge" in results and results["sorted"] != results["bridge"]:
            raise SystemExit("Sorted literal and JSON bridge produced different YAML bytes")


if __name__ == "__main__":
    main()
