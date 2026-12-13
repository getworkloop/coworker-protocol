# RBel experiment

Follow an actual one-list callback into its original live future, fold watched predicate and selector calls, reuse lowering in a bounded call group and remove repeated constructor dispatch. Expect 10 percent on the original full response and 3 percent on one field. Check list work, character and lookup controls, peer edits, observation, continuation transfer, rollback and errors.

Baseline `def60fb29ff2bc1619bc176a73989346b754afc2`, candidate `e52e39aa2c734637f024bcf6d2f5cc30ee89b08e`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 9.36% | 11.35% (5/5) | 8.76% (8/10) | 4.1080 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 37.7 |
| Parallel preparation | 100.9 |
| Parallel native and Wasm checks | 50.2 |
| Primary measurements | 56.1 |
| **Total elapsed** | **244.9** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 100.9 |
| Native checks | 24.2 |
| Rust preparation | 85.5 |
| Wasm build | 12.6 |
| Wasm verification | 50.2 |

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.

Do not merge. Primary timing gate failed
