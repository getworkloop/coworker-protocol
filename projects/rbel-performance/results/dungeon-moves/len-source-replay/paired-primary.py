#!/usr/bin/env python3
import json,subprocess,statistics,time
from pathlib import Path
root=Path(__file__).resolve().parent
binaries={'baseline':'/tmp/rbel-core-fix-18d5eb1/rbel','candidate':str(root/'rbel')}
rows=[]
for n in range(1,6):
 for label in (['baseline','candidate'] if n%2 else ['candidate','baseline']):
  run=subprocess.run([binaries[label],'--benchmark',str(root/'primary.rbel.md')],capture_output=True,text=True,check=True,timeout=120)
  (root/f'primary-{n}-{label}.txt').write_text(run.stdout+run.stderr)
  line=run.stdout.strip().split();assert line[0]=='len-eight-symbols-dynamic' and len(line)==2
  rows.append(dict(pair=n,label=label,seconds=float(line[1])))
  print(n,label,line[1],flush=True)
(root/'primary-pairs.json').write_text(json.dumps(dict(runtime_base='dca1e8a',baseline_binary=binaries['baseline'],candidate_binary=binaries['candidate'],primary='official len-eight-symbols-dynamic',samples=rows),indent=2)+'\n')
medians={label:statistics.median(r['seconds'] for r in rows if r['label']==label) for label in binaries}
summary=dict(median_ms={k:v*1000 for k,v in medians.items()},improvement_percent=100*(1-medians['candidate']/medians['baseline']),within_1ms=medians['candidate']<=.001,passes_10percent=medians['candidate']<=.9*medians['baseline'])
(root/'primary-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
