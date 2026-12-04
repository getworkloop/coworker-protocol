"""Offline count validation. No timing attribution."""
from pathlib import Path
import argparse,json,re,collections
ap=argparse.ArgumentParser();ap.add_argument('diagnostic',type=Path);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args();a.output.mkdir(exist_ok=False,parents=True)
r=json.loads(a.diagnostic.read_text());assert r['completed'] and r['provider_calls']==0 and r['parity']['exact_phase_submission_output_match'];summary={}
for phase in r['phases']:
 payloads=re.findall(r'^RBEL_INDEX_ADMISSION_V1 ([^\n]*)$',phase['output'],re.M);assert len(payloads)==(1 if phase['phase'] in ['examine_bell','leave_crypt'] else 0)
 if not payloads:continue
 report=json.loads(payloads[0]);assert report['phase']==phase['phase'] and report['nesting_valid'] and report['open_spans']==report['open_fuel_scopes']==0
 by_context=collections.defaultdict(collections.Counter);decisions=collections.Counter();epochs=collections.defaultdict(collections.Counter)
 for d in report['decisions']:
  assert 0<=d['context']<len(report['contexts']);by_context[d['context']][d['reason']]+=1;decisions[d['reason']]+=1;epochs[d['epoch']][d['reason']]+=1
  for field in ['input_root','current_root','cached_root']:
   assert d[field] is None or 0<=d[field]<report['root_count']
  if d['reason']=='cold_index':assert d['cached_epoch'] is None and d['cached_extent'] is None
  if d['reason'] in ['indexed_hit','indexed_miss','out_of_bound_hit','out_of_bound_miss']:
   assert d['cached_epoch']==d['epoch'] and d['input_root']==d['current_root']==d['cached_root'];assert d['actual_extent'] is not None
   if d['reason']=='indexed_hit':assert 1<=d['hit_position']<=512 and d['actual_extent']>=d['hit_position']
   if d['reason']=='indexed_miss':assert d['actual_extent']<=512
   if d['reason']=='out_of_bound_hit':assert d['hit_position']>512
   if d['reason']=='out_of_bound_miss':assert d['actual_extent']>512
  else:assert d['actual_extent'] is None
 for i,context in enumerate(report['contexts']):assert context['id']==i and context['outcome']!='open' and dict(by_context[i])==context['decisions']
 builds=collections.Counter();known_extents=collections.defaultdict(set)
 for b in report['ordinary_builds']:
  assert b['context'] is None or 0<=b['context']<len(report['contexts']);kind='ordinary_build_success' if b['success'] else 'ordinary_build_decline';builds[kind]+=1;epochs[b['epoch']][kind]+=1
  assert b['success']==(b['validated_extent'] is not None)
  if b['success']:known_extents[str(b['root'])].add(b['validated_extent'])
 assert set(epochs)==set(report['relevant_epochs'])
 summary[phase['phase']]=dict(decisions=dict(decisions),exact_scope_globe_shared_fuel_attempts=sum(decisions.values()),contexts=len(report['contexts']),context_outcomes=dict(collections.Counter(c['outcome'] for c in report['contexts'])),ordinary_builds_whole_move=dict(builds),distinct_relevant_epochs=len(epochs),root_count=report['root_count'],known_full_extents_by_root={k:sorted(v) for k,v in known_extents.items()},other_entries_shared_fuel_calls=report['other_entries_shared_fuel_calls'],guarded_call_context_fuel_mismatches=report['guarded_call_context_fuel_mismatches'],alternate_fuel_coverage='excluded before hook, not measured zero',epochs={str(k):dict(v) for k,v in epochs.items()})
 (a.output/(phase['phase']+'.raw-admission.json')).write_text(json.dumps(report,indent=2)+'\n')
(a.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
with (a.output/'summary.tsv').open('w') as f:
 print('phase','counter','count',sep='\t',file=f)
 for phase,s in summary.items():
  for k,v in {**s['decisions'],**s['ordinary_builds_whole_move'],'distinct_relevant_epochs':s['distinct_relevant_epochs'],'contexts':s['contexts']}.items():print(phase,k,v,sep='\t',file=f)
