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

[PR #374](https://github.com/getworkloop/coworker-protocol/pull/374) merged as `795a9c18`.
Both reviews, required CI, 899 tests, 113 benchmarks, both pack checks and
nine YAML tests passed. The character example returned "imps". The inventory
matched 927 globals, 350 unqualified, 322 shared. The excluded planner
corpus retains comparator-first sort and already failed on unbound car.

[PR #375](https://github.com/getworkloop/coworker-protocol/pull/375) merged as `05408a1e`.
Both reviewers cleared the JSON and apply callback fixes. All required
checks, 899 tests, 113 benchmarks, 16 configuration tests, both pack checks
and nine YAML tests passed. Verified 929 globals, 352 unqualified, 322 shared.

[PR #376](https://github.com/getworkloop/coworker-protocol/pull/376) merged as `cae6c2a1`.
Both reviews, required checks, 899 tests, 113 benchmarks, both pack checks
and nine YAML tests passed. Verified 932 globals, 355 unqualified, 322 shared.

[PR #377](https://github.com/getworkloop/coworker-protocol/pull/377) merged as `aa7b9039`.
Both reviews, required checks, 899 tests, 113 benchmarks, both pack checks
and nine YAML tests passed. Verified 936 globals, 359 unqualified, 322 shared.

[PR #379](https://github.com/getworkloop/coworker-protocol/pull/379) merged as `ab13e1ed`.
Review caught the private CLI binding and seven TypeScript calls. The assignment warning fixture now exercises `bel/car`. Both
reviews, required checks, 901 tests, 113 benchmarks, both pack checks
and nine YAML tests passed. Verified 937 globals, 360 unqualified, 322 shared.

[PR #381](https://github.com/getworkloop/coworker-protocol/pull/381) merged as `688035ce`.
Both reviews, required checks, 903 tests, 113 benchmarks, both pack checks
and nine YAML tests passed. Verified 940 globals, 363 unqualified, 322 shared.

[PR #382](https://github.com/getworkloop/coworker-protocol/pull/382) merged as `65ea9e7d`.
Both reviews, required checks, 903 tests, 113 benchmarks, both pack checks
and nine YAML tests passed. Verified 942 globals, 365 unqualified, 322 shared.

[PR #386](https://github.com/getworkloop/coworker-protocol/pull/386) merged as `16637810`.
`to-text` uses `bel/prs` for string construction.

[PR #393](https://github.com/getworkloop/coworker-protocol/pull/393) merged as `c8aa0415`.
`try` keeps the error branch first and shares the binding rules of `bel/eif`.

## Current batch

Use `define-function`, `define-macro` and `function` for definitions and
anonymous functions. The original predicate is available as `bel/function`.
