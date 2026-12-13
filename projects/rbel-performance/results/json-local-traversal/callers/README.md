# Repeated call evidence

[Checked examples and counts](repeated-work.rbel.md)

[base218 control](base218/control.jsonl) · [base218 repeat](base218/repeat.jsonl) · [base218 screen](base218/screen.jsonl) · [base213 control](base213/control.jsonl) · [base213 repeat](base213/repeat.jsonl) · [base213 screen](base213/screen.jsonl)

## Material regression review

Against ca404a11, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | +0.61% | +4.5 | +0.0360 | 5/10 |
| bel-list-traversal-16 | 1,000 | -0.46% | -28.5 | -0.0285 | 4/10 |
| bel-list-traversal-32 | 1,000 | -0.46% | -53.5 | -0.0535 | 4/10 |
| bel-list-traversal-8 | 1,000 | -1.26% | -43.0 | -0.0430 | 3/10 |
| bel-nof-rand-ten | 128 | -0.96% | -689.0 | -0.0882 | 4/10 |
| bel-two-parameter-call | 8,000 | -1.31% | -7.5 | -0.0600 | 2/10 |
| bootstrap-reduce-join-two | 8,000 | +3.40% | +7.0 | +0.0560 | 8/10 |
| launch-apply-or | 8,000 | -0.62% | -1.0 | -0.0080 | 4/10 |
| len-eight-symbols-dynamic | 128 | -0.97% | -264.5 | -0.0339 | 4/10 |
| loaded-sequential-writes | 128 | -0.77% | -1,152.0 | -0.1475 | 4/10 |
| public-get-first-id | 8,000 | -1.93% | -5.0 | -0.0400 | 3/10 |
| runtime-append-eight | 8,000 | +1.55% | +10.5 | +0.0840 | 6/10 |
| scope-overflow-miss-prepared | 8,000 | +0.00% | +0.0 | +0.0000 | 2/10 |

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | -6.00% | -49.0 | -0.3920 | 2/10 |
| bel-list-traversal-16 | 1,000 | +2.11% | +126.5 | +0.1265 | 8/10 |
| bel-list-traversal-32 | 1,000 | +3.18% | +362.5 | +0.3625 | 9/10 |
| bel-list-traversal-8 | 1,000 | +2.12% | +68.5 | +0.0685 | 8/10 |
| bel-nof-rand-ten | 128 | -0.20% | -146.5 | -0.0188 | 5/10 |
| bel-two-parameter-call | 8,000 | +2.90% | +16.0 | +0.1280 | 10/10 |
| bootstrap-reduce-join-two | 8,000 | -4.39% | -10.0 | -0.0800 | 0/10 |
| launch-apply-or | 8,000 | +1.55% | +2.5 | +0.0200 | 7/10 |
| len-eight-symbols-dynamic | 128 | -59.88% | -40,550.0 | -5.1904 | 0/10 |
| loaded-sequential-writes | 128 | -20.71% | -38,798.0 | -4.9661 | 0/10 |
| public-get-first-id | 8,000 | -16.64% | -52.0 | -0.4160 | 0/10 |
| runtime-append-eight | 8,000 | +0.68% | +4.5 | +0.0360 | 5/10 |
| scope-overflow-miss-prepared | 8,000 | -83.72% | -35.0 | -0.2800 | 0/10 |
