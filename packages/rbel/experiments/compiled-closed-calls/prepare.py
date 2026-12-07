"""Prepare an opt-in Bel-to-Wasm compiler for closed calls with random effects."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def patch_backend(original, patched, patch):
    shutil.copytree(original, patched, ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
    with (HERE / patch).open("rb") as stream:
        subprocess.run(["patch", "-s", "-F", "0", "-p1"], cwd=patched, stdin=stream, check=True)


def prepare(package, output, depth, budget):
    if output.exists() or output.is_symlink():
        raise ValueError(f"choose a new output directory: {output}")
    package = package.resolve(strict=True)
    backend = package / "experiments/compiled-call-chains"
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="rbel-closed-", dir=output.parent) as tmp:
        work = Path(tmp)
        runtime, oracle = work / "compiler", work / "oracle"
        patch_backend(backend, oracle, "oracle.patch")
        patch_backend(backend, runtime, "runtime.patch")
        for name in ("partial.mjs", "partial.h", "sites.py", "emit.py", "closed_driver.py"):
            shutil.copyfile(HERE / name, runtime / name)
        (runtime / "closed-settings.json").write_text(json.dumps({
            "package": str(package), "depth": depth, "budget": budget}))
        # Initialize only the compiler's known library. The input program goes
        # through the reader later, and its entry point never runs during a build.
        (work / "literate").symlink_to(package / "literate", target_is_directory=True)
        library = work / "library.rbel"
        library.write_text('(import "literate/bel.rbel.md")\n(def run (_) nil)\n')
        env = dict(os.environ)
        env.setdefault("WABT_BIN", str(package / "target/bel-wasm-tools/node_modules/wabt/bin"))
        subprocess.run([sys.executable, oracle / "build.py", library, "-o", runtime / "oracle.wasm",
                        "--rbel", package / "target/rbel-wasm-bootstrap/bin/rbel",
                        "--kernel-sources", package / "implementation/native/wasm/command"],
                       check=True, env=env)
        runtime.rename(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--package", type=Path, default=HERE.parent.parent)
    parser.add_argument("--depth", type=int, choices=range(1, 25), default=16, metavar="1..24")
    parser.add_argument("--budget", type=int, default=12288,
                        help="maximum symbolic evaluator invocations per input program")
    args = parser.parse_args()
    if args.budget < 1:
        parser.error("supply a positive budget")
    try:
        prepare(args.package, args.output.resolve(), args.depth, args.budget)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, str(error) + "\n")


if __name__ == "__main__":
    main()
