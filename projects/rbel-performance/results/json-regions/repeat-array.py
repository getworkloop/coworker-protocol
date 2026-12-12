"""Repeat the empty array probe without timing setup or skipping a check."""
import argparse
import json
from pathlib import Path
from statistics import median
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('baseline')
parser.add_argument('candidate')
parser.add_argument('output')
args = parser.parse_args()
source = (Path(__file__).resolve().parents[2] / 'benchmarks/decode-scaling.rbel.md').read_text()
prefix, block = source.split('```rbel id=decode-empty-array example\n')
setup = prefix.split('```rbel id=')[0]
body = block.split('```')[0]
group = setup + ''.join(f'```rbel id=array-{n} example\n{body}```\n\n' for n in range(20))


def samples(executable, path):
    result = subprocess.check_output([executable, '--benchmark', path], text=True)
    rows = result.splitlines()
    if len(rows) != 20:
        raise ValueError(result)
    return [float(line.split()[1]) for line in rows]


with tempfile.TemporaryDirectory() as temp, open(args.output, 'x') as out:
    path = Path(temp) / 'array.rbel.md'
    path.write_text(group)
    for stage, count, other in [('noise', 5, args.baseline), ('repeat', 10, args.candidate)]:
        gains = []
        for i in range(count):
            order = 'AB' if i % 2 == 0 else 'BA'
            pair = {k: samples(args.baseline if k == 'A' else other, path) for k in order}
            gain = 100 * (1 - median(pair['B']) / median(pair['A']))
            gains.append(gain)
            print(json.dumps(dict(stage=stage, order=order, **pair)), file=out, flush=True)
        print(stage, 'median gain', median(gains), 'absolute median', median(map(abs, gains)))
