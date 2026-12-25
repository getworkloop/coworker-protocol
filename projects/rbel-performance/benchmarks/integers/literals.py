"""Check source literals before measuring operations on already loaded values."""

import argparse
from pathlib import Path
import subprocess


def check(cli, flag, source, expected):
    try:
        result = subprocess.run(
            [cli, flag, source], capture_output=True, text=True, timeout=12
        )
    except subprocess.TimeoutExpired:
        raise SystemExit(f"{flag} {source} timed out after 12 seconds") from None
    if result.returncode:
        raise SystemExit(f"{flag} {source} failed: {result.stderr.strip()}")
    if result.stdout != expected + "\n":
        raise SystemExit(f"{flag} {source} expected {expected!r}, got {result.stdout!r}")
    print(flag, source, "=>", expected, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, help="path to the built rbel executable")
    cli = parser.parse_args().cli.resolve(strict=True)

    # Return a small value first to isolate the reader from large output.
    check(cli, "--eval", "(let checkpoint 4096 (<= 1 checkpoint))", "t")
    check(cli, "--read", "4096", "4096")
    check(cli, "--eval", "(if 't 1 4096/2)", "1")
    check(cli, "--eval", "(= 4096/2 2048)", "t")
    check(cli, "--read", "-0006/0004", "-3/2")
    check(cli, "--read", "4095/2", "4095/2")
    check(cli, "--read", "-1/4096", "-1/4096")


if __name__ == "__main__":
    main()
