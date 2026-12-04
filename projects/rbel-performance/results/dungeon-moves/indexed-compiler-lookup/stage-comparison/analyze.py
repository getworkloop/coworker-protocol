"""Offline validated interval sweep; wall intervals are not CPU or benchmark time."""
import argparse,collections,json,pathlib,re
ap=argparse.ArgumentParser();ap.add_argument('diagnostic',type=pathlib.Path);ap.add_argument('--output',required=True,type=pathlib.Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=False)
result=json.loads(args.diagnostic.read_text());assert result['completed'] and result['provider_calls']==0 and result['parity']['exact_phase_submission_output_match'];summaries={}
for phase in result['phases']:
 payloads=re.findall(r'^RBEL_REGION_COLD_SPLIT_V1 ([^\n]*)$',phase['output'],re.M)
 wanted=1 if phase['phase'] in ['examine_bell','leave_crypt'] else 0
 assert len(payloads)==wanted
 if not payloads:continue
 report=json.loads(payloads[0]);events=report['events'];errors=[];depth={};inclusive=collections.Counter();outcomes=collections.Counter();starts=collections.defaultdict(list);ends=collections.defaultdict(list)
 if report['phase']!=phase['phase'] or not report['nesting_valid'] or report['open_spans']:errors.append('phase/report nesting metadata invalid')
 for index,event in enumerate(events):
  if event['id']!=index or event['end_ns'] is None or not (0<=event['start_ns']<=event['end_ns']<=report['end_ns']):errors.append(f'invalid event bounds/id {index}');continue
  parent=event['parent']
  if parent is not None:
   if not 0<=parent<index:errors.append(f'invalid parent {index}');continue
   ancestor=events[parent]
   if not ancestor['start_ns']<=event['start_ns']<=event['end_ns']<=ancestor['end_ns']:errors.append(f'parent containment failed {index}')
  depth[index]=0 if parent is None else depth.get(parent,-100000)+1
  if event['preparation']>index or events[event['preparation']]['label']!='prepare_body':errors.append(f'invalid preparation root {index}')
  if event['label']=='prepare_body':
   if event['preparation']!=index:errors.append(f'body root is not self {index}')
  elif parent is None or events[parent]['preparation']!=event['preparation']:
   errors.append(f'stage does not inherit actual preparation root {index}')
  inclusive[event['label']]+=event['end_ns']-event['start_ns'];outcomes[event['label']+'::'+event['outcome']]+=1
  if event['end_ns']>event['start_ns']:starts[event['start_ns']].append(index);ends[event['end_ns']].append(index)
 # Independently validate start-order LIFO closure, including timestamp ties.
 lifo=[]
 for event in sorted(events,key=lambda e:(e['start_ns'],e['id'])):
  parent=event['parent']
  while lifo and lifo[-1]!=parent:
   closed=events[lifo.pop()]
   if closed['end_ns'] is None or closed['end_ns']>event['start_ns']:errors.append('LIFO close crosses next event start')
  if (lifo[-1] if lifo else None)!=parent:errors.append('LIFO parent not active at start')
  lifo.append(event['id'])
 while lifo:
  closed=events[lifo.pop()]
  if closed['end_ns'] is None or closed['end_ns']>report['end_ns']:errors.append('unclosed LIFO event')
 points=sorted({0,report['end_ns'],*starts,*ends});active=set();exclusive=collections.Counter();segments=[]
 for left,right in zip(points,points[1:]):
  active.difference_update(ends[left]);active.update(starts[left])
  chosen=max(active,key=lambda i:depth.get(i,-100000)) if active else None
  if chosen is not None:
   chain=set();node=chosen
   while node is not None:
    if node in chain:errors.append('cyclic parent graph');break
    chain.add(node);node=events[node]['parent']
   if chain!=active:errors.append(f'crossing/nonhierarchical overlap at {left}')
  label='outside_measured_region' if chosen is None else events[chosen]['label']
  if label=='prepare_body':label='unexplained_prepare_body'
  exclusive[label]+=right-left;segments.append(dict(start_ns=left,end_ns=right,event=chosen,label=label))
 assert sum(exclusive.values())==report['end_ns']
 summary=dict(phase=phase['phase'],trusted=not errors,errors=sorted(set(errors)),phase_end_ns=report['end_ns'],event_count=len(events),counts=report['counts'],stage_outcome_counts=dict(outcomes),inclusive_ns=dict(inclusive) if not errors else None,deepest_interval_attribution_ns=dict(exclusive) if not errors else None,units='perturbed monotonic wall intervals, not CPU/self-times or benchmark measurements',overlap='inclusive stages and prepare_body overlap; deepest sweep attributes once across nested preparations')
 (args.output/(phase['phase']+'.raw-events.json')).write_text(json.dumps(report,indent=2)+'\n');(args.output/(phase['phase']+'.intervals.json')).write_text(json.dumps(segments,indent=2)+'\n');summaries[phase['phase']]=summary
(args.output/'summary.json').write_text(json.dumps(summaries,indent=2)+'\n')
with (args.output/'summary.tsv').open('w') as output:
 print('phase','label','inclusive_ms_overlapping','deepest_attributed_ms','events',sep='\t',file=output)
 for name,summary in summaries.items():
  if not summary['trusted']:continue
  inclusive=summary['inclusive_ns'];attributed=summary['deepest_interval_attribution_ns']
  for label in sorted(set(inclusive)|set(attributed)):
   count=sum(n for key,n in summary['stage_outcome_counts'].items() if key.startswith(label+'::'))
   print(name,label,f"{inclusive.get(label,0)/1e6:.6f}",f"{attributed.get(label,0)/1e6:.6f}",count,sep='\t',file=output)
if any(not summary['trusted'] for summary in summaries.values()):raise SystemExit(1)
