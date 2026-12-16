# RBel vocabulary progress

[Default vocabulary](default-vocabulary.md) · [Global inventory](global-inventory.md)

[PR #355](https://github.com/getworkloop/coworker-protocol/pull/355) centralized the default vocabulary.
[PR #364](https://github.com/getworkloop/coworker-protocol/pull/364) merged as `6752e925` after both reviews and a successful CI retry. All 899 local tests and 113 benchmarks passed. The inventory matched 921 names, 344 unqualified.

## Current batch

Cycle 2 on `rbel-vocab-02-predicates` starts at `6752e925`. Use `contains?` and
`any?` in conditions. Keep qualified Bel calls for matching suffixes and custom
comparisons. Both old globals remain available. Check for 923 globals, 346
unqualified. Local runs write to `/tmp/voc02` in tmux `rbel-vocab-02`.
Verify the full suite, independent reviews and CI before merging.

## Next

Review remaining list operations and the legacy names still in use by
runtime optimizations and benchmarks.
