"""Run checked benchmark documents in serial, alternating process pairs."""
import argparse
import json
import statistics
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('baseline')
parser.add_argument('candidate')
parser.add_argument('count', type=int)
parser.add_argument('document')
parser.add_argument('primary')
parser.add_argument('output')
parser.add_argument('--baseline-root', default='.')
parser.add_argument('--candidate-root', default='.')
args = parser.parse_args()


def measure(binary, root):
    result = subprocess.run([Path(binary).resolve(), '--benchmark', args.document],
                            cwd=root, capture_output=True, text=True)
    if result.returncode:
        raise SystemExit(result.stderr[-2000:])
    rows = [line.split() for line in result.stdout.splitlines()]
    readings = {name: float(seconds) for name, seconds in rows}
    if len(rows) != len(readings) or any(v <= 0 for v in readings.values()):
        raise ValueError('Invalid or duplicate benchmark results')
    return readings


gains = []
with open(args.output, 'x') as out:
    for i in range(args.count):
        order = 'BA' if i % 2 else 'AB'
        pair = {key: measure(args.baseline, args.baseline_root) if key == 'A'
                else measure(args.candidate, args.candidate_root)
                for key in order}
        if pair['A'].keys() != pair['B'].keys():
            raise ValueError('Different workloads')
        a, b = [pair[k][args.primary] for k in 'AB']
        gain = 100 * (1 - b / a)
        gains.append(gain)
        print(json.dumps(dict(order=order, **pair)), file=out, flush=True)
        print(i + 1, order, a, b, round(gain, 3), flush=True)
print('median gain', statistics.median(gains), 'median absolute difference',
      statistics.median(map(abs, gains)), 'wins', sum(g > 0 for g in gains))
