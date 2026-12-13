# One-byte read regression on 8bee610e

Hold the [sixth verification](report.md). The [confirmation pairs](primary/confirm.jsonl)
show 10/10 group wins on full decode, with a 10.8801% gain and 4.9372 ms
saved per operation. All three CI jobs also passed. These do not override
the material change to the public file reader.

## What failed

Run [the original reader](../../../../../areas/rbel/benchmark-read-text-one.rbel.md)
with its normal file and check the exact single character. The M4 Max on
AC measured 1.8580 ms on #224 and 2.2475 ms on the candidate in the
[five-sample suite](suite.txt). The ten alternating pairs confirmed
+31.87% and +543.875 µs. Both [matched path lengths](one-byte/summary.tsv)
also failed. The initial one-character string flag reversed to a 4.75%
gain on ten new pairs. The cumulative first-key lookup added 291.5 ns
and still requires caller review on the next accepted revision.

The [manifest](summary.json) preserves hashes for each input and pair set.
The [one-byte build keys](one-byte/builds.tsv) use the source revision
for acceptance builds and the runtime subtree for isolated builds.
The [raw single-byte pairs](one-byte/pairs.tsv) record seconds per checked
read. Each arm uses five A/A controls, five screening pairs and ten
fresh reversed-location pairs, separately at lengths 8 and 40. Positive
changes in the summary mean slower. Keep the frozen #213 and current #224
comparisons separate.

## Isolating the call

- In read225a the six candidate builds include the earlier d761cf83
  at +5.71% and +5.17% versus the failed 8bee610e at +29.54% and +32.16%.
  Linked returns alone left a material slowdown. Earlier intermediate
  repairs in read225b were slower still.
- The [read trace](read-checks/arc163-current.txt) shows one optional
  argument validation and an interpreted binding test inside the same
  call. The small [symbolic predicate change](read-checks/arc163-optional.txt)
  removed 790 of 15,124 evaluator steps. In read225c that change still
  added 284 and 310 µs. Directly compiling control forms and returning
  through the real caller in read225d left one position at +10.033%.
- A second approach compiles the actual validation of one required
  argument and a quoted default. The first version
  [missed a shared conditional](read-checks/checkread225d-peer.txt)
  when a different evaluator attached an overlapping macro plan. The
  [standalone test](read-checks/arc168-prior.txt) failed with that change,
  passed on [8bee610e](read-checks/arc168-standard.txt), and
  [passed with the live checks](read-checks/arc168-checked.txt).
  The first repair matched 696 observations but still differed in 15
  intermediate [resolution sets](read-checks/checkread225e-events.txt).
  Keep read225e as discovery only.
- The next repair rechecks both control macros and resolves the real
  primitive targets at their selected call sites. The
  [ordered checks](read-checks/checkread225f-events.txt) now require all
  36 comparisons to match. The [public and shared histories](read-checks/checkread225f-peer.txt)
  matched 696 observations with 48 projected validations. The original
  [one-byte and eight-push tests](read-checks/checkread225f-probe.txt)
  still run through the public entry points.
- In read225p, the [smaller combined build](read-checks/arc169-hotcold.txt)
  links verified literal calls, reduces cold constructor work and moves
  directly through protected conditional and function entries. The
  [second build](read-checks/arc169-multiple.txt) links callers and stack
  lookups. The [larger combination](read-checks/arc169-next.txt) includes
  an additional parameter and initializer path. All three kept the read
  under the material thresholds at both lengths and improved over frozen
  #213. The [complete test index](read-checks/checks.tsv) includes rejected
  experiments and compiler diagnostics.

Keep the [Studio comparisons](../discovery/arc166-summary.tsv) separate.
They use standard builds at #224 and the earlier predicate repair. Those
five pairs measure the additional call and constructor changes while the
M4 trials establish whether the actual file reader recovers.

The [expanded tests](read-checks/arc170-peers.txt) also matched 884
observations across 34 helpers. The [current](bindp225/summary.tsv)
and [frozen](frbindp225/summary.tsv) microbenchmark repeats covered all
65 cases at two locations. The smaller build cleared both thresholds
on the public file read. Against #224 it added 87.42 and 114.31 µs,
5.02% and 6.24%. Against #213 it saved 102.67 and 122.90 µs. Keep the
larger call and stack change separate for the next clean comparison.
