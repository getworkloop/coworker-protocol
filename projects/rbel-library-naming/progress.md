# RBel vocabulary progress

[Default vocabulary](default-vocabulary.md) · [Global inventory](global-inventory.md)

[PR #355](https://github.com/getworkloop/coworker-protocol/pull/355) centralized the default vocabulary.
[PR #364](https://github.com/getworkloop/coworker-protocol/pull/364) merged as `6752e925` after both reviews and a successful CI retry. All 899 local tests and 113 benchmarks passed. The inventory matched 921 names, 344 unqualified.

## Current batch

[PR #369](https://github.com/getworkloop/coworker-protocol/pull/369) on `rbel-vocab-02-predicates` starts at `6752e925`. Use `contains?` and
`any?` in conditions. Keep qualified Bel calls for matching suffixes and custom
comparisons. Both old globals remain available. Check for 923 globals, 346
unqualified. Local runs write to `/tmp/voc02b` in tmux `rbel-vocab-02`.
The application review found no missed migrations. The runtime review found
that two grant checks would lose indexed lookup. Both now keep their original
`some` and `mem` calls. The initial 19 compiler and 90 performance tool tests
passed. The full suite found 13 document REPL failures and three missed
JSON optimizations. The WebAssembly REPL failed in CI too. Both paths retain
the original custom-comparator `mem` call for bootstrap and optimizer support.
Verify the rebuilt interpreter, full suite, both follow-up reviews and
CI on the updated commit before merging.

## Next

Review remaining list operations and the legacy names still in use by
runtime optimizations and benchmarks.
