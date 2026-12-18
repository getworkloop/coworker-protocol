#!/usr/bin/env python3
"""Serial five-pair screen. Invoke via direnv exec in trusted checkout."""
import argparse,hashlib,json,os,pathlib,re,statistics,subprocess,sys,time
p=pathlib.Path(__file__).resolve().parent
ap=argparse.ArgumentParser();ap.add_argument('--baseline',type=pathlib.Path,required=True);ap.add_argument('--candidate',type=pathlib.Path,required=True);ap.add_argument('--scratch-base',type=pathlib.Path,required=True);ap.add_argument('--output',type=pathlib.Path,required=True);a=ap.parse_args()
root=a.scratch_base.resolve();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
if (root/'.git').exists():ap.error('scratch base must be a disposable archive, not a checkout')
if not (root/'areas/rbel/benchmark.rbel.md').is_file():ap.error('scratch base must contain the prepared archive')
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
docs=['equality.rbel.md','checkpoint.rbel.md'];expected={}
for name in docs:
 text=(p/name).read_text();expected[name]=re.findall(r'```rbel id=([^\s]+)',text)
 dst=root/'areas/rbel'/('screen-'+name)
 if dst.exists():ap.error('scratch fixture destination already exists: '+str(dst))
 dst.write_text(text)
binaries={name:getattr(a,name).resolve() for name in ['baseline','candidate']}
meta=dict(source_revision='2eaf829',invocation=sys.argv,direnv_required=True,environment={k:os.environ.get(k) for k in ['DIRENV_DIR','DIRENV_FILE','IN_NIX_SHELL','RBEL_AOT_DISABLE','PATH']},cwd=str(root),binary={k:dict(path=str(v),sha256=sha(v)) for k,v in binaries.items()},documents={n:sha(p/n) for n in docs},order='pair1 baseline,candidate; pair2 candidate,baseline; alternating through pair5; each document serial',expectations='native benchmark harness checks full expected output before timing; no result normalization inside timing',prepared_operands_and_calls_unchanged=True)
(out/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n');rows=[]
for pair in range(1,6):
 for variant in (['baseline','candidate'] if pair%2 else ['candidate','baseline']):
  for name in docs:
   command=[str(binaries[variant]),'--benchmark',str(root/'areas/rbel'/('screen-'+name))]
   started=time.time();r=subprocess.run(command,cwd=root,capture_output=True,text=True,timeout=300)
   stem=f'pair-{pair}-{variant}-{name}'
   (out/(stem+'.stdout.txt')).write_text(r.stdout);(out/(stem+'.stderr.txt')).write_text(r.stderr)
   (out/(stem+'.status.json')).write_text(json.dumps(dict(command=command,returncode=r.returncode,started_unix=started,ended_unix=time.time()),indent=2)+'\n')
   r.check_returncode();parsed=[]
   for line in r.stdout.splitlines():
    ident,seconds=line.split();parsed.append(ident);rows.append(dict(pair=pair,variant=variant,document=name,case=ident,seconds=float(seconds)))
   assert parsed==expected[name],(parsed,expected[name])
   (out/'samples.json').write_text(json.dumps(rows,indent=2)+'\n')
   print('PASS',pair,variant,name,flush=True)
with (out/'summary.tsv').open('w') as f:
 print('case','variant','median_ms','min_ms','max_ms','samples',sep='\t',file=f)
 for case in sorted({r['case'] for r in rows}):
  for variant in binaries:
   v=[r['seconds']*1000 for r in rows if r['case']==case and r['variant']==variant];assert len(v)==5
   print(case,variant,*[f'{x:.6f}' for x in [statistics.median(v),min(v),max(v)]],5,sep='\t',file=f)
print((out/'summary.tsv').read_text())
