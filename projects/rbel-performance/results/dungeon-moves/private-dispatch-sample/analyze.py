"""Validate deterministic sample coverage; descriptive gross projections only."""
from pathlib import Path
import argparse,collections,csv,json,statistics,re
ap=argparse.ArgumentParser();ap.add_argument('diagnostic',type=Path);ap.add_argument('--control-json',type=Path);ap.add_argument('--prior-counts',type=Path);ap.add_argument('--output',type=Path,required=True);args=ap.parse_args();args.output.mkdir(exist_ok=False,parents=True)
r=json.loads(args.diagnostic.read_text());assert r['completed'] and r['provider_calls']==0 and r['parity']['exact_phase_submission_output_match'];control=json.loads(args.control_json.read_text()) if args.control_json else None
prior=json.loads(args.prior_counts.read_text()) if args.prior_counts else None;summaries={};group_rows=[]
for phase in r['phases']:
 payloads=re.findall(r'^RBEL_PRIVATE_DISPATCH_V1 ([^\n]*)$',phase['output'],re.M);assert len(payloads)==(1 if phase['phase'] in ['examine_bell','leave_crypt'] else 0)
 if not payloads:continue
 report=json.loads(payloads[0]);assert report['phase']==phase['phase'] and report['light_mode'];rate=report['rate'];offset=report['offset'];assert rate==32 and 0<=offset<rate
 assert offset==(r['sample_offset']+(16 if phase['phase']=='leave_crypt' else 0))%rate
 records=report['records'];assert {x['id'] for x in records}==set(range(len(records)))
 assert sum(report['route_populations'].values())==sum(report['stratum_populations'])
 aot_errors=report['aot_attempts']-report['aot_accepted']-report['aot_declined'];assert aot_errors>=0
 assert report['private_entries']==report['aot_accepted']+sum(report['stratum_populations'])+aot_errors
 if report['step_counts_enabled']:assert report['steps'][3]>=report['private_entries']
 else:assert not any(report['steps'])
 by_group=collections.defaultdict(list);by_route_reuse=collections.defaultdict(list);strata=collections.Counter();ordinals=collections.defaultdict(set);intervals=[]
 for sample in records:
  stratum=sample['stratum'];index=0 if stratum=='generic_hint' else 1;ordinal=sample['ordinal'];assert ordinal<report['stratum_populations'][index] and ordinal%rate==offset and ordinal not in ordinals[stratum];ordinals[stratum].add(ordinal);strata[stratum]+=1
  pieces=[]
  for label in ['binding','template','admission']:
   if sample[label] is not None:pieces.append((label,*sample[label]))
  pieces += [('routing',*pair) for pair in sample['routing']]
  pieces.sort(key=lambda x:(x[1],x[2]));last=-1;totals=collections.Counter()
  for label,start,end in pieces:
   assert 0<=start<=end<=report['end_ns'] and start>=last;last=end;totals[label]+=end-start
   intervals.append(dict(sample=sample['id'],route=sample['route'],label=label,start_ns=start,end_ns=end))
  if sample['route']=='generic_body':assert sample['template'] is None and sample['admission'] is not None and sample['binding'] is not None
  if sample['route']=='template_success':assert sample['template'] is not None and sample['admission'] is None
  sample['gross_ns']=dict(totals);by_group[(sample['name'],sample['route'],sample['class'])].append(sample);by_route_reuse[(sample['route'],sample['class']=='lexical_reuse')].append(sample)
 for index,stratum in enumerate(['generic_hint','prepared_hint']):
  n=report['stratum_populations'][index];expected=0 if n<=offset else (n-1-offset)//rate+1;assert strata[stratum]==expected
 actual_groups={(g['name'],g['route'],g['class']):g['samples'] for g in report['groups']};assert {k:len(v) for k,v in by_group.items()}==actual_groups
 projections=[]
 for route,total in report['route_populations'].items():
  reuse=report['route_reuse_populations'][route];assert 0<=reuse<=total
  for reused,n in [(True,reuse),(False,total-reuse)]:
   samples=by_route_reuse.get((route,reused),[])
   if not n:continue
   projections.append(dict(route=route,lexical_reuse=reused,population=n,samples=len(samples),coverage_fraction=len(samples)/n,projected_gross_ns={label:n*statistics.mean(s['gross_ns'].get(label,0) for s in samples) for label in ['binding','routing','template','admission']} if samples else None))
 for (name,route,kind),samples in by_group.items():
  group_rows.append(dict(phase=phase['phase'],name=name,route=route,binding_class=kind,samples=len(samples),binding_median_ns=statistics.median(s['gross_ns'].get('binding',0) for s in samples),admission_median_ns=statistics.median(s['gross_ns'].get('admission',0) for s in samples),routing_median_ns=statistics.median(s['gross_ns'].get('routing',0) for s in samples),template_median_ns=statistics.median(s['gross_ns'].get('template',0) for s in samples),envelope_median_ns=statistics.median(s['envelope_ns'] for s in samples)))
 # Binding/fall-through are pure dispatch work; report sampled overlaps rather
 # than summing enclosing template intervals with their nested VM admissions.
 endpoints=[]
 for event in intervals:
  if event['end_ns']>event['start_ns']:
   endpoints.extend([(event['start_ns'],1,event['label']),(event['end_ns'],-1,event['label'])])
 active=collections.Counter();last=None;overlap_ns=0;non_template_overlap_ns=0
 for time,delta,label in sorted(endpoints,key=lambda x:(x[0],x[1])):
  if last is not None:
   if sum(active.values())>1:overlap_ns+=time-last
   if sum(v for k,v in active.items() if k!='template')>1:non_template_overlap_ns+=time-last
  active[label]+=delta;last=time
 summary=dict(rate=rate,offset=offset,private_entries=report['private_entries'],stratum_populations=report['stratum_populations'],sampled_strata=dict(strata),route_populations=report['route_populations'],route_reuse_populations=report['route_reuse_populations'],hint_mismatches=report['hint_mismatches'],aot_result_errors=aot_errors,step_count_coverage='enabled' if report['step_counts_enabled'] else 'excluded_default',projections=projections,projected_units='gross perturbed wall ns; descriptive extrapolation, not CPU/self-time',named_population_coverage='not collected in light mode; group sample counts only',sampled_overlap_ns=overlap_ns,sampled_non_template_overlap_ns=non_template_overlap_ns,envelope_median_ns=statistics.median(s['envelope_ns'] for s in records) if records else None)
 if control:
  ref=next(p for p in control['phases'] if p['phase']==phase['phase']);assert re.sub(r'^RBEL_PRIVATE_DISPATCH_V1 [^\n]*\n','',phase['output'],flags=re.M)==ref['output'] and phase['submission']==ref['submission']
  summary['control_vs_diagnostic_elapsed_seconds']=dict(control=ref['elapsed_seconds'],diagnostic=phase['elapsed_seconds'],difference=phase['elapsed_seconds']-ref['elapsed_seconds'],includes_native_recording_and_PTY_serialization=True)
 if prior:
  known=prior[phase['phase']]['private_identity_routes'];prior_generic={k.rsplit('::',1)[0]:v for k,v in known.items() if k.endswith('::generic_body_fallback')};sampled_names=collections.Counter()
  for s in records:
   if s['route']=='generic_body':sampled_names['<unknown-private-closure>' if s['name']=='<anonymous_private_closure>' else s['name']]+=1
  summary['prior_counts_context_only']=dict(prior_generic_population=sum(prior_generic.values()),prior_private_entries=prior[phase['phase']]['total_private_entries'],prior_high_count_names_without_sample={name:n for name,n in prior_generic.items() if n>=32 and not sampled_names[name]},not_used_for_current_projection=True)
 summaries[phase['phase']]=summary;(args.output/(phase['phase']+'.validated-report.json')).write_text(json.dumps(report,indent=2)+'\n');(args.output/(phase['phase']+'.sampled-intervals.json')).write_text(json.dumps(intervals,indent=2)+'\n')
(args.output/'summary.json').write_text(json.dumps(summaries,indent=2)+'\n')
with (args.output/'sampled-groups.tsv').open('w') as f:
 columns=list(group_rows[0]) if group_rows else ['phase','name'];writer=csv.DictWriter(f,fieldnames=columns,delimiter='\t');writer.writeheader();writer.writerows(group_rows)
