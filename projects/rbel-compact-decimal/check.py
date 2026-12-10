#!/usr/bin/env python3
"""Check the experimental compact decimal reader with a built RBel executable."""
import argparse
import json
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "projects/rbel-compact-decimal/decimal.rbel.md"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("rbel")
args = parser.parse_args()
binary = str(Path(args.rbel).resolve())


def run(expression, expected):
    start = time.monotonic()
    result = subprocess.run(
        [binary, "--eval-with", str(DOC), expression], cwd=ROOT,
        capture_output=True, text=True, timeout=3, check=True,
    )
    actual = result.stdout.strip()
    if actual != expected:
        raise AssertionError(f"{expression}: expected {expected!r}, got {actual!r}")
    print(f"{time.monotonic() - start:.3f}s {expression}", flush=True)


cases = [
    ("1e-3", "1", 0, "-3"),
    ("1e-4", "1", 0, "-4"),
    ("1e-8", "1", 0, "-8"),
    ("1e-20", "1", 0, "-20"),
    ("0.1234567890123456789", "01234567890123456789", 19, "0"),
    ("-1.25e-8", "-125", 2, "-8"),
    ("1000", "1000", 0, "0"),
    ("9007199254740993", "9007199254740993", 0, "0"),
    ("9007199254740993.0", "90071992547409930", 1, "0"),
    ("-0.00E+0003", "-000", 2, "+0003"),
    ("1e1000", "1", 0, "1000"),
    ("1e10000", "1", 0, "10000"),
    ("1e-999999999999999999999999", "1", 0, "-999999999999999999999999"),
]
for source, coefficient, scale, exponent in cases:
    literal = json.dumps(source)
    run(f"(repro/compact-decimal-parts (repro/compact-decimal {literal}))",
        f"({json.dumps(coefficient)} {scale} {json.dumps(exponent)})")
    run(f"(repro/compact-decimal-to-text (repro/compact-decimal {literal}))", literal)

for source in ["", "+1", "01", "1.", "1e+", "1x", "--1", "1 2"]:
    run(f"(onerr 'invalid (repro/compact-decimal {json.dumps(source)}))", "invalid")

run('''(let (value rest) (repro/compact-json-reader "1e-8,rest")
  (list (repro/compact-decimal-to-text value) rest))''', '("1e-8" ",rest")')
run("(onerr 'invalid (repro/compact-json-reader \"1e,rest\"))", "invalid")
run('''(let input (append "1e-8" nil)
  (let value (repro/compact-decimal input)
    (do (xar input \\2)
        (let out (repro/compact-decimal-to-text value)
          (xar out \\3)
          (repro/compact-decimal-to-text value)))))''', '"1e-8"')
run('''(let value (repro/compact-decimal "-1.25e-8")
  (let parts (repro/compact-decimal-parts value)
    (xar (car parts) \\9)
    (xar (caddr parts) \\9)
    (repro/compact-decimal-parts value)))''', '("-125" 2 "-8")')
print("All compact decimal checks passed.")
