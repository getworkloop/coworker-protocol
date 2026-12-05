import json
from pathlib import Path
import sys

report, current, original = map(Path, sys.argv[1:])
root = report.parent
expected, replay = (json.loads(f.read_text()) for f in (original, current))
assert replay['completed']
def transcripts(run):
    return [(p['phase'], p['submission'], p['output']) for p in run['phases']]
assert transcripts(expected)==transcripts(replay)
counters = {'total':{}, 'branch':{}}
for line in report.read_text().splitlines():
    kind, phase, origin, *values = line.split('\t')
    if kind in counters:
        counters[kind][int(phase),origin]=[int(v) for v in values]
result = {}
for index, phase in enumerate(replay['phases']):
    result[phase['phase']] = {}
    for origin in ('fresh','restored'):
        calls, cells, errors = counters['total'][index,origin]
        direct, = counters['branch'][index,origin]
        result[phase['phase']][origin] = {
            'ordinary_decodes':calls,
            'ordinary_operand_cells':cells,
            'decode_errors':errors,
            'direct_branches':direct,
        }
(root/'admission-summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2))
