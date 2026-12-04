from pathlib import Path
import json,collections
p=Path(__file__).resolve().parent;data={variant:json.loads((p/('analysis-'+variant)/'summary.json').read_text()) for variant in ['baseline','candidate']};rows=[]
for phase in data['baseline']:
 b=data['baseline'][phase];c=data['candidate'][phase];assert b['trusted'] and c['trusted']
 for label in sorted(set(b['deepest_interval_attribution_ns'])|set(c['deepest_interval_attribution_ns'])):
  bv=b['deepest_interval_attribution_ns'].get(label,0)/1e6;cv=c['deepest_interval_attribution_ns'].get(label,0)/1e6
  rows.append(dict(phase=phase,label=label,baseline_ms=bv,candidate_ms=cv,change_ms=cv-bv,change_percent=100*(cv/bv-1) if bv else None))
 for label in ['region_union','phase_window']:
  bv=(b['phase_end_ns']-(b['deepest_interval_attribution_ns']['outside_measured_region'] if label=='region_union' else 0))/1e6;cv=(c['phase_end_ns']-(c['deepest_interval_attribution_ns']['outside_measured_region'] if label=='region_union' else 0))/1e6
  rows.append(dict(phase=phase,label=label,baseline_ms=bv,candidate_ms=cv,change_ms=cv-bv,change_percent=100*(cv/bv-1)))
(p/'comparison.json').write_text(json.dumps(dict(diagnostic_pair_only=True,not_benchmark_medians=True,deepest_attribution=True,rows=rows),indent=2)+'\n')
with (p/'comparison.tsv').open('w') as f:
 print('phase','label','baseline_ms','candidate_ms','change_ms','change_percent',sep='\t',file=f)
 for row in rows:print(*(f'{row[k]:.6f}' if isinstance(row[k],float) else row[k] for k in ['phase','label','baseline_ms','candidate_ms','change_ms','change_percent']),sep='\t',file=f)
print((p/'comparison.tsv').read_text())
