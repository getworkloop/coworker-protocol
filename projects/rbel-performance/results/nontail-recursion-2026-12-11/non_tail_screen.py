import json
import statistics
import subprocess
import time
from pathlib import Path

root = Path.home() / 'pgo-followup-studio'
checkout = Path.home() / 'code/getworkloop/coworker-protocol--json-baseline-5df'
doc = root / 'json-nontail-benchmark.rbel.md'
output = root / 'non-tail-screen.jsonl'

def sample(binary):
    result = subprocess.run([str(root / binary), '--benchmark', str(doc)], cwd=checkout,
                            capture_output=True, text=True, check=True)
    if result.stderr:
        raise RuntimeError(result.stderr)
    return {k: float(v) for k, v in (line.split() for line in result.stdout.splitlines())}

with output.open('w', buffering=1) as f:
    baseline_pairs = []
    for cohort in ('aa', 'screen'):
        if cohort == 'screen':
            thresholds = {key: max(2.0, statistics.median(
                abs(pair[1][key] / pair[0][key] - 1) * 100 for pair in baseline_pairs))
                for key in baseline_pairs[0][0]}
            f.write(json.dumps({'threshold_percent': thresholds}) + '\n')
        for i in range(5):
            order = ('pgo-5df', 'pgo-5df') if cohort == 'aa' else (
                ('pgo-5df', 'non-tail-candidate') if i % 2 == 0 else ('non-tail-candidate', 'pgo-5df'))
            values = [sample(binary) for binary in order]
            if cohort == 'aa':
                baseline_pairs.append(values)
            f.write(json.dumps({'cohort': cohort, 'pair': i + 1, 'order': order,
                                'samples': values, 'timestamp': time.time()}) + '\n')
    f.write(json.dumps({'complete': True}) + '\n')
