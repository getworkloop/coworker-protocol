# Reference example coverage

The frozen reference has 226 RBel example blocks. `check-examples.py` inventories them without changing their bodies or expected results. The source-order Rust test checks ordinary active examples; the inventory does not count pending examples as passing.

Of these, 213 use inline expectations. Thirteen use a `>` marker and a separate text fence: nine expected errors, three value printouts, and one random sample. The project harness reads those adjacent fences directly and can check them through a native or WASI CLI with `--command`.

The primitive error at line 1113 has deliberately unspecified wording in the guide. Its check establishes the evaluator and `all` first, then requires an evaluation error. The other legacy error cases check their symbolic error tags. The random sequence at line 7213 is an illustration, so its check verifies ten values in the documented range rather than a particular sequence.

The legacy printout at line 2861 shows `(t t t)` for `literal`; its unchanged definition produces `((nil o apply) t t)` because `in` returns a membership tail. The line 4413 printout says `(nil t nil)`, whereas applying the unchanged `combine` definition to `and`, `car`, and `cdr` produces `(nil b nil)`: `and` returns its last truthy value. The `digit` illustration at line 5645 similarly shows `t`, while its unchanged definition returns the truthy membership tail `"a9876543210"`. The default harness checks exact output and leaves these discrepancies visible. Its explicit `--truthiness-illustration` option checks the illustrated truth patterns. Randall approved documented supporting corrections and verification decisions while preserving the reference; the line 2861 result was also checked exactly through the CLI.

Run `python3 projects/bel-source-completion/check-examples.py --report /tmp/bel-example-coverage.json` for the current inventory. Add `--command /path/to/rbel` to execute every legacy case. Unsupported functions, mismatches, and timeouts fail the check; they are not skipped because their source blocks are pending.

`--timeout` sets the per-case execution limit. `--line` selects individual legacy cases for a focused rerun; it does not change the full inventory or establish that other cases passed. Checks emit results immediately and use string success markers to keep predicate verification separate from symbol-formatting costs.
