# Scope, loop and lookup discovery

Each comparison used a single M2 Max and the same pinned `no-pgo`
build flags for both sides. Control and trial links contain the
five pairs in seconds. Apply the greater of 10% or twice the
median absolute A/A variation, with at least four wins. The
separate complete check used the original 1,785-byte thread/start
fixture with its schema. Do not add the gains from different rows.

| Change | Primary | Threshold | Gain and wins | Complete response |
| --- | --- | ---: | ---: | ---: |
| Scope on f81cfbe3 | json-decode-one-field | [10.00%](early-control.jsonl) | [21.27% in 5/5](early-trial.jsonl) | [11.13% in 3/3](early-response.jsonl) |
| Scope after arithmetic | json-decode-one-field | [10.00%](scope-control.jsonl) | [30.88% in 5/5](scope-trial.jsonl) | [15.08% in 3/3](scope-response.jsonl) |
| Scope with shared edit checks | json-decode-one-field | [10.00%](edit-control.jsonl) | [31.80% in 5/5](edit-trial.jsonl) | [14.54% in 3/3](edit-response.jsonl) |
| Reuse after scope | ordinary-string-113 | [10.00%](reuse-control.jsonl) | [75.66% in 5/5](reuse-trial.jsonl) | [6.26% in 3/3](reuse-response.jsonl) |
| Lookup guard after reuse | codex-thread-start-decode | [10.00%](guard-control.jsonl) | [23.38% in 4/5](guard-trial.jsonl) | — |
| Combined on both arithmetic changes | json-decode-one-field | [10.00%](combined-control.jsonl) | [32.50% in 5/5](combined-trial.jsonl) | [40.13% in 3/3](combined-response.jsonl) |
| Implicit default on ab53d8b3 | json-decode-true-boolean-schema | [10.00%](default-control.jsonl) | [-0.63% in 1/5](default-trial.jsonl) | — |

The scope trial after arithmetic compared the same combined counts
and additions on ab53d8b3. Repeat with an added shared edit test,
then add loop-local reuse. The one-field case improved consistently in both scope trials.
Test the callback on the [89 actual string suffixes](suffixes.jsonl)
with the original public reader. The paired gain of 23.29% in five
wins is smaller than on repeated characters. The latter reuses a
single key while the application makes more distinct comparisons.
Keep the returned string and entire remainder in each expectation.

After reuse, a separate [profile](profile.json) of a seven-call
replay found 454 of 1,476 samples under region_avoids_lookup.
Recognize a potential literal before checking the remaining fields.
The complete response improved from 902.950 ms to 676.910 ms in
the five-pair comparison. A [small input comparison](guard-small.jsonl)
found only 1.82% on one field and little change on one character.
The final combination on the two arithmetic changes and 3168d1da
passed 50 targeted Rust tests along with both decoder documents.
The complete response went from 1,005.230 ms to 601.814 ms in
three wins. The unrelated implicit default trial improved neither
its primary nor the case for keeping additional compiler logic.
It is absent from the combined build.

The M4 Max determines acceptance with fresh profile-guided builds.
