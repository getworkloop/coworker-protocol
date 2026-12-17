import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
reference = json.loads(Path(sys.argv[1]).read_text())
output = Path(sys.argv[2])
marker = re.compile(r'RBEL_PRIVATE_LIST_PROFILE ([^\n]+)\n')
summary = {}
for arm in ('baseline', 'candidate'):
    record = json.loads((output / f'{arm}.json').read_text())
    assert record['completed'] and record['provider_calls'] == 0
    for control, replay in zip(reference['phases'], record['phases'], strict=True):
        phase = control['phase']
        assert (phase, control['submission']) == (replay['phase'], replay['submission'])
        assert control['output'] == marker.sub('', replay['output']), (arm, phase)
        rows = marker.findall(replay['output'])
        if phase not in ('examine_bell', 'leave_crypt'):
            assert not rows
            continue
        name, oversized, nested, pairs, open_span, steps = rows[0].split('\t')
        assert name == 'COUNTS' and len(rows) == 14 and int(nested) == 0 and open_span == 'false'
        arities = {}
        for row in rows[1:]:
            marker_name, arity, *values = row.split('\t')
            assert marker_name == 'ARITY'
            seen, eligible, completed, fresh, total, compiled = map(int, values)
            assert seen >= eligible == completed and fresh == int(arity) * completed
            assert compiled == (completed if arm == 'candidate' else 0)
            arities[arity] = dict(seen=seen, eligible=eligible, completed=completed, fresh_spine_pairs=fresh,
                                  total_pairs=total, native_entries=compiled)
        summary.setdefault(phase,{})[arm] = dict(vm_steps=int(steps), all_vm_pairs=int(pairs),
                                             overflow_arity=int(oversized), private_list_arities=arities)
for phase in summary.values():
    a,b = (phase[arm] for arm in ('baseline','candidate'))
    assert a['overflow_arity'] == b['overflow_arity']
    for arity,counts in a['private_list_arities'].items():
        assert counts['seen'] == b['private_list_arities'][arity]['seen']
    phase['reduction'] = {
        'vm_steps':a['vm_steps']-b['vm_steps'],
        'all_vm_pairs':a['all_vm_pairs']-b['all_vm_pairs'],
        'private_list_pairs':sum(r['total_pairs'] for r in a['private_list_arities'].values())
            - sum(r['total_pairs'] for r in b['private_list_arities'].values()),
    }
report = {'exact_replay_parity':True, 'provider_calls':0, 'moves':summary}
(output/'summary.json').write_text(json.dumps(report, indent=2)+'\n')
print(json.dumps({m: v['reduction'] for m,v in summary.items()}, indent=2))
