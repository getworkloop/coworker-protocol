"""Summarize the raw JSONL without mixing different runs or binaries."""
import json
from statistics import median
import sys

print('mode case rows setup_ms cold_ms warm_n median_ms max_ms median_cpu_ms peak_rss')
for path in sys.argv[1:]:
    print(path)
    with open(path) as f:
        for line in f:
            row = json.loads(line)
            key = 'ms' if 'ms' in row['cold'] else 'receipt_ms'
            times = [s[key] for s in row['warm']]
            cpu = [s['cpu_ms'] for s in row['warm'] if 'cpu_ms' in s]
            print(row['mode'], row['case'], row['n'], round(row['setup_ms'], 2),
                  round(row['cold'][key], 3), len(times), round(median(times), 3),
                  round(max(times), 3), round(median(cpu), 3) if cpu else '-', row['peak_rss'])
