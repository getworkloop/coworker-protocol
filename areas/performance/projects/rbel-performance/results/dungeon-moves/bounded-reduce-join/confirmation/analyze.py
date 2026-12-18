from pathlib import Path
import json,statistics,hashlib,re
p=Path(__file__).parent;t=p.parent;docs={}
for n in ['baseline','candidate']:
 for i in range(5):
  lines=(p/'document-confirmation'/f'{n}-{i}.txt').read_text().splitlines();assert len(lines)==67
  for line in lines:
   k,v=line.split();docs.setdefault(k,{}).setdefault(n,[]).append(float(v)*1000)
summary={};flags=[];targets=[]
for k,d in docs.items():
 row={n:dict(samples_ms=v,median_ms=statistics.median(v),min_ms=min(v),max_ms=max(v))for n,v in d.items()};row['change_percent']=(row['candidate']['median_ms']/row['baseline']['median_ms']-1)*100;summary[k]=row
 if row['change_percent']>10:flags.append(k)
source=t/'source';tiers={}
for n in ['benchmark.rbel.md','benchmark-graph.rbel.md','benchmark-slow.rbel.md']:
 text=(source/'areas/rbel'/n).read_text()
 for line in text.splitlines():
  if line.startswith('```rbel ')and 'example' in line:
   ident=re.search(r'\bid=([^ ]+)',line).group(1);tier=re.search(r'\btier=([^ ]+)',line);tiers[ident]=tier.group(1)if tier else ('20ms'if n=='benchmark-slow.rbel.md'else'1ms')
for k,row in summary.items():
 tier=tiers[k];limit=20 if tier=='20ms'else 1
 if row['baseline']['median_ms']<=limit<row['candidate']['median_ms']:targets.append(k)
(p/'document-summary-ranges.json').write_text(json.dumps(summary,indent=2))
real=json.load(open(p/'confirmation-real-summary.json'));parity=[];reference=json.load(open(t/'control.json'));ref=[(x['phase'],x['submission'],x['output'])for x in reference['phases']]
for i in range(6):
 pair=[]
 for n in ['baseline','candidate']:
  r=json.load(open(p/'real-confirmation'/f'{n}-{i}.json'));assert r['completed']and r['provider_calls']==0;trans=[(x['phase'],x['submission'],x['output'])for x in r['phases']];assert trans==ref;pair.append(trans)
 assert pair[0]==pair[1];parity.append(dict(pair=i,excluded_prime=i==0,exact_original=True,zero_providers=True))
for k,row in real.items():row['change_percent']=(row['candidate']['median_ms']/row['baseline']['median_ms']-1)*100
(p/'confirmation-real-summary.json').write_text(json.dumps(real,indent=2));(p/'real-parity-proof.json').write_text(json.dumps(parity,indent=2))
freeze=json.load(open(p/'freeze.json'));assert hashlib.sha256((t/'rbel').read_bytes()).hexdigest()==freeze['runtime_sha256'];assert all(hashlib.sha256((source/n).read_bytes()).hexdigest()==h for n,h in freeze['source'].items())
result=dict(base='2eaf829',freeze=freeze,native='193 passed /0 failed /0 ignored',official_cases=67,paired_samples=5,expectations=670,document_flags_over10_percent=flags,new_target_misses=targets,real=real,initial_startup_18_to23ms_retained=True)
(p/'validation-summary.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))
