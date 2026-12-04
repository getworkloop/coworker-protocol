#!/usr/bin/env python3
import os,sys,subprocess,json,platform
from pathlib import Path
p=Path('/tmp/rbel-len-source-replay');results=[]
metadata=dict(invocation="direnv exec . sh -c 'cd /tmp/rbel-len-source-replay/frozen-source && exec python3 /tmp/rbel-len-source-replay/micro-traversal-longer-pair.py'",cwd=os.getcwd(),python=sys.executable,platform=platform.platform(),environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']})
(p/'micro-traversal-metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
for label,binary in [('baseline','/tmp/rbel-core-fix-18d5eb1/rbel'),('candidate',str(p/'rbel'))]:
 run=subprocess.run([binary,'--benchmark',str(p/'micro-traversal-longer.rbel.md')],capture_output=True,text=True)
 (p/f'micro-traversal-{label}.stdout.txt').write_text(run.stdout);(p/f'micro-traversal-{label}.stderr.txt').write_text(run.stderr);run.check_returncode()
 lines=run.stdout.splitlines();assert len(lines)==52
 row=next(line for line in lines if line.startswith('bel-list-traversal-8 '));_,seconds=row.split();results.append(dict(label=label,seconds_per_call=float(seconds),all_52_expectations_pass=True));print(label,row,flush=True)
a,b=[r['seconds_per_call'] for r in results];summary=dict(protocol='one extra paired diagnostic; full original document except target calls3 to10000',samples=results,change_percent=100*(b/a-1));(p/'micro-traversal-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
