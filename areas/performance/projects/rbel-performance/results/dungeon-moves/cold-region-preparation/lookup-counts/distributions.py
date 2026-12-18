"""Activation interval distributions within the one instrumented workflow."""
from pathlib import Path
import collections,json,math,statistics
p=Path(__file__).resolve().parent;all_rows=[]
for phase in ['examine_bell','leave_crypt']:
 events=json.loads((p/'analysis'/f'{phase}.raw-events.json').read_text())['events'];groups=collections.defaultdict(list)
 for event in events:
  groups[(event['label'],event['outcome'])].append((event['end_ns']-event['start_ns'])/1e6)
 for (label,outcome),values in groups.items():
  values.sort();all_rows.append(dict(phase=phase,label=label,outcome=outcome,events=len(values),total_ms=sum(values),min_ms=values[0],median_ms=statistics.median(values),p95_ms=values[math.ceil(.95*len(values))-1],max_ms=values[-1]))
(p/'analysis/distributions.json').write_text(json.dumps(all_rows,indent=2)+'\n')
with (p/'analysis/distributions.tsv').open('w') as f:
 columns=['phase','label','outcome','events','total_ms','min_ms','median_ms','p95_ms','max_ms'];print(*columns,sep='\t',file=f)
 for row in all_rows:print(*(f'{row[k]:.6f}' if isinstance(row[k],float) else row[k] for k in columns),sep='\t',file=f)
