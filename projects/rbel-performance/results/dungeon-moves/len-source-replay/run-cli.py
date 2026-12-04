#!/usr/bin/env python3
"""Run prepared correctness cases against baseline and candidate; no benchmarking."""
import json, subprocess, sys
from pathlib import Path
root=Path(__file__).resolve().parent
cases=json.loads((root/'cli-cases.json').read_text())
results=[]
for case in cases:
    values=[]
    for binary in sys.argv[1:]:
        run=subprocess.run([binary,'--eval',case['source']],capture_output=True,text=True,timeout=60)
        assert run.returncode==0,(binary,case['name'],run.stderr)
        assert run.stdout==case['expected']+'\n',(binary,case['name'],run.stdout)
        values.append(run.stdout)
    assert len(set(values))==1,case['name']
    results.append(dict(name=case['name'],output=values[0],parity=True))
print(json.dumps(results,indent=2))
