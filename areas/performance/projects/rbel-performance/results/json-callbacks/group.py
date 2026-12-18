"""Summarize adjacent fixed-size groups in the serial pairs.py output."""
import json
from statistics import median
import sys

path, primary, size = sys.argv[1:]
size = int(size)
with open(path) as source:
    rows = [json.loads(line) for line in source]
assert len(rows) % size == 0
for name in rows[0]['A']:
    gains = [100 * (1 - pair['B'][name] / pair['A'][name]) for pair in rows]
    groups = [median(gains[i:i + size]) for i in range(0, len(rows), size)]
    if name == primary:
        print('group gains', groups)
    times = [1000 * median(r[key][name] for r in rows) for key in 'AB']
    print(name, *[round(t, 4) for t in times], 'ms', 'gain', median(groups),
          'absolute', median(map(abs, groups)), 'wins', sum(g > 0 for g in groups),
          'of', len(groups))
