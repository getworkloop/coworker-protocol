from pathlib import Path
import subprocess,json
p=Path(__file__).resolve().parent
rows=[]
for name,binary in [('baseline','/tmp/rbel-main-9cc3884/rbel'),('candidate',str(p/'rbel'))]:
 r=subprocess.run([binary,'--benchmark',str(p/'micro-longer-batch.rbel.md')],capture_output=True,text=True)
 (p/f'micro-longer-{name}.txt').write_text(r.stdout+r.stderr)
 assert r.returncode==0,(name,r.stderr)
 values=dict(line.split() for line in r.stdout.splitlines());assert len(values)==52
 for key,calls in [('bel-continuation-dynamic-abort',100000),('bel-sort-integers',10000)]:
  rows.append(dict(version=name,id=key,calls=calls,per_call_seconds=float(values[key])))
 print(name,'52 checks passed',flush=True)
(p/'micro-longer-rows.json').write_text(json.dumps(rows,indent=2)+'\n')
for key in ['bel-continuation-dynamic-abort','bel-sort-integers']:
 a,b=[r['per_call_seconds'] for r in rows if r['id']==key]
 print(key,'baseline_us',a*1e6,'candidate_us',b*1e6,'change_percent',(b/a-1)*100,flush=True)
