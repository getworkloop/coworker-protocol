import json
import statistics
import subprocess
import time
from pathlib import Path

root = Path.home() / 'pgo-followup-studio'
checkout = Path.home() / 'code/getworkloop/coworker-protocol--json-baseline-5df'
doc = root / 'json-nontail-benchmark.rbel.md'
output = root / 'non-tail-confirm.jsonl'

def sample(binary):
    result = subprocess.run([str(root / binary), '--benchmark', str(doc)], cwd=checkout,
                            capture_output=True, text=True, check=True)
    if result.stderr:
        raise RuntimeError(result.stderr)
    return {k: float(v) for k, v in (line.split() for line in result.stdout.splitlines())}

with output.open("w", buffering=1) as f:
    f.write(json.dumps({"predeclared_threshold_percent": 5.239737713384551, "required_wins": 8, "pairs": 10}) + "\n")
    for i in range(10):
        order = ("pgo-5df", "non-tail-candidate") if i % 2 == 0 else ("non-tail-candidate", "pgo-5df")
        values = [sample(binary) for binary in order]
        f.write(json.dumps({"pair": i + 1, "order": order, "samples": values, "timestamp": time.time()}) + "\n")
    f.write(json.dumps({"complete": True}) + "\n")
