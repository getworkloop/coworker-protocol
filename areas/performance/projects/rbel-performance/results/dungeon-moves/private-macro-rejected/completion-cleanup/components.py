from pathlib import Path
import subprocess,json,statistics
p=Path('/tmp/private-macro-production/completion-cleanup');bins={'baseline':'/tmp/rbel-main-9cc3884/rbel','candidate':str(p/'rbel')};rows=[]
for pair in range(6):
 order=['baseline','candidate'] if pair%2==0 else ['candidate','baseline']
 for version in order:
  r=subprocess.run([bins[version],'--benchmark',str(p/'components.rbel.md')],capture_output=True,text=True);p.joinpath(f'component-{pair}-{version}.txt').write_text(r.stdout+r.stderr)
  if r.returncode:raise RuntimeError((pair,version,r.stdout,r.stderr))
  for line in r.stdout.splitlines():
   key,value=line.split();rows.append(dict(pair=pair,version=version,id=key,seconds=float(value)))
  print(pair,version,r.stdout.replace('\n','; '),flush=True)
p.joinpath('component-rows.json').write_text(json.dumps(rows,indent=2)+'\n');summary=[]
for key in sorted({r['id'] for r in rows}):
 record={'id':key}
 for version in bins:
  v=[r['seconds']*1000 for r in rows if r['id']==key and r['version']==version and r['pair']>0];assert len(v)==5;record[version]=dict(median_ms=statistics.median(v),min_ms=min(v),max_ms=max(v),samples_ms=v)
 record['change_percent']=(record['candidate']['median_ms']/record['baseline']['median_ms']-1)*100;summary.append(record);print(record,flush=True)
p.joinpath('component-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
