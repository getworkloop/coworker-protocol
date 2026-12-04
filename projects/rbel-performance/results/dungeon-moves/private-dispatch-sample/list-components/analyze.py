from pathlib import Path
import json,statistics,collections,hashlib
p=Path(__file__).parent;summary={}
for phase in ['examine_bell','leave_crypt']:
 rows=json.load(open(p/'shapes.json'))[phase];summary[phase]={}
 for name in ['some','reduce','map']:
  rr=[r for r in rows if r['name']==name];c=collections.Counter();sh=collections.Counter()
  for r in rr:c[r['callback']]+=r['count'];sh[r['shape']]+=r['count']
  summary[phase][name]={'entries':sum(c.values()),'callback_counts':dict(c),'shape_counts':dict(sh)}
components={}
for i in range(3):
 for line in (p/f'components-{i}.stdout.txt').read_text().splitlines():
  name,value=line.split();components.setdefault(name,[]).append(float(value))
summary['components']={k:dict(seconds=v,median_seconds=statistics.median(v),min_seconds=min(v),max_seconds=max(v))for k,v in components.items()}
summary['phases']={}
for mode in ['control','diagnostic']:
 s=json.load(open(p/'pair'/mode/'observations.json'));summary['phases'][mode]={'completed':s['completed'],'provider_calls':s['provider_calls'],'timings':[{k:r.get(k)for k in ['phase','elapsed_seconds','elapsed_ms','seconds']}for r in s['phases']]}
(p/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary['components'],indent=2))
