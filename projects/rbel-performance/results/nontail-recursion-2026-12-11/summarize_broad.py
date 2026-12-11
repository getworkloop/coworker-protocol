import json
import re
import statistics
import sys
from collections import defaultdict

samples = defaultdict(dict)
pattern = re.compile(r'^(\S+)\s+([0-9]+(?:\.[0-9]+)?)$')
for line in open(sys.argv[1]):
    row = json.loads(line)
    for line in row['stdout'].splitlines():
        match = pattern.match(line)
        if match:
            samples[(row['document'], match.group(1), row['pair'])][row['name']] = float(match.group(2))
cases = defaultdict(list)
for (doc, case, pair), values in samples.items():
    if set(values) == {'pgo-5df', 'non-tail-candidate'} and values['pgo-5df']:
        cases[(doc, case)].append((values['non-tail-candidate'] / values['pgo-5df'] - 1) * 100)
complete = {k: v for k, v in cases.items() if len(v) == 5}
for (doc, case), values in sorted(complete.items(), key=lambda item: -statistics.median(item[1])):
    if statistics.median(values) > 5:
        print(doc, case, 'median_regression_percent', round(statistics.median(values), 2),
              'pairs', [round(v, 2) for v in values])
print('complete_cases', len(complete))
