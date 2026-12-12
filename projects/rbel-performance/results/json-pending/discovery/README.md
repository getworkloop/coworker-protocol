# Arithmetic discovery

Use standard builds on one M2 Max for these comparisons. Each
link provides alternating paired readings in seconds. The control
is an A/A comparison. The reported threshold is the greater of
10% and twice the median absolute variation. The full response
column uses the 1,785-byte thread/start fixture with its schema.
The initial trial on 371ce045 preceded the loop experiment.
Compare the two parts and their combination against the same
loop on f81cfbe3. Compare later integrations against the matching
loop compiler revisions as listed. Each version uses its own base.

| Trial | Primary | Threshold | Gain and wins | Response gain and wins |
| --- | --- | ---: | ---: | ---: |
| Addition on 371ce045 | number-1140 | [10.00%](early-control.jsonl) | [51.79% in 5/5](early-trial.jsonl) | [4.60% in 3/3](early-response.jsonl) |
| Countdown with loop | control-prefix | [10.00%](count-control.jsonl) | [94.04% in 5/5](count-trial.jsonl) | [16.71% in 3/3](count-response.jsonl) |
| Addition with loop | number-1140 | [10.00%](add-control.jsonl) | [50.80% in 5/5](add-trial.jsonl) | [10.26% in 3/3](add-response.jsonl) |
| Both with loop | control-prefix | [10.00%](both-control.jsonl) | [94.07% in 5/5](both-trial.jsonl) | [26.89% in 3/3](both-response.jsonl) |
| Same build | number-1140 | [10.00%](both-number-control.jsonl) | [51.22% in 5/5](both-number-trial.jsonl) | See previous row |
| Both on ab53d8b3 | json-decode-string-1 | [10.00%](combined-control.jsonl) | [48.46% in 5/5](combined-trial.jsonl) | [24.83% in 3/3](combined-response.jsonl) |
| Both on 3168d1da | json-decode-string-1 | [10.00%](revised-control.jsonl) | [48.70% in 5/5](revised-trial.jsonl) | [25.98% in 3/3](revised-response.jsonl) |

Use the [prepared numeric suffix](../numeric-suffix.rbel.md),
the original string controls and the original JSON micro document
for the three primary workloads. The full acceptance decision uses
fresh profile-guided builds and all gates on the reference Mac.
