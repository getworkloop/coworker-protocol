#!/usr/bin/env python3
"""Run bounded, independently reproducible JSON number probes."""
import argparse
import subprocess
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CASES = [
    ('fraction exponent -8', '(repro/json-number "1e-8")', 3),
    ('fraction exponent -20', '(repro/json-number "1e-20")', 3),
    ('fraction long mantissa', '(repro/json-number "0.1234567890123456789")', 3),
    ('fraction exponent -3, discard', '(do (repro/json-number "1e-3") (quote done))', 3),
    ('fraction exponent -4, discard', '(do (repro/json-number "1e-4") (quote done))', 3),
    ('division 1 by 100, discard', '(do (/ 1 100) (quote done))', 3),
    ('division twice by 10, discard', '(do (/ (/ 1 10) 10) (quote done))', 3),
    ('integer exponent 1000', '(len (rbel/integer/to-text (repro/json-number "1e1000")))', 10),
    ('integer exponent 10000', '(len (rbel/integer/to-text (repro/json-number "1e10000")))', 4),
    ('compact representation', '(rbel/integer/compact? (repro/json-number "1000"))', 3),
    ('compact addition', '(let value (repro/json-number "1000") (onerr (quote unsupported) (+ value 1)))', 3),
    ('compact equality', '(let value (repro/json-number "1000") (onerr (quote unsupported) (= value 1000)))', 3),
    ('large integer control', '(rbel/integer/to-text (repro/json-number "9007199254740993"))', 3),
    ('integral decimal control', '(rbel/integer/to-text (repro/json-number "9007199254740993.0"))', 3),
]

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('rbel', help='Path to an already-built RBel executable')
args = parser.parse_args()
for name, expression, timeout in CASES:
    started = time.monotonic()
    try:
        result = subprocess.run(
            [str(Path(args.rbel).resolve()), '--eval-with', str(HERE / 'reader.rbel.md'), expression],
            cwd=ROOT, capture_output=True, text=True, timeout=timeout, check=False,
        )
        elapsed = time.monotonic() - started
        output = result.stdout.strip() or result.stderr.strip() or '(no output)'
        print(f'{name}: {elapsed:.2f}s, exit {result.returncode}, {output}', flush=True)
    except subprocess.TimeoutExpired:
        print(f'{name}: timed out after {timeout}s', flush=True)
