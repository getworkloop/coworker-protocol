#!/usr/bin/env python3
"""Compare two completed benchmark runs without automatically changing code."""
import argparse, json, statistics
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('baseline', type=Path)
p.add_argument('candidate', type=Path)
a=p.parse_args()
bm=json.loads((a.baseline/'metadata.json').read_text())
cm=json.loads((a.candidate/'metadata.json').read_text())
for key in ('platform','python','samples','warmup','fixture_sha256','fake_sha256'):
    if bm[key] != cm[key]: raise SystemExit(f'incomparable runs: {key} differs')
b=json.loads((a.baseline/'summary.json').read_text())
c=json.loads((a.candidate/'summary.json').read_text())
if b['metric'] != c['metric']: raise SystemExit('incomparable metrics')
if b['median'] <= 0: raise SystemExit('invalid baseline')
print(json.dumps({'metric':b['metric'], 'baseline':b, 'candidate':c, 'median_improvement_percent':100*(b['median']-c['median'])/b['median'], 'warning':'Unpaired distributions; check raw requests and guardrails. This is not a keep decision.'}, indent=2))
