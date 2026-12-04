from pathlib import Path
import subprocess,os,json,statistics,sys
p=Path(__file__).resolve().parent;variants=['baseline','and','or','case','fu','all','all+scope'];rows=[]
for sample in range(4):
 order=variants if sample%2==0 else list(reversed(variants))
 for variant in order:
  env=os.environ.copy();env.pop('RBEL_DIAGNOSTIC_MACRO_CACHE',None);env.pop('RBEL_DIAGNOSTIC_MACRO_SCOPE_GUARD',None)
  binary=sys.argv[1] if variant=='baseline' else sys.argv[2]
  if variant!='baseline':env['RBEL_DIAGNOSTIC_MACRO_CACHE']='and,or,case,fu' if variant.startswith('all') else variant
  if variant=='all+scope':env['RBEL_DIAGNOSTIC_MACRO_SCOPE_GUARD']='1'
  r=subprocess.run([binary,'--benchmark',str(p/'ablation.rbel.md')],capture_output=True,text=True,env=env);p.joinpath(f'ablation-{sample}-{variant}.txt').write_text(r.stdout+r.stderr)
  if r.returncode:raise RuntimeError((sample,variant,r.stdout,r.stderr))
  for line in r.stdout.splitlines():
   key,val=line.split();rows.append(dict(sample=sample,variant=variant,id=key,ms=float(val)*1000))
  print(sample,variant,r.stdout.replace('\n','; '),flush=True)
p.joinpath('ablation-rows.json').write_text(json.dumps(rows,indent=2)+'\n');summary=[]
for key in sorted({r['id'] for r in rows}):
 baseline=statistics.median([r['ms'] for r in rows if r['sample']>0 and r['variant']=='baseline' and r['id']==key])
 for variant in variants:
  v=[r['ms'] for r in rows if r['sample']>0 and r['variant']==variant and r['id']==key];assert len(v)==3
  row=dict(id=key,variant=variant,median_ms=statistics.median(v),min_ms=min(v),max_ms=max(v),samples_ms=v,change_percent=(statistics.median(v)/baseline-1)*100);summary.append(row);print(row,flush=True)
p.joinpath('ablation-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
