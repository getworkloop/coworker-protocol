"""Check a short workload with fresh alternating process pairs in groups."""
import json
from pathlib import Path
from statistics import median
import subprocess
import sys

baseline, trial, output = sys.argv[1:]
runner = Path(__file__).resolve().parents[1] / 'json-regions/pairs.py'
doc = 'areas/rbel/benchmark-0-micro.rbel.md'
primary = 'bel-append-eight'
with open(output, 'x') as out:
    for stage, count, binary in [('noise', 5, baseline), ('repeat', 10, trial)]:
        medians = []
        for index in range(count):
            import tempfile
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'pairs.jsonl'
                subprocess.run([sys.executable, runner, baseline, binary, '10', doc,
                                primary, path], stdout=subprocess.DEVNULL, check=True)
                pairs = [json.loads(line) for line in path.read_text().splitlines()]
            values = [[p['A'][primary], p['B'][primary]] for p in pairs]
            changes = [100 * (b / a - 1) for a, b in values]
            assert len(values) == 10
            medians.append(median(changes))
            print(json.dumps(dict(stage=stage, group=index + 1, seconds_ab=values,
                                  change_pct=changes, median_pct=medians[-1])), file=out, flush=True)
        print(stage, 'median', median(medians), 'absolute', median(map(abs, medians)),
              'slower', sum(x > 0 for x in medians), 'of', count, flush=True)
