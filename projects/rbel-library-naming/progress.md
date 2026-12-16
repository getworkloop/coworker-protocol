# RBel vocabulary progress

[Default vocabulary](default-vocabulary.md) · [Global inventory](global-inventory.md)

[PR #355](https://github.com/getworkloop/coworker-protocol/pull/355) merged as `2b3686f3`. That inventory had 343 unqualified globals. The proposed target of 91 is an estimate.

## Current batch

Cycle 1 on `rbel-vocab-01-drop-reverse` uses base `cac82de9`. Data-first
`drop` and `reverse` are implemented. Application calls have migrated.
Keep `rev` and `cddr` available until the follow-up namespace cleanup.
[PR #364](https://github.com/getworkloop/coworker-protocol/pull/364) is open.
Review found three remaining Echo and history examples, a stale argument-order
note and a missed optimization for `bel/rev`. Updated those and added tests
for qualified shadowing, callbacks, invalid counts and shared tails.

The first build matched all 921 inventory names (344 unqualified) and passed
113 benchmarks, 18 call-group tests, 295 binding checks, 62 library cases,
stream tests, 19 compiler tests and 90 performance-tool tests. The first full run passed 892 of 896 tests.
Three JSON optimizer checks and the reload ownership test failed. The
scanner now calls `bel/rev` directly and the ownership test includes the two
new definitions. At `973553e3` both reviewers cleared the fixes and all 896 tests passed.
After integrating main, the compiler hashes were regenerated and two new
local prompt calls migrated. Verify the new head before squash merge.
The full suite, benchmarks and reference checks run in tmux
`rbel-vocab-364-main` with logs under `/tmp/voc01/main`. Check the PR for
the latest independent review and CI results.

## Next

Review membership and predicate callers. Preserve matching tails where callers consume them. Continue with the remaining operations in the proposal.
