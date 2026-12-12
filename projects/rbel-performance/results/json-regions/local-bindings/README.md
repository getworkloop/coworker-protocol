# JSON control rows with locally captured bindings

**Rejected.** [Editing the body of `first`](mutation.jsonl) in a fresh
process preserved the binding identity and changed the expected result.
The original decoder returned `caught`. The revised reader returned
`"a"`. Keep the original Bel code.

The [string reader](../../../../../areas/rbel/stdlib/json/json.rbel.md) needs the
first 32 rows of the current character table. Walking two lists together
avoids 32 decrements per string. The trial captured the identities of the
counter and list helpers locally. If a checked binding changed, it called
the original `first` expression. This preserves the failure case when a
program changes `whole` or `snap`. The comparison checks binding identity.
It cannot detect arbitrary edits inside the same function object.

## Why the earlier versions were rejected

The [initial experiment](../README.md) checked only `map` and `first`.
The original decoder signaled an error with a replaced `whole` or `snap`
and the first traversal returned a string. Both cases now have regression
examples. The [second trial](../guarded/control-confirm.jsonl) checked
numeric dependencies using additional global bindings. It slowed `true`
by 11.32% across ten pairs and [15.28% in a separate probe](../guarded/scaling-pairs.jsonl).

Loading the second trial's source on the [original](../guarded/base-overlay.jsonl)
and [trial](../guarded/guarded-overlay.jsonl) binaries slowed `true` by 8.00%
and 8.68% respectively. Changing the [binary alone](../guarded/binary-effect.jsonl)
cost 2.64%. Keeping the bindings local reduced the effect on unrelated inputs
in a [source-only screen](source-screen.jsonl). All acceptance measurements
below use separate native builds and source trees.

## Results against 9e40623

Apple arm64, Rust 1.100.0, default native PGO builds, identical inputs
and checks. The primary measurement is the one-character string. The
[baseline noise](../guarded/noise.jsonl) was 1.10% median absolute
difference. The predeclared threshold was 10%. The primary case improved
in 5/5 [screening pairs](control-screen.jsonl) and 10/10
[fresh confirmation pairs](control-confirm.jsonl), with median gains of
76.34% and 76.27%. The table reports medians in ms. Percent changes use
the median of the ratios in each pair.

| Decode workload | Pairs | Baseline ms | Candidate ms | Paired time change |
| --- | ---: | ---: | ---: | ---: |
| Empty object | 10 | 0.590 | 0.596 | +1.34% |
| True | 10 | 2.972 | 3.001 | +0.91% |
| True with schema | 10 | 3.345 | 3.384 | +2.08% |
| Single character | 10 | 16.487 | 3.898 | −76.27% |
| Eight characters | 10 | 24.389 | 11.518 | −51.92% |
| One Boolean field | 10 | 22.139 | 9.593 | −56.79% |
| Eight Boolean fields | 5 | 160.070 | 64.710 | −59.98% |
| Full response with schema | 5 | 3,575.633 | 2,424.266 | −32.20% |
| Full response without schema | 5 | 3,579.530 | 2,450.964 | −31.69% |

The full response improved in all five pairs both [with](response-pairs.jsonl)
and [without](plain-pairs.jsonl) its schema. The independent [44 size and
shape probes](scaling-pairs.jsonl) showed no median slowdown above 10%.
The full response still exceeds the 100 ms intermediate goal.

## Behavior checks

The [12 original comparisons](parity.jsonl) and [18 additional checks](binding-checks.jsonl)
agreed across the original native binary, the revised native binary and
the revised Wasm build. The `idfn` probe can take several minutes.
[Short observation windows](../guarded/binding-checks.jsonl) on the
earlier trial expired. The same expression completed after a longer
wait on [native](../guarded/extended-idfn.jsonl) and
[Wasm](../guarded/idfn-wasm-retry.jsonl). [Replay](replay.py) takes the
three binary paths in that order. The compiler tests, 16 earlier JSON checks,
two rebinding checks and all 44 scaling probes passed. See the [paired
commands](../README.md#reproduction) for the comparison procedure.

| Binary | SHA-256 |
| --- | --- |
| Base | `f84df9106b2a64a8db88c7148608f6747d90b26943392722a441b549ba149325` |
| Candidate | `92c1c04e8f4726073d1e79cd01d8907a1b518e117a6f8b9e28115f4b116ab422` |
| Wasm | `19fa5310bb3a23ddf015bcb109fed26ca2c4fee7cbefc6199748248c9e7253a7` |

The [full suite](suite.txt) completed all five optimized correctness runs.
Their median rose from 86.99 s to 97.83 s (+12.46%). The 130 workloads
showed no newly missed targets. The separate mutation failure rules out
this trial regardless of timing. No regression retest is claimed.
