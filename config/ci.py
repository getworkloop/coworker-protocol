"""Render the checked-in CI files or check them without writing."""
import argparse
from pathlib import Path
import subprocess

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("rbel", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    command = [args.rbel.resolve(), "config/ci.rbel.md"]
    if args.check:
        command.append("--check")
    raise SystemExit(subprocess.call(command, cwd=root))
