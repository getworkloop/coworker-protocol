"""Build matched modules or time two batches of first calls in fresh default Node processes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parent
EXPRESSIONS = {
    "fraction": "(+ .05 (/ 19 20))",
    "reader": '''(read '("[cons _ 'b]"))''',
    "power": "(^w 2+3i 3)",
    "swap": "(let (x y z) '(a b c)\n    (swap x y z)\n    (list x y z))",
    "prs": r'''(prs 'what \ "he said")''',
    "record": "(record\n    (pr 'what)\n    (pr \\ )\n    (pr \"he said\"))",
}
PROGRAMS = {"range": "(def run (op) (if (id op 'init) nil (in-range op)))\n"
                     "(def in-range (x) (<= 2 x 16))"}
PROGRAMS.update({k: f"(def run (op) (if (id op 'sample) {v} nil))" for k, v in EXPRESSIONS.items()})
SIDES = ("parent", "candidate")


def build(args):
    package, output = args.package.resolve(), args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    (output / "literate").symlink_to(package / "literate", target_is_directory=True)
    cli = args.rbel or package / "target/rbel-wasm-bootstrap/bin/rbel"
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    env.setdefault("WABT_BIN", str(package / "target/bel-wasm-tools/node_modules/wabt/bin"))
    hashes = {}
    for name, body in PROGRAMS.items():
        path = output / (name + ".rbel")
        source = '(import "literate/bel.rbel.md")\n' + body + "\n"
        # A caller can supply the original guide fixture to preserve its embedded source path.
        if path.exists():
            if path.read_text() != source:
                raise ValueError(f"input does not match the recorded workload: {path}")
        else:
            path.write_text(source)
        for side, compiler in zip(SIDES, (args.parent, args.candidate)):
            module = output / f"{name}-{side}.wasm"
            subprocess.run([sys.executable, compiler.resolve() / "build.py", path,
                            "--rbel", cli, "--kernel-sources", package / "implementation/native/wasm/command",
                            "-o", module], env=env, check=True)
            hashes[module.name] = hashlib.sha256(module.read_bytes()).hexdigest()
    (output / "modules.json").write_text(json.dumps(hashes, indent=2) + "\n")


def measure(args):
    if os.environ.get("NODE_OPTIONS") or os.environ.get("NODE_V8_COVERAGE"):
        raise ValueError("use default Node with coverage disabled")
    names = list(PROGRAMS)
    files = json.loads((args.output / "modules.json").read_text())
    if set(files) != {f"{name}-{side}.wasm" for name in names for side in SIDES}:
        raise ValueError("the build manifest must contain both modules for every workload")
    for file, digest in files.items():
        if hashlib.sha256((args.output / file).read_bytes()).hexdigest() != digest:
            raise ValueError(f"module changed since the build: {file}")
    with (args.output / "pairs.jsonl").open("x", buffering=1) as log:
        for batch in (1, 2):
            rng = random.Random(46613 + batch)
            firsts = {name: [] for name in names}
            for block in range(6):
                first_side = {name: rng.randrange(2) for name in names}
                for turn in (0, 1):
                    order = rng.sample(names, len(names))
                    for name in order:
                        sides = SIDES if first_side[name] == turn else SIDES[::-1]
                        row = dict(batch=batch, round=2 * block + turn + 1, name=name, first=sides[0])
                        for side in sides:
                            module = args.output / f"{name}-{side}.wasm"
                            raw = subprocess.check_output(["node", HERE / "first.mjs", args.package, module, name])
                            row[side] = json.loads(raw)
                        log.write(json.dumps(row, separators=(",", ":")) + "\n")
                        firsts[name].append(row["candidate"]["firstMs"])
            for name in names:
                print(f"batch {batch} {name}: {statistics.median(firsts[name]):.3f} ms", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("build", help="prepare both sides in a fresh output directory")
    for key in ("package", "parent", "candidate", "output"):
        make.add_argument(key, type=Path)
    make.add_argument("--rbel", type=Path, help="path to a source-matched bootstrap CLI")
    time = commands.add_parser("time", help="measure the modules built in the output directory")
    time.add_argument("package", type=Path)
    time.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.command == "build":
        build(args)
    else:
        measure(args)
