import argparse
import json
import re
from pathlib import Path
import statistics
import subprocess

root = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument('out', type=Path)
parser.add_argument('runs', type=int)
parser.add_argument('executables', type=Path, nargs='+')
parser.add_argument('--fixture', type=Path, default=root / 'prepared.rbel.md')
args = parser.parse_args()
out = root / args.out
executables = args.executables
assert len(set(path.name for path in executables)) == len(executables)
expected = set(re.findall(r'^`{3}rbel id=([^ ]+)', args.fixture.read_text(), re.MULTILINE))
assert expected
out.mkdir()
cases = {}
for sample in range(args.runs):
    order = executables if sample % 2 == 0 else list(reversed(executables))
    for binary in order:
        raw = subprocess.check_output([binary, '--benchmark', args.fixture], text=True)
        (out / f'{sample + 1}-{binary.name}.txt').write_text(raw)
        seen = set()
        for line in raw.splitlines():
            case, seconds = line.split()
            assert case not in seen
            seen.add(case)
            cases.setdefault(case, {}).setdefault(binary.name, []).append(round(float(seconds) * 1e9))
        assert seen == expected
summary = {
    case: {name: {'samples_ns': values, 'median_ns': statistics.median(values),
                  'min_ns': min(values), 'max_ns': max(values)}
           for name, values in modes.items()}
    for case, modes in cases.items()
}
(out / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps(summary, indent=2))
