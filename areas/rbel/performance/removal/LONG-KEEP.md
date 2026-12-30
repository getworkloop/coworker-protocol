# Recovery at the evaluator depth boundary

The original fix made large captures eligible for a guarded host call.
The same recursive host copy of `keep` is used by both baseline and planner.
Each survivor leaves a pending `cons`. At sufficient depth the evaluator
returns `bootstrap evaluation depth exceeded`. The library treats a
speculative error as a decline. Public Bel processes one row and tries
the library again on the next suffix.

In the inline case at 2,048 rows on a9534c29, a diagnostic recorded eight
declines, then success at 2,040. At 2,100 rows it took 60 declines. Each
invocation therefore incremented `keep_deferred` only once. That counter
counts successful calls, including suffixes. Keeping different numbers of
rows or using a different callback can move the boundary.

A 16-second standalone 10,000-row diagnostic stopped during the first
call after 475 consecutive errors from 10,000 through 9,526. No result
reached the oracle. This shows expensive recovery. It does not prove that
the separate authorized write failed at that particular call, nor that a
write completed with incorrect data.

## Change

b499baab retains the existing stack, binding, compact-value and predicate
checks. For the canonical host body with more than 1,024 input pairs,
both modes run the same verified operation in batches of at most 1,024.
The evaluator enforces its ordinary 2,048 depth guard on each call.
A cycle-aware check rejects improper inputs. The new spine holds original
element references in order. The callback and its captures remain live.
No partial result escapes on a failed batch. Temporary vectors use linear
space. Arbitrary effectful predicates and other recursive routines remain
on their existing paths.

`keep_batched` counts completed long operations, `keep_rows` their total
input rows and `keep_failed` failed batch plans. A standalone trial with
three full 10,000-row calls requires 3, 30,000 and 0 respectively. These
are process totals, so a multi-operation workload needs its own accounting.

## Measurements

Median warm wall milliseconds from in-process clocks, two warm v1
samples and five warm v2 samples per cell, excluding the first call.
The old 10k probe was stopped at its time bound.

| Rows | v1 baseline | v1 planner | v2 baseline | v2 planner |
| ---: | ---: | ---: | ---: | ---: |
| 2,040 | 25.30 | 14.04 | 14.83 | 14.07 |
| 2,048 | 108.22 | 113.94 | 13.78 | 13.67 |
| 2,049 | — | — | 11.98 | 11.64 |
| 2,100 | 1,283.41 | 610.14 | 13.79 | 13.11 |
| 5,000 | — | — | 30.72 | 33.25 |
| 10,000 | — | — | 63.44 | 61.44 |

At 10k, v2 planner cold / warm max were 67.10 / 83.38 ms. Warm CPU
median was 59.54 ms. Setup to the first marker was 5.76 s and peak RSS
including setup was 328 MB. The separate release CLI receipt median
was 52.50 ms. Load varied between runs. See [raw samples](samples/v2).

The release diagnostic accounted for exactly three complete inputs
in each mode at 2,048, 2,100 and 10,000 rows, with zero failed batches.
All 14 CLI cases and 23 selected native tests passed in both modes.
The tests compare ordered results, edit a result with the input still
live, verify shared element identity across batches and check propagation
of a late callback error. The native filters were `keep_capture_budget`,
`keep_prefix`, `predicate_scan_keeps`, `predicate_scan_replays` and `depth`.

## Reproduce

From the repository root with Python 3 and the Rust toolchain used in
[the original experiment](README.md), run the following. The archive uses the stacked copy of the first fix with the same RBel changes and the CWR layers through #863. The optional
trace patch is only for the finite, proper lists generated here. It
inspects each attempted input and prints the private call's error.
Use separate runs for timing.

```sh
d=areas/rbel/performance/removal
out=$(mktemp -d)
mkdir "$out/v1"
git archive a4fff93d38bbcd8c4c89a3fae90b4c4d97b12fee areas projects coworkers/rbel-bootstrap | tar -x -C "$out/v1"
(cd "$out/v1" && python3 "$OLDPWD/$d/build.py" "$out/old")
python3 "$d/run.py" "$out/old" --timed --sizes 2040 2048 2100 --runs 3 > "$out/v1.jsonl"
(cd "$out/v1" && patch -p1 < "$OLDPWD/$d/samples/v2/trace.patch" && coworkers/rbel-bootstrap/build.sh "$out/probe" --no-pgo)
python3 "$d/run.py" "$out/probe" --modes planner --sizes 2048 2100 --runs 2 --stats > "$out/trace.jsonl"
coworkers/rbel-bootstrap/build.sh "$out/release" --no-pgo
python3 "$d/test_keep.py" "$out/release"
python3 "$d/test_long_keep.py" "$out/release"
python3 "$d/run.py" "$out/release" --sizes 2048 2100 10000 --runs 3 --stats > "$out/selection.jsonl"
python3 "$d/run.py" "$out/release" --sizes 10000 --runs 6 > "$out/release.jsonl"
python3 "$d/build.py" "$out/timed"
python3 "$d/run.py" "$out/timed" --timed --sizes 1024 1025 2000 2040 2048 2049 2100 5000 10000 --runs 6 > "$out/v2.jsonl"
python3 "$d/summarize.py" "$out"/{v1,v2}.jsonl
```
