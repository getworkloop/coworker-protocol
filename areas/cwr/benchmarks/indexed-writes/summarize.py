"""Report observed median and max milliseconds. Exclude incomplete runs."""
from collections import defaultdict
import csv
from pathlib import Path
from statistics import median


for path in sorted(Path(__file__).parent.glob('*/*.csv')):
    rows = list(csv.DictReader(path.open()))
    if not rows or 'phase' not in rows[0] or rows[-1]['phase'] != 'verified':
        continue
    samples = defaultdict(list)
    for row in rows:
        if row['phase'] in ('setup', 'parent', 'insert', 'append', 'scalar', 'change', 'restore'):
            samples[row['phase']].append(float(row['ms']))
    print(path.parent.name, path.stem, *(f'{name} {median(ms):.1f}/{max(ms):.1f} ({len(ms)})'
                                       for name, ms in samples.items()))

for plan in ('original', 'final'):
    folder = Path(__file__).parent / plan
    samples = defaultdict(list)
    for path in sorted(folder.glob('pair-*.csv')):
        with path.open() as source:
            rows = list(csv.DictReader(source))
        if not rows or rows[-1]['phase'] != 'verified':
            continue
        for row in rows:
            if row['phase'] in ('setup', 'parent', 'insert', 'append', 'scalar', 'change', 'restore'):
                samples[row['phase']].append(float(row['ms']))
    if samples:
        print(plan, 'paired', *(f'{name} {median(ms):.1f}/{max(ms):.1f} ({len(ms)})'
                                for name, ms in samples.items()))
