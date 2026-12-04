"""Reproduce inclusive duration totals grouped by stage and outcome, offline only."""
from pathlib import Path
import collections,json
p=Path(__file__).resolve().parent;summaries={}
for phase in ['examine_bell','leave_crypt']:
 report=json.loads((p/'analysis'/f'{phase}.raw-events.json').read_text());groups=collections.defaultdict(lambda:[0,0])
 for event in report['events']:
  key=event['label']+'::'+event['outcome'];groups[key][0]+=1;groups[key][1]+=event['end_ns']-event['start_ns']
 summaries[phase]={key:dict(events=n,inclusive_ms=ns/1e6) for key,(n,ns) in groups.items()}
(p/'analysis/outcomes.json').write_text(json.dumps(summaries,indent=2)+'\n')
