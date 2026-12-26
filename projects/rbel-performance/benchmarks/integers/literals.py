"""Check source literals before measuring operations on already loaded values."""

import argparse
from pathlib import Path
import subprocess


def check(cli, flag, source, expected):
    command = ["wasmtime", cli] if cli.suffix == ".wasm" else [cli]
    try:
        result = subprocess.run(
            [*command, flag, source], capture_output=True, text=True, timeout=12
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
    parser.add_argument("cli", type=Path, help="path to the native CLI or its WASI .wasm file")
    cli = parser.parse_args().cli.resolve(strict=True)

    # Return a small value first to isolate the reader from large output.
    check(cli, "--eval", "(let checkpoint 4096 (<= 1 checkpoint))", "t")
    check(cli, "--read", "4096", "4096")
    check(cli, "--eval", "(if 't 1 4096/2)", "1")
    check(cli, "--eval", "(= 4096/2 2048)", "t")
    check(cli, "--read", "-0006/0004", "-3/2")
    check(cli, "--read", "4095/2", "4095/2")
    check(cli, "--read", "-1/4096", "-1/4096")

    # Use a fresh process per edit. Only the last digit of a length is
    # shared with bel/i1. Read through the number again after each write.
    for length, digit, shared in [(1026, "other", "nil"), (1025, "t", "t")]:
        source = (
            f"(let size (length (second (bel/numr {length}))) "
            "(let cell (drop (second (bel/numr size)) 1024) "
            f"(do (bel/xar cell '{digit}) "
            "(list (identical? cell bel/i1) "
            "(first (drop (second (bel/numr size)) 1024))))))"
        )
        check(cli, "--eval", source, f"({shared} {digit})")


if __name__ == "__main__":
    main()
