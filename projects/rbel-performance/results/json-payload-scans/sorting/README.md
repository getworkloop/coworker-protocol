# Repeated call evidence

[Checked examples and counts](repeat-sorting.rbel.md)

[base215 control](base215/control.jsonl) · [base215 repeat](base215/repeat.jsonl) · [base215 screen](base215/screen.jsonl) · [base213 control](base213/control.jsonl) · [base213 repeat](base213/repeat.jsonl) · [base213 screen](base213/screen.jsonl)

## Last-row lookup and sort review

Against 07ff4846, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-sort-integers | 8,000 | -1.32% | -21.0 | -0.1680 | 1/10 |
| public-get-last-id | 8,000 | +3.18% | +9.0 | +0.0720 | 7/10 |

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-sort-integers | 8,000 | -3.72% | -61.0 | -0.4880 | 1/10 |
| public-get-last-id | 8,000 | -16.44% | -59.5 | -0.4760 | 0/10 |
