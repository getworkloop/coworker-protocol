from pathlib import Path
import subprocess,json
p=Path(__file__).resolve().parent;rows=[]
for name,binary in [('baseline','/tmp/rbel-len-source-replay/rbel'),('candidate',str(p/'rbel'))]:
 r=subprocess.run([binary,'--benchmark',str(p/'areas/rbel/benchmark-longer-quantization.rbel.md')],capture_output=True,text=True,cwd=p)
 (p/f'micro-longer-{name}.stdout.txt').write_text(r.stdout);(p/f'micro-longer-{name}.stderr.txt').write_text(r.stderr)
 assert r.returncode==0,(name,r.stdout,r.stderr)
 values=dict(l.split() for l in r.stdout.splitlines());assert len(values)==54
 for key in ['bel-continuation-dynamic-abort','bel-catch-throw']:
  rows.append(dict(version=name,id=key,calls=100000,per_call_seconds=float(values[key])))
 print(name,'54 checks passed',flush=True)
(p/'micro-longer-rows.json').write_text(json.dumps(rows,indent=2)+'\n')
for key in ['bel-continuation-dynamic-abort','bel-catch-throw']:
 a,b=[r['per_call_seconds'] for r in rows if r['id']==key]
 print(key,'baseline_us',a*1e6,'candidate_us',b*1e6,'change_percent',(b/a-1)*100,flush=True)
