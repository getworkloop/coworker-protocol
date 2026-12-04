from pathlib import Path
import collections,json
p=Path(__file__).resolve().parent;results={};rows=[]
scalar=['calls','nodes','hits','misses','budget_errors','other_errors']
for phase in ['examine_bell','leave_crypt']:
 report=json.loads((p/'analysis'/f'{phase}.raw-events.json').read_text());lookups=report['lookups'];assert lookups['valid'] and lookups['open_scopes']==0
 calls=[e for e in report['events'] if e['label']=='make_region_public_lowerer_call'];assert len(calls)==len(lookups['scopes'])
 totals={};by_outcome={};scope_outcomes=collections.Counter()
 for index,scope in enumerate(lookups['scopes']):
  assert scope['id']==index and scope['outcome']!='open';scope_outcomes[scope['outcome']]+=1
  for category,values in scope['categories'].items():
   assert values['calls']==sum(values[k] for k in ['hits','misses','budget_errors','other_errors'])
   assert values['calls']==sum(values['bins'].values()) and values['hits']==sum(values['hit_positions'].values())
   assert sum(int(k)*v for k,v in values['hit_positions'].items())<=values['nodes']
   if category=='exact_globe_shared_fuel':assert values['max_nodes']<=512
   for bucket,key in [(totals,category),(by_outcome,scope['outcome']+'::'+category)]:
    target=bucket.setdefault(key,dict(**{k:0 for k in scalar},max_nodes=0,bins={},hit_positions={}))
    for field in scalar:target[field]+=values[field]
    target['max_nodes']=max(target['max_nodes'],values['max_nodes'])
    for field in ['bins','hit_positions']:
     for k,n in values[field].items():target[field][k]=target[field].get(k,0)+n
 all_nodes=sum(v['nodes'] for v in totals.values());all_calls=sum(v['calls'] for v in totals.values())
 for category,values in totals.items():
  rows.append(dict(phase=phase,category=category,**{k:values[k] for k in scalar},max_nodes=values['max_nodes'],average_nodes=values['nodes']/values['calls'],share_all_nodes_percent=100*values['nodes']/all_nodes if all_nodes else 0))
 results[phase]=dict(validated=True,scopes=len(lookups['scopes']),scope_outcomes=dict(scope_outcomes),all_calls=all_calls,all_nodes=all_nodes,categories=totals,by_lowerer_outcome=by_outcome)
(p/'analysis/lookup-summary.json').write_text(json.dumps(results,indent=2)+'\n')
columns=['phase','category',*scalar,'max_nodes','average_nodes','share_all_nodes_percent']
with (p/'analysis/lookup-summary.tsv').open('w') as f:
 print(*columns,sep='\t',file=f)
 for row in rows:print(*(f'{row[k]:.6f}' if isinstance(row[k],float) else row[k] for k in columns),sep='\t',file=f)
print((p/'analysis/lookup-summary.tsv').read_text())
for phase,summary in results.items():print(phase,summary['scope_outcomes'])
