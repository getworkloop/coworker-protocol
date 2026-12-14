"""Keep the existing build command working while CI moves to RBel."""
from pathlib import Path
import subprocess
import sys

if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit("usage: python3 config/ci.py <rbel> [--check]")
    root = Path(__file__).resolve().parents[1]
    command = [Path(sys.argv[1]).resolve(), "config/ci.rbel.md", *sys.argv[2:]]
    raise SystemExit(subprocess.call(command, cwd=root))
