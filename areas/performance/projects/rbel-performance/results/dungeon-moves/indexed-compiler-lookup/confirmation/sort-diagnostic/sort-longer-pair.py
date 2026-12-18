from pathlib import Path
import subprocess,json
p=Path(__file__).resolve().parent;rows=[]
for name,binary in [('baseline','/tmp/rbel-len-source-replay/rbel'),('candidate',str(p/'rbel'))]:
 r=subprocess.run([binary,'--benchmark',str(p/'source/areas/rbel/benchmark-sort-longer.rbel.md')],cwd=p/'source',capture_output=True,text=True,timeout=300)
 (p/f'sort-longer-{name}.stdout.txt').write_text(r.stdout);(p/f'sort-longer-{name}.stderr.txt').write_text(r.stderr)
 assert r.returncode==0,(name,r.stdout,r.stderr)
 values=dict(l.split() for l in r.stdout.splitlines());assert len(values)==54
 rows.append(dict(version=name,id='bel-sort-integers',calls=10000,per_call_seconds=float(values['bel-sort-integers'])))
 print(name,'all54 checks passed',flush=True)
(p/'sort-longer-rows.json').write_text(json.dumps(rows,indent=2)+'\n');a,b=[r['per_call_seconds'] for r in rows]
print('bel-sort-integers','baseline_us',a*1e6,'candidate_us',b*1e6,'change_percent',(b/a-1)*100,flush=True)
