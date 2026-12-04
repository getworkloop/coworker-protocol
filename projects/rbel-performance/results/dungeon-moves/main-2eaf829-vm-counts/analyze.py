import json,re,pathlib,collections
p=pathlib.Path(__file__).resolve().parent
r=json.loads((p/'run/diagnostic.json').read_text());out={}
for phase in r['phases']:
 reports=re.findall(r'^RBEL_VM_COUNTS_V1 ([^\n]*)$',phase['output'],re.M)
 if not reports:continue
 assert len(reports)==1
 c=json.loads(reports[0]);totals=collections.Counter();region={};finals=collections.Counter()
 for key,n in c['private_identity_routes'].items():
  identity,route=key.rsplit('::',1)
  if identity=='<region>':region[route]=n
  else:totals[route]+=n
  if route in ['aot_accepted','prepared_template_accepted','prepared_control_launched','generic_body_fallback']:finals[identity]+=n
 assert dict(finals)==c['private_identity_entries']
 c['route_totals']=dict(totals);c['region_preparation']=region;c['total_private_entries']=sum(c['private_identity_entries'].values());c['top_private_entries']=sorted(c['private_identity_entries'].items(),key=lambda x:-x[1])[:25]
 out[phase['phase']]=c
(p/'run/counts.json').write_text(json.dumps(out,indent=2)+'\n')
with (p/'run/summary.txt').open('w') as f:
 for name,c in out.items():
  print(name,'steps',c['steps'],'pair_at',c['pair_at_allocations'],'private_entries',c['total_private_entries'],file=f)
  print('routes',c['route_totals'],file=f);print('regions',c['region_preparation'],file=f)
  for name,n in c['top_private_entries']:print(n,name,file=f)
print((p/'run/summary.txt').read_text())
