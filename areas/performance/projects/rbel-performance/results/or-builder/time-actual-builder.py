from pathlib import Path
import re
from statistics import median
import subprocess

root = Path(__file__).parent
timed = root / 'argument-buffer-timed'
binary = timed / 'rbel'
subprocess.run(['rustc', '--edition=2021', '-O', timed / 'coworkers/rbel-bootstrap/bootstrap.rs', '-o', binary], check=True)
fixture = root / 'count-case.rbel.md'
samples = []
for _ in range(5):
    result = subprocess.run([binary, '--benchmark', fixture], cwd=root, capture_output=True, text=True, check=True)
    print(result.stdout.strip(), flush=True)
    print(result.stderr.strip(), flush=True)
    total, fast, ns = map(int, re.search(r'^BUILDER_TIMING (\d+) (\d+) (\d+)$', result.stderr, re.M).groups())
    assert total == 8750
    if total == fast:
        samples.append(ns / 5_000_000)
    print(f'{fast/total:.3%} of builder calls took the timed path. That path took {ns/5_000_000:.6f} ms per cons.', flush=True)
if len(samples) == 5:
    print(f'All builder invocations per cons median {median(samples):.6f} ms (range {min(samples):.6f}–{max(samples):.6f} ms)', flush=True)
