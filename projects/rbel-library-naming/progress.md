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

[PR #371](https://github.com/getworkloop/coworker-protocol/pull/371) merged as `bf22977a`.
Both reviews, 899 tests, 113 benchmarks, both pack checks and required CI passed.
The inventory matched 927 globals, 350 unqualified.

[PR #372](https://github.com/getworkloop/coworker-protocol/pull/372) merged as `882898b6`.
Both reviews, 899 tests, 113 benchmarks, both pack checks, nine YAML tests
and required CI passed. The inventory matched 927 globals, 350 unqualified, 324 shared.

[PR #373](https://github.com/getworkloop/coworker-protocol/pull/373) merged as `e4ccdd10`.
Both reviewers cleared the optimizer and get rebinding fixes. Required CI,
899 tests, 113 benchmarks, both pack checks and nine YAML tests passed.
The inventory matched 927 globals, 350 unqualified, 323 shared.

## Current batch

`rbel-vocab-07-sort` starts at `e4ccdd10`. Migrate the three facilities
calls to `(sort items before)`. Keep comparator-first `bel/sort`.
The 19 compiler and 90 performance-tool tests passed. The new regression
passed on the previous interpreter with the wrapper loaded. Verify both
reviews, CI and the full run in `/tmp/voc07` (tmux `rbel-vocab-07`).
Expect unchanged names and 322 shared bindings.

## Next

Check the predicate vocabulary, starting with string? and symbol?.
