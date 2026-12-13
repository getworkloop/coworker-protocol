# Follow the private scope regression

The first revision passed the primary. The automatic rechecks
flagged three of the cases below, so the commit stayed in draft.
Use the same baseline 31fdaf43 throughout. Read each full suite
and the linked original pairs for a check of the spread.

[cce17368 suite](trial-1/suite.txt) · [496ed88d suite](trial-2/suite.txt) · [7e3b00c9 suite](trial-3/suite.txt) · [ea0027d6 suite](trial-4/suite.txt) · [6680cb8d suite](trial-5/suite.txt)

For diagnosis, group three pairs at a time. The control column
shows the median absolute variation in five A/A groups. Use ten
fresh groups in each path assignment and calculate the combined
median of twenty group changes. Positive changes mean slower.
Times in the last two columns are separate medians, in ns.
A dash means the runner did not trigger that document.

| Revision | Case | Automatic | A/A | Original | Reversed | Overall | Slower | Main | Trial |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| cce17368 | public-get-first-id | [+25.29%](trial-1/nano-repeat.jsonl) | [13.63%](trial-1/nano-aa.jsonl) | [+5.53%](trial-1/nano-original.jsonl) | [+6.12%](trial-1/nano-reversed.jsonl) | +6.12% | 12/20 | 875.0 | 896.0 |
| cce17368 | scope-overflow-miss-prepared | [+14.63%](trial-1/nano-repeat.jsonl) | [2.38%](trial-1/nano-aa.jsonl) | [+9.64%](trial-1/nano-original.jsonl) | [+14.29%](trial-1/nano-reversed.jsonl) | +11.90% | 20/20 | 42.0 | 47.0 |
| cce17368 | bel-list-traversal-16 | [+12.98%](trial-1/micro-repeat.jsonl) | [0.71%](trial-1/micro-aa.jsonl) | [+2.10%](trial-1/micro-original.jsonl) | [+2.21%](trial-1/micro-reversed.jsonl) | +2.10% | 16/20 | 5,944.0 | 6,167.0 |
| cce17368 | bel-append-eight | [+9.62%](trial-1/micro-repeat.jsonl) | [12.15%](trial-1/micro-aa.jsonl) | [-4.33%](trial-1/micro-original.jsonl) | [-2.73%](trial-1/micro-reversed.jsonl) | -4.21% | 8/20 | 1,500.0 | 1,459.0 |
| 496ed88d | public-get-first-id | [+1.74%](trial-2/nano-repeat.jsonl) | [4.20%](trial-2/nano-aa.jsonl) | [+4.71%](trial-2/nano-original.jsonl) | [+0.24%](trial-2/nano-reversed.jsonl) | +4.71% | 11/20 | 875.0 | 958.0 |
| 496ed88d | scope-overflow-miss-prepared | [+11.90%](trial-2/nano-repeat.jsonl) | [2.38%](trial-2/nano-aa.jsonl) | [+13.24%](trial-2/nano-original.jsonl) | [+11.90%](trial-2/nano-reversed.jsonl) | +12.05% | 20/20 | 42.0 | 47.5 |
| 496ed88d | bel-list-traversal-16 | [-1.43%](trial-2/micro-repeat.jsonl) | [1.20%](trial-2/micro-aa.jsonl) | [+4.19%](trial-2/micro-original.jsonl) | [+2.32%](trial-2/micro-reversed.jsonl) | +3.87% | 15/20 | 5,937.5 | 6,146.0 |
| 496ed88d | bel-append-eight | [+4.24%](trial-2/micro-repeat.jsonl) | [10.55%](trial-2/micro-aa.jsonl) | [-6.40%](trial-2/micro-original.jsonl) | [+1.40%](trial-2/micro-reversed.jsonl) | +0.04% | 10/20 | 1,542.0 | 1,500.0 |
| 7e3b00c9 | public-get-first-id | [+15.80%](trial-3/nano-repeat.jsonl) | [17.80%](trial-3/nano-aa.jsonl) | [-8.21%](trial-3/nano-original.jsonl) | [+9.84%](trial-3/nano-reversed.jsonl) | -1.80% | 9/20 | 875.0 | 979.5 |
| 7e3b00c9 | scope-overflow-miss-prepared | [-82.93%](trial-3/nano-repeat.jsonl) | [2.38%](trial-3/nano-aa.jsonl) | [-82.93%](trial-3/nano-original.jsonl) | [-82.93%](trial-3/nano-reversed.jsonl) | -82.93% | 0/20 | 41.0 | 7.0 |
| 7e3b00c9 | bel-list-traversal-16 | [+5.63%](trial-3/micro-repeat.jsonl) | [1.17%](trial-3/micro-aa.jsonl) | [+3.88%](trial-3/micro-original.jsonl) | [+4.02%](trial-3/micro-reversed.jsonl) | +3.88% | 19/20 | 5,917.0 | 6,153.0 |
| 7e3b00c9 | bel-append-eight | [+0.23%](trial-3/micro-repeat.jsonl) | [6.30%](trial-3/micro-aa.jsonl) | [+8.71%](trial-3/micro-original.jsonl) | [+5.70%](trial-3/micro-reversed.jsonl) | +7.32% | 13/20 | 1,500.0 | 1,646.0 |
| ea0027d6 | public-get-first-id | [+14.58%](trial-4/nano-repeat.jsonl) | [5.47%](trial-4/nano-aa.jsonl) | [+31.31%](trial-4/nano-original.jsonl) | [+17.25%](trial-4/nano-reversed.jsonl) | +19.53% | 18/20 | 833.0 | 1,020.5 |
| ea0027d6 | scope-overflow-miss-prepared | [-83.72%](trial-4/nano-repeat.jsonl) | [0.00%](trial-4/nano-aa.jsonl) | [-83.33%](trial-4/nano-original.jsonl) | [-83.33%](trial-4/nano-reversed.jsonl) | -83.33% | 0/20 | 42.0 | 7.0 |
| ea0027d6 | bel-list-traversal-16 | [+2.45%](trial-4/micro-repeat.jsonl) | [1.15%](trial-4/micro-aa.jsonl) | [+3.86%](trial-4/micro-original.jsonl) | [+3.87%](trial-4/micro-reversed.jsonl) | +3.87% | 17/20 | 5,931.0 | 6,187.5 |
| ea0027d6 | bel-append-eight | [+19.55%](trial-4/micro-repeat.jsonl) | [7.50%](trial-4/micro-aa.jsonl) | [+13.16%](trial-4/micro-original.jsonl) | [+4.26%](trial-4/micro-reversed.jsonl) | +7.32% | 15/20 | 1,459.0 | 1,583.5 |
| 6680cb8d | public-get-first-id | [+13.36%](trial-5/nano-repeat.jsonl) | [31.13%](trial-5/nano-aa.jsonl) | [+18.04%](trial-5/nano-original.jsonl) | [+7.13%](trial-5/nano-reversed.jsonl) | +11.31% | 16/20 | 834.0 | 958.0 |
| 6680cb8d | scope-overflow-miss-prepared | [-83.33%](trial-5/nano-repeat.jsonl) | [0.00%](trial-5/nano-aa.jsonl) | [-83.33%](trial-5/nano-original.jsonl) | [-83.33%](trial-5/nano-reversed.jsonl) | -83.33% | 0/20 | 41.5 | 7.0 |
| 6680cb8d | bel-list-traversal-16 | [+3.65%](trial-5/micro-repeat.jsonl) | [1.15%](trial-5/micro-aa.jsonl) | [+5.17%](trial-5/micro-original.jsonl) | [+5.00%](trial-5/micro-reversed.jsonl) | +5.17% | 20/20 | 5,917.0 | 6,160.0 |
| 6680cb8d | bel-append-eight | [-8.62%](trial-5/micro-repeat.jsonl) | [8.50%](trial-5/micro-aa.jsonl) | [+14.49%](trial-5/micro-original.jsonl) | [+3.81%](trial-5/micro-reversed.jsonl) | +8.01% | 15/20 | 1,541.5 | 1,542.0 |

The first trial slowed the prepared read in every group. Adding
a marker to each lexical scope changed the size of the object
copied when entering the evaluator. Keep the marker independent
of language data. Repack the name-length filter alongside the
marker and rely on exact lookups to check any colliding lengths.
The new test bounds scope size by the old field layout. Compare
all revisions to the same clean baseline. This change alone did
not resolve the slowdown. The second trial 496ed88d still lost
all 20 groups. Evaluate the atomic body of a parameterless
closure directly in its captured scope when no compiler plan
or observer is active. Keep the depth and arity checks. Use
the runner result for each commit and keep the grouped diagnosis
separate.

The atomic body change in 7e3b00c9 resolved the prepared read
but did not clear the automatic public lookup gate. The ten
pairs gave a 15.80% slowdown. The grouped comparison in both
paths measured a 1.80% speedup with 17.80% A/A variation.
Retain the rejection. The next revision skipped the operator
frame for a callable that evaluates to itself.

Revision ea0027d6 slowed public-get-first-id by 14.58% in the
runner and 19.53% across both path assignments. The runner
also flagged bel-append-eight at 19.55% slower. The longer
check put append at 7.32% slower. The revision stayed in
draft. Restore ordinary operator evaluation and limit the new
change to public plans where the operator is ready and every
argument has an immediate, effect-free static expansion.
