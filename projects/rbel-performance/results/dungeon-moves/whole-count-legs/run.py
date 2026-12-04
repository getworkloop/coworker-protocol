#!/usr/bin/env python3
"""Prepared runner: execute only after the parent releases the serial CPU slot."""
import subprocess,json,statistics,hashlib,os,sys
from pathlib import Path
p=Path(__file__).resolve().parent;binary=Path('/tmp/rbel-len-source-replay/rbel');fixture=p/'source/areas/rbel/whole-count-legs.rbel.md'
meta=dict(source_revision='2eaf829',binary=str(binary),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),fixture_sha256=hashlib.sha256(fixture.read_bytes()).hexdigest(),invocation="direnv exec . sh -c 'cd /tmp/rbel-whole-count-legs/source && exec python3 /tmp/rbel-whole-count-legs/run.py'",cwd=os.getcwd(),python=sys.executable,environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},no_global_mutations=True)
(p/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n');rows=[]
for sample in range(1,4):
 r=subprocess.run([str(binary),'--benchmark',str(fixture)],capture_output=True,text=True,timeout=180)
 (p/f'sample-{sample}.stdout.txt').write_text(r.stdout);(p/f'sample-{sample}.stderr.txt').write_text(r.stderr);r.check_returncode();lines=r.stdout.splitlines();assert len(lines)==16
 for line in lines:
  case,t=line.split();rows.append(dict(sample=sample,case=case,seconds=float(t)))
 (p/'samples.json').write_text(json.dumps(rows,indent=2)+'\n');print('PASS',sample,'all16expectations',flush=True)
with (p/'summary.tsv').open('w') as f:
 print('case','median_ms','min_ms','max_ms','samples',sep='\t',file=f)
 for case in sorted({r['case'] for r in rows}):
  v=[r['seconds']*1000 for r in rows if r['case']==case];assert len(v)==3
  print(case,f'{statistics.median(v):.6f}',f'{min(v):.6f}',f'{max(v):.6f}',3,sep='\t',file=f)
print((p/'summary.tsv').read_text(),flush=True)
