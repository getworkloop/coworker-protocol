from pathlib import Path
import subprocess,json,statistics,hashlib
p=Path(__file__).resolve().parent
bins={'baseline':'/tmp/rbel-len-source-replay/rbel','candidate':str(p/'rbel')};rows=[]
(p/'binary-hashes.json').write_text(json.dumps({k:hashlib.sha256(Path(v).read_bytes()).hexdigest() for k,v in bins.items()},indent=2)+'\n')
for sample in range(5):
 for version in (['baseline','candidate'] if sample%2==0 else ['candidate','baseline']):
  r=subprocess.run([bins[version],'--benchmark',str(p/'components.rbel.md')],capture_output=True,text=True)
  (p/f'component-{sample}-{version}.stdout.txt').write_text(r.stdout);(p/f'component-{sample}-{version}.stderr.txt').write_text(r.stderr)
  assert r.returncode==0,(sample,version,r.stdout,r.stderr)
  values=dict(l.split() for l in r.stdout.splitlines());assert len(values)==4
  for key,value in values.items():rows.append(dict(sample=sample,version=version,id=key,seconds=float(value)))
  print(sample,version,r.stdout.replace('\n','; '),flush=True)
(p/'component-rows.json').write_text(json.dumps(rows,indent=2)+'\n');summary=[]
for key in sorted({r['id'] for r in rows}):
 s={'id':key}
 for version in bins:
  vals=[r['seconds']*1000 for r in rows if r['id']==key and r['version']==version];assert len(vals)==5
  s[version]=dict(median_ms=statistics.median(vals),min_ms=min(vals),max_ms=max(vals),samples_ms=vals)
 s['change_percent']=(s['candidate']['median_ms']/s['baseline']['median_ms']-1)*100;summary.append(s);print(s,flush=True)
(p/'component-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
