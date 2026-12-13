# Repeated call evidence

[Checked examples and counts](repeated-work.rbel.md)

[base215 control](base215/control.jsonl) · [base215 repeat](base215/repeat.jsonl) · [base215 screen](base215/screen.jsonl) · [base213 control](base213/control.jsonl) · [base213 repeat](base213/repeat.jsonl) · [base213 screen](base213/screen.jsonl)

## Material regression review

Against 07ff4846, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | +3.28% | +24.5 | +0.1960 | 7/10 |
| bel-list-traversal-16 | 1,000 | +0.04% | +2.5 | +0.0025 | 5/10 |
| bel-list-traversal-32 | 1,000 | -2.05% | -253.5 | -0.2535 | 3/10 |
| bel-list-traversal-8 | 1,000 | +0.03% | +1.0 | +0.0010 | 5/10 |
| bel-nof-rand-ten | 128 | -0.20% | -142.0 | -0.0182 | 5/10 |
| bel-two-parameter-call | 8,000 | -1.02% | -6.0 | -0.0480 | 3/10 |
| bootstrap-reduce-join-two | 8,000 | -3.57% | -8.5 | -0.0680 | 2/10 |
| launch-apply-or | 8,000 | +1.23% | +2.0 | +0.0160 | 6/10 |
| len-eight-symbols-dynamic | 128 | -0.48% | -342.0 | -0.0438 | 5/10 |
| loaded-sequential-writes | 128 | -1.84% | -3,104.5 | -0.3974 | 2/10 |
| public-get-first-id | 8,000 | -0.55% | -1.5 | -0.0120 | 3/10 |
| runtime-append-eight | 8,000 | +6.55% | +46.0 | +0.3680 | 7/10 |
| scope-overflow-miss-prepared | 8,000 | +0.00% | +0.0 | +0.0000 | 4/10 |

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | -4.09% | -36.0 | -0.2880 | 1/10 |
| bel-list-traversal-16 | 1,000 | +3.10% | +190.5 | +0.1905 | 8/10 |
| bel-list-traversal-32 | 1,000 | +3.10% | +359.0 | +0.3590 | 9/10 |
| bel-list-traversal-8 | 1,000 | +4.31% | +141.5 | +0.1415 | 9/10 |
| bel-nof-rand-ten | 128 | +2.93% | +2,081.5 | +0.2664 | 8/10 |
| bel-two-parameter-call | 8,000 | +3.20% | +18.0 | +0.1440 | 7/10 |
| bootstrap-reduce-join-two | 8,000 | +3.71% | +8.5 | +0.0680 | 8/10 |
| launch-apply-or | 8,000 | +1.85% | +3.0 | +0.0240 | 7/10 |
| len-eight-symbols-dynamic | 128 | +2.40% | +1,660.0 | +0.2125 | 9/10 |
| loaded-sequential-writes | 128 | -15.72% | -30,526.5 | -3.9074 | 0/10 |
| public-get-first-id | 8,000 | -20.09% | -67.5 | -0.5400 | 0/10 |
| runtime-append-eight | 8,000 | +5.32% | +37.0 | +0.2960 | 8/10 |
| scope-overflow-miss-prepared | 8,000 | -83.33% | -35.0 | -0.2800 | 0/10 |
