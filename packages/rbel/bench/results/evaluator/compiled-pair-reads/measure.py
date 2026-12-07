"""Build each fixture with two prepared compilers, then time paired fresh Node VMs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys

PROGRAMS = {
    "swap": "(def run (op) (if (id op 'sample) (let (x y z) '(a b c) "
            "(swap x y z) (list x y z)) nil))",
    "power": "(def run (op) (if (id op 'sample) (^w 2+3i 3) nil))",
    "fraction": "(def run (op) (if (id op 'sample) (+ .05 (/ 19 20)) nil))",
    "walk": "(def run (op) (if (id op 'sample) (even-tail '(a b c d e f g)) nil))\n"
            "(def even-tail (xs) (if xs (odd-tail (cdr xs)) 'even))\n"
            "(def odd-tail (xs) (if xs (even-tail (cdr xs)) 'odd))",
}
HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--pairs", type=int, default=16)
    args = parser.parse_args()
    if args.pairs < 1:
        parser.error("--pairs must be positive")
    pkg, output = args.package.resolve(), args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    (output / "literate").symlink_to(pkg / "literate", target_is_directory=True)
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    env.setdefault("WABT_BIN", str(pkg / "target/bel-wasm-tools/node_modules/wabt/bin"))
    data = {
        "node": subprocess.check_output(["node", "-v"], text=True).strip(),
        "v8": subprocess.check_output(["node", "-p", "process.versions.v8"], text=True).strip(),
        "machine": platform.machine(), "hashes": {}, "samples": [],
    }
    for name, program in PROGRAMS.items():
        src = output / (name + ".rbel")
        src.write_text('(import "literate/bel.rbel.md")\n' + program + '\n')
        for label, compiler in [("baseline", args.baseline), ("candidate", args.candidate)]:
            mod = output / f"{name}-{label}.wasm"
            subprocess.run([sys.executable, compiler.resolve() / "build.py", src,
                            "--rbel", pkg / "target/rbel-wasm-bootstrap/bin/rbel",
                            "--kernel-sources", pkg / "implementation/native/wasm/command",
                            "-o", mod], env=env, check=True)
            data["hashes"][mod.name] = hashlib.sha256(mod.read_bytes()).hexdigest()
    names = list(PROGRAMS)
    for i in range(args.pairs):
        for name in names:
            labels = ["baseline", "candidate"]
            if (i + list(PROGRAMS).index(name)) % 2:
                labels.reverse()
            pair = {"round": i + 1, "name": name, "order": labels}
            for label in labels:
                path = output / f"{name}-{label}.wasm"
                result = subprocess.check_output(["node", HERE / "first.mjs", pkg, path, name], env=env)
                pair[label] = json.loads(result)
            data["samples"].append(pair)
        names = names[1:] + names[:1]
    (output / "measurements.json").write_text(json.dumps(data, indent=2) + "\n")
    for name in PROGRAMS:
        rows = [row for row in data["samples"] if row["name"] == name]
        median = statistics.median
        print(name, {key: round(median(r[key]["first"] for r in rows), 3)
                     for key in ("baseline", "candidate")},
              "median paired saving", round(median(r["baseline"]["first"] - r["candidate"]["first"]
                                                   for r in rows), 3))


if __name__ == "__main__":
    main()
