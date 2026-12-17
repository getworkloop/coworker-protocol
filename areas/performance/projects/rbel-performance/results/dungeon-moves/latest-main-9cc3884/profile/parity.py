#!/usr/bin/env python3
"""Compare complete submissions and rendered output, removing profiler lines only."""
import json
from pathlib import Path
from sweep import DIAGNOSTIC_LINE
root=Path(__file__).resolve().parent
control=json.loads((root/'control.json').read_text())
profile=json.loads((root/'profile-v2.json').read_text())
assert control['completed'] and profile['completed']
assert len(control['phases'])==len(profile['phases'])
rows=[]
for a,b in zip(control['phases'],profile['phases']):
 row=dict(phase=a['phase'],phase_matches=a['phase']==b['phase'],submission_matches=a['submission']==b['submission'],rendered_output_matches=a['output']==DIAGNOSTIC_LINE.sub('',b['output']))
 rows.append(row)
 assert all(v for k,v in row.items() if k!='phase'),row
(root/'parity.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows,indent=2))
