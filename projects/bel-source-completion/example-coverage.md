# Reference example coverage

The frozen reference has 226 RBel example blocks. `check-examples.py` inventories them without changing their bodies or expected results. The source-order Rust test checks ordinary active examples; the inventory does not count pending examples as passing.

Of these, 213 use inline expectations. Thirteen use a `>` marker and a separate text fence: nine expected errors, three value printouts, and one random sample. The project harness reads those adjacent fences directly and can check them through a native or WASI CLI with `--command`.

The primitive error at line 1113 has deliberately unspecified wording in the guide. Its check establishes the evaluator and `all` first, then requires an evaluation error. The other legacy error cases check their symbolic error tags. The random sequence at line 7213 is an illustration, so its check verifies ten values in the documented range rather than a particular sequence.

The legacy printout at line 4413 says `(nil t nil)`, whereas applying the unchanged `combine` definition to `and`, `car`, and `cdr` produces `(nil b nil)`: `and` returns its last truthy value. The `digit` illustration at line 5645 similarly shows `t`, while its unchanged definition returns the truthy membership tail `"a9876543210"`. The default harness checks exact output and therefore leaves both discrepancies visible. Its explicit `--truthiness-illustration` option checks the illustrated truth patterns; use requires the recorded scope decision, rather than silently treating different values as equal.

Run `python3 projects/bel-source-completion/check-examples.py --report /tmp/bel-example-coverage.json` for the current inventory. Add `--command /path/to/rbel` to execute every legacy case. Unsupported functions, mismatches, and timeouts fail the check; they are not skipped because their source blocks are pending.
