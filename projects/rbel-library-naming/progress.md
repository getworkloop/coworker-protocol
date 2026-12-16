# RBel vocabulary progress

[Default vocabulary](default-vocabulary.md) · [Global inventory](global-inventory.md)

[PR #355](https://github.com/getworkloop/coworker-protocol/pull/355) centralized the default vocabulary.
[PR #364](https://github.com/getworkloop/coworker-protocol/pull/364) merged as `6752e925` after both reviews and a successful CI retry. All 899 local tests and 113 benchmarks passed. The inventory matched 921 names, 344 unqualified.

[PR #369](https://github.com/getworkloop/coworker-protocol/pull/369) merged as `00c035ae`.
Both reviews passed after preserving indexed grant lookups and the original REPL and JSON comparator calls.
All 899 tests, 113 benchmarks and required checks passed. The inventory matched 923 names, 346 unqualified.

## Current batch

`rbel-vocab-03-duplicates` starts at `00c035ae`. Use `duplicates` and
`starts-with?` with default equality. Keep both original bindings available.
Check for 925 globals, 348 unqualified. Local runs write to `/tmp/voc03`
in tmux `rbel-vocab-03`. Verify independent reviews, full tests and CI before merging.

## Next

Review `all?` and `remove` including custom comparisons and optimizer dependencies.
