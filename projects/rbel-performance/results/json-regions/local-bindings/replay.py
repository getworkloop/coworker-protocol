"""Replay the original binding probes, checking exact bytes and errors."""
import json
from pathlib import Path
import subprocess
import sys

baseline, candidate, wasm = sys.argv[1:]
cases = Path(__file__).resolve().parents[1] / 'guarded' / 'binding-checks.jsonl'
for line in cases.read_text().splitlines():
    expression = json.loads(line)['expression']
    outputs = []
    for cmd in ([baseline], [candidate], ['wasmtime', wasm]):
        run = subprocess.run([*cmd, '--eval', expression], capture_output=True, timeout=360)
        if run.returncode:
            raise SystemExit(f'{expression} failed: {run.stderr[-256:]}')
        outputs.append(run.stdout)
    if len(set(outputs)) != 1:
        raise SystemExit(f'{expression} differed: {outputs}')
    print(json.dumps(dict(expression=expression, output=outputs[0].decode())), flush=True)
