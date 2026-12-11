import json
import subprocess
import time
from pathlib import Path

root = Path.home() / 'code/getworkloop/coworker-protocol--json-nontail'
out = Path.home() / 'pgo-followup-studio'
doc = 'tmp/json-schema-perf/codex-bundled.rbel.md'
with (out / 'non-tail-complex-guard.jsonl').open('w', buffering=1) as file:
    for pair in range(1, 6):
        order = ('pgo-5df', 'non-tail-candidate') if pair % 2 else ('non-tail-candidate', 'pgo-5df')
        for binary in order:
            run = subprocess.run([str(out / binary), '--benchmark', doc], cwd=root,
                                 capture_output=True, text=True, check=True)
            value = next(line for line in run.stdout.splitlines()
                         if line.startswith('codex-thread-start-decode '))
            file.write(json.dumps({'pair': pair, 'binary': binary, 'seconds': float(value.split()[-1]),
                                   'start_check': 'complete result checked', 'timestamp': time.time(),
                                   'stderr': run.stderr}) + '\n')
