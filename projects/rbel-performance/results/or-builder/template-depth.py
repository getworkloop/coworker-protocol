from pathlib import Path
import re
from statistics import median
import subprocess

root = Path(__file__).parent
names = ('argument-buffer-timed', 'template-depth-timed')
fixture = root / 'count-case.rbel.md'
for name in names:
    tree = root / name
    subprocess.run(['rustc', '--edition=2021', '-O', tree / 'coworkers/rbel-bootstrap/bootstrap.rs', '-o', tree / 'rbel'], check=True)
times = {name: [] for name in names}
for sample in range(5):
    for name in (names if sample % 2 == 0 else names[::-1]):
        result = subprocess.run([root / name / 'rbel', '--benchmark', fixture], cwd=root, capture_output=True, text=True, check=True)
        total, fast, ns = map(int, re.search(r'^BUILDER_TIMING (\d+) (\d+) (\d+)$', result.stderr, re.M).groups())
        assert total == fast == 8750 and 'CALL_COUNTS 8750 50285 47055' in result.stderr
        builder_ms = ns / 5_000_000
        times[name].append(builder_ms)
        print(name, sample+1, result.stdout.strip(), 'builder_ms', f'{builder_ms:.6f}', flush=True)
for name, observations in times.items():
    print(name, f'{median(observations):.6f} ms (range {min(observations):.6f}–{max(observations):.6f})', flush=True)
