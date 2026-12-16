# RBel vocabulary progress

[Default vocabulary](default-vocabulary.md) · [Global inventory](global-inventory.md)

[PR #355](https://github.com/getworkloop/coworker-protocol/pull/355) centralized the default vocabulary.
[PR #364](https://github.com/getworkloop/coworker-protocol/pull/364) merged as `6752e925` after both reviews and a successful CI retry. All 899 local tests and 113 benchmarks passed. The inventory matched 921 names, 344 unqualified.

[PR #369](https://github.com/getworkloop/coworker-protocol/pull/369) merged as `00c035ae`.
Both reviews passed after preserving indexed grant lookups and the original REPL and JSON comparator calls.
All 899 tests, 113 benchmarks and required checks passed. The inventory matched 923 names, 346 unqualified.

[PR #370](https://github.com/getworkloop/coworker-protocol/pull/370) merged as `ae9a7ec0`.
Both reviews, 899 tests, 113 benchmarks and three TeamWorkloop integration tests passed.
The inventory matched 925 globals, 348 unqualified.

## Current batch

`rbel-vocab-04-all-remove` starts at `ae9a7ec0`. Use data-first `all?` and
`remove`. Keep the pack assembly comparator with `bel/rem`. Both old names
remain available. The new examples, 19 compiler tests and 90 performance-tool
tests passed with the definitions loaded into the preceding interpreter for
the predicate and removal checks. Verify the rebuilt runtime matches 927
globals, 350 unqualified. Check the full run in `/tmp/voc04` (tmux
`rbel-vocab-04`), independent reviews and CI before merging.

## Next

Review indexing and search operations, including argument order and missing values.
