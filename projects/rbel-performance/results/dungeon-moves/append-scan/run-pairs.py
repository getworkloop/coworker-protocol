#!/usr/bin/env python3
import subprocess,json,statistics,os,sys,hashlib,platform
from pathlib import Path
p=Path(__file__).resolve().parent
binaries={'baseline':'/tmp/rbel-len-source-replay/rbel','candidate':str(p/'rbel')}
meta=dict(invocation='direnv exec . python3 /tmp/rbel-append-scan/run-pairs.py',cwd=os.getcwd(),python=sys.executable,platform=platform.platform(),baseline_runtime='2eaf829 equivalent',candidate='uncommitted append scan 12 to512 only',environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},binaries={label:dict(path=file,sha256=hashlib.sha256(Path(file).read_bytes()).hexdigest()) for label,file in binaries.items()},fixtures={f:hashlib.sha256((p/f).read_bytes()).hexdigest() for f in ['primary.rbel.md','controls.rbel.md','secondary.rbel.md']})
(p/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
rows=[]
for sample in range(1,6):
 for label in (['baseline','candidate'] if sample%2 else ['candidate','baseline']):
  for stage,count in [('primary',1),('controls',4),('secondary',3)]:
   r=subprocess.run([binaries[label],'--benchmark',str(p/f'{stage}.rbel.md')],capture_output=True,text=True,timeout=180)
   (p/f'{stage}-{sample}-{label}.stdout.txt').write_text(r.stdout);(p/f'{stage}-{sample}-{label}.stderr.txt').write_text(r.stderr)
   r.check_returncode()
   lines=r.stdout.splitlines();assert len(lines)==count,(stage,len(lines))
   for line in lines:
    case,seconds=line.split();rows.append(dict(sample=sample,label=label,stage=stage,case=case,seconds=float(seconds)))
   (p/'samples.json').write_text(json.dumps(rows,indent=2)+'\n')
   print('PASS',sample,label,stage,flush=True)
with (p/'summary.tsv').open('w') as out:
 print('stage','case','baseline_ms','candidate_ms','change_percent','baseline_min_ms','baseline_max_ms','candidate_min_ms','candidate_max_ms',sep='\t',file=out)
 for stage,case in sorted({(r['stage'],r['case']) for r in rows}):
  a=[r['seconds']*1000 for r in rows if r['stage']==stage and r['case']==case and r['label']=='baseline'];b=[r['seconds']*1000 for r in rows if r['stage']==stage and r['case']==case and r['label']=='candidate'];assert len(a)==len(b)==5
  am,bm=statistics.median(a),statistics.median(b)
  print(stage,case,f'{am:.6f}',f'{bm:.6f}',f'{100*(bm/am-1):.2f}',f'{min(a):.6f}',f'{max(a):.6f}',f'{min(b):.6f}',f'{max(b):.6f}',sep='\t',file=out)
print((p/'summary.tsv').read_text(),flush=True)
