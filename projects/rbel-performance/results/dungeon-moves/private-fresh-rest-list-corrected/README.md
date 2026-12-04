# Fresh private rest lists on the corrected macro baseline

The reproducible parent is merged #87, `318d38b551ac93a750bdda0ef26e931bff54ce6a`. Both timed arms used its runtime code, built from `af8d0b6` plus the shared macro-protection overlay. The final native and Wasm suites also include the shared regression test. The candidate also compiles the private `(append args nil)` constructor when both the constructor and its live append have protected source. The returned list has fresh pairs in argument order and preserves each element’s identity. The build manifest pins both release executables, the source patches, and the native and Wasm test inputs. The complete shared change and its regression test are recorded in PR #87. The earlier standalone trial measured a different runtime based on #84. [Build manifest](builds.json) · [Shared macro protection (#87)](https://github.com/getworkloop/coworker-protocol/pull/87) · [Standalone Trial K on #84](../private-fresh-rest-list/README.md)

## Prepared calls and real moves

Five alternating prepared runs measured 493 → 134 ns for two arguments (72.8% faster) and 605 → 170 ns for three. The control functions return the arguments supplied by the existing rest binder. Their medians changed from 161 to 163 ns and from 200 to 199 ns. Each timing starts after resolving the callable and preparing its operands. [Prepared samples](prepared.json) · [Input document](../private-fresh-rest-list/prepared-list.rbel.md)

| Original PTY phase | Baseline median | Candidate median | Median paired saving | Warm pairs |
| --- | ---: | ---: | ---: | --- |
| Examine bell | 146 ms | 143 ms | 2 ms | 4 faster, 1 slower |
| Leave crypt | 161 ms | 156 ms | 5 ms | 4 faster, 1 tied |
| Load prepared adventure | 13.157 s | 12.809 s | 405 ms | 5 faster |
| Direct executable to first prompt | 19 ms | 19 ms | 0 ms | 2 faster, 2 slower, 1 tied |

The move timer starts at the original PTY submission and stops at the next prompt. Both binaries ran one excluded prime and five warm paired replays, alternating order. Bell paired savings were −1, 2, 7, 1 and 6 ms. Exit savings were 8, 5, 3, 0 and 9 ms. Durations were recorded to the nearest millisecond. Both moves remain above the 20 ms objective. Repository launcher startup has a separate 1 s target. [Workflow boundaries](../../../../../areas/rbel/benchmark-workflows.md)

All 12 runs completed with the same four phase names, original submissions and rendered outputs as the frozen reference. The provider-free fixture sets its provider field to zero. The compact record includes each run’s file digest, binary arm, sequence, and common transcript digest. The reference contains the full transcript once. [Paired runs and parity](replays.json) · [Frozen reference](../merged-main-4a4f8b3/warm-runs/run-0.json)

## Correctness

A restored image can expose the constructor or append source through public aliases. In the original candidate, editing an exposed source cell left the old compiled result active in four witness configurations. The corrected candidate requires protected source before it attaches the constructor optimization. The native suite passed all 248 tests. Each focused run passed five fresh-rest, seven ordinary-or, and nine conjunction tests on both native and WASI, with AOT enabled and disabled. [Original witness failure](tests/original-k-alias-failure.log) · [Full native suite](tests/native-full.log) · [Native enabled](tests/native-focused.log) · [Native disabled](tests/native-focused-disabled.log) · [WASI enabled](tests/wasi-focused.log) · [WASI disabled](tests/wasi-focused-disabled.log)

## Other workloads

The wider sweep checked 83 benchmark IDs in each of five alternating pairs (830 expectations) with no new target misses. Fresh CLI startup measured 15.027 → 15.168 ms against its 20 ms target. The bootstrap closure control measured 225 → 222 ns. Example paste measured 727 → 755 µs, within its 1 ms target. The full 256-example checked submission was slower in all five pairs, 24.440 → 25.787 ms (+5.5%), and exceeded its 1 ms target in both arms. [All five samples per ID and arm](workloads.json)

The sole wider timing flag was literal destructuring, 3.263 → 4.100 µs (+25.7%). Five further alternating process pairs ran the unchanged 10-call example and a 20,000-call copy of the same expression (490 expectations). At 10 calls, median time changed from 3.233 to 3.208 µs (−0.8%), with a median paired saving of 25 ns. At 20,000 calls, the median changed from 3.240 to 3.273 µs (+1.0%), with a median paired increase of 20 ns. The original regression above 10% did not repeat at either size. [Recheck measurements](workload-recheck.json)

For reproduction, build the release arms with the project’s optimized bootstrap build script and the sources recorded in the manifest. Use the standalone packet’s prepared input, replay wrapper and document sweep. The prepared screen takes `--fixture prepared-list.rbel.md`; run the PTY driver from the repository root so it reads the frozen Dungeon input. [Prepared screen](../private-fresh-rest-list/screen.py) · [Paired replay driver](../private-fresh-rest-list/paired-replay-short-shutdown.py) · [Document sweep](../private-fresh-rest-list/paired-documents-follow-on.py)
