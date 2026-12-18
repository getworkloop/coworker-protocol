import subprocess,json,statistics,os,sys,hashlib
from pathlib import Path
p=Path('/tmp/rbel-checkpoint-read-probes');binary=Path('/tmp/rbel-len-source-replay/rbel')
meta=dict(source_revision='2eaf829',binary=str(binary),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),invocation="direnv exec . sh -c 'cd /tmp/rbel-checkpoint-read-probes/source && exec python3 /tmp/rbel-checkpoint-read-probes/run-followups.py'",cwd=os.getcwd(),python=sys.executable,environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']})
(p/'followup-metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
for stage,fixture in [('nonzero','nonzero-comparison-probes.rbel.md'),('predicate','checkpoint-predicate-probes.rbel.md')]:
 out=p/stage;out.mkdir(exist_ok=True);rows=[];path=p/'source/areas/rbel'/fixture
 (out/'fixture-sha256.txt').write_text(hashlib.sha256(path.read_bytes()).hexdigest()+'\n')
 for sample in range(1,6):
  r=subprocess.run([str(binary),'--benchmark',str(path)],capture_output=True,text=True,timeout=180)
  (out/f'sample-{sample}.stdout.txt').write_text(r.stdout);(out/f'sample-{sample}.stderr.txt').write_text(r.stderr);r.check_returncode();lines=r.stdout.splitlines();assert len(lines)==2
  for line in lines:
   case,t=line.split();rows.append(dict(sample=sample,case=case,seconds=float(t)))
  (out/'samples.json').write_text(json.dumps(rows,indent=2)+'\n');print('PASS',stage,sample,'both expectations',flush=True)
 with (out/'summary.tsv').open('w') as f:
  print('case','median_ms','min_ms','max_ms','samples',sep='\t',file=f)
  for case in sorted({r['case'] for r in rows}):
   v=[r['seconds']*1000 for r in rows if r['case']==case];assert len(v)==5
   print(case,f'{statistics.median(v):.6f}',f'{min(v):.6f}',f'{max(v):.6f}',5,sep='\t',file=f)
 print((out/'summary.tsv').read_text(),flush=True)
