"""Prepare the experimental Bel compiler for closed loops and random retries."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from instrument import instrument
from sequence import generate

HERE = Path(__file__).resolve().parent


def prepare(package, output, depth, budget):
    if output.exists() or output.is_symlink():
        raise ValueError(f"choose a new output directory: {output}")
    output.parent.mkdir(parents=True, exist_ok=True)
    upstream = package / "experiments/compiled-closed-calls"
    with tempfile.TemporaryDirectory(prefix="rbel-effect-loops-", dir=output.parent) as tmp:
        work = Path(tmp)
        backend = work / "compiler"
        compiler = package / "target/rbel-wasm-bootstrap/bin/rbel"
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        env.setdefault("WABT_BIN", str(package / "target/bel-wasm-tools/node_modules/wabt/bin"))
        subprocess.run([sys.executable, upstream / "prepare.py", backend, "--package", package,
                        "--depth", str(depth), "--budget", str(budget)], check=True, env=env)
        with (HERE / "backend.patch").open("rb") as patch:
            subprocess.run(["patch", "-s", "-F", "0", "-p1"], cwd=backend, stdin=patch, check=True)
        for name in ("partial.mjs", "partial.h", "state-keys.mjs", "transitions.mjs",
                     "closed-loop.h", "cache-guard.h", "trial-budget.h",
                     "local-blocks.mjs", "local-blocks.h"):
            shutil.copyfile(HERE / name, backend / name)
        (work / "literate").symlink_to(package / "literate", target_is_directory=True)
        library = work / "library.rbel"
        library.write_text('(import "literate/bel.rbel.md")\n(def run (_) nil)\n')
        wat, machine = work / "machine.wat", backend / "machine.wasm"
        subprocess.run([compiler, "emit", library, "-o", wat], env=env, check=True)
        sys.path.insert(0, str(backend))
        from build import tool
        wat.write_text(instrument(wat.read_text()))
        assembler = tool("wat2wasm", "WAT2WASM", Path(env["WABT_BIN"]))
        subprocess.run([assembler, wat, "-o", machine], env=env, check=True)
        # The expansion is taken from this exact library, before reading any user code.
        expansion = work / "expanded.json"
        reference = backend / "library-reference.json.gz"
        subprocess.run(["node", HERE / "expand.mjs", package, machine, reference, "nof", expansion],
                       check=True, env=env)
        generate(expansion, reference, backend / "sequence-spec.inc")
        backend.rename(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--package", type=Path, default=HERE.parent.parent)
    parser.add_argument("--depth", type=int, choices=range(1, 25), default=16)
    parser.add_argument("--budget", type=int, default=12288)
    args = parser.parse_args()
    if args.budget < 1:
        parser.error("supply a positive exploration budget")
    try:
        prepare(args.package.resolve(strict=True), args.output.resolve(), args.depth, args.budget)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, str(error) + "\n")
