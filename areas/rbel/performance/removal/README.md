# Inline filter scaling

See [the 10,000-row follow-up](LONG-KEEP.md) for the second depth boundary and the shared library fix.

The smallest reproducer here is ordinary RBel over a quoted list of triples.
Each triple contains two symbols and a 36-character string. The first row
is the target. No imports or external state are needed.

```lisp
(define-function trial (items target)
  (filter items (function (x) (not (= x target)))))
```

## Results

In-process warm wall medians in milliseconds on Apple Silicon, Rust 1.100.0
with -O and no PGO. The old columns use three warm calls per cell and
the fixed columns use seven. Each cell excludes the first call.

| Rows | Old baseline | Old planner | Fixed baseline | Fixed planner |
| ---: | ---: | ---: | ---: | ---: |
| 10 | 0.26 | 0.26 | 0.26 | 0.56 |
| 100 | 0.86 | 12.03 | 0.90 | 1.31 |
| 500 | 4.60 | 467.01 | 2.20 | 2.29 |
| 1,000 | 4.07 | 24,723.21 | 4.45 | 5.98 |
| 2,000 | — | — | 12.22 | 10.54 |

At 1,000 rows, planner cold / warm max went from 22,487 / 26,644 ms
to 6.64 / 8.90 ms. Warm median CPU went from 17,078 to 5.55 ms.
Peak process RSS was 61.1 / 58.1 MB including setup. The fixed run spent
767 ms reaching the first marker. Median empty interval across fixed
sizes and modes was 0.039 ms, included in results. Machine load varied
substantially. Short differences between modes are noisy. One uninstrumented
control even delivered several markers together. The in-process and parent
wall times agreed to within 4 ms on each slow 1,000-row inline sample.

The release selection run counted four successful deferred keeps in four
calls, versus zero in baseline. In-process capture budget hits fell from
1,001 declines to one deferral per call. The original posting CSV separately
had eight 1,000-row intervals from 18.33 to 24.84 s. Those time Python
receipt of stderr markers, including marker formatting, with validation
outside. The wider writes harness measures consecutive phase boundaries
and includes launch in setup. Neither is a direct measure of RBel alone.

With five warm calls each, fixed planner medians for a distinct equal
target, a tail match and a miss were 5.50, 7.02 and 5.22 ms. The separate
all? traversal still cost 61.51 ms (baseline 1,138 ms). This change is
specific to the generic keep path. It does not establish end-to-end write
latency or improve every callback operation.

Raw observations are in [samples](samples). Run
`python3 areas/rbel/performance/removal/summarize.py areas/rbel/performance/removal/samples/*.jsonl`.
The original macOS profile and auxiliary runs remain local. The native test filter `keep` matches
unrelated names as well. The focused CLI regression checks exact successful
plan counts and public fallback separately.

## What changed

The original planner treated the callback's entire environment as evidence
against compilation. The 512-pair compact-value check in
`planner::decline_keep_capture` also sees the surrounding list even though
the predicate reads only its target. On exhaustion, `fast_library` declined
before testing purity. Public `bel/keep` then retried on every suffix,
retaining a pending cons for each survivor. Moving the same predicate into
a factory captures only the target and avoids the problem.

At commit `0a4973a4`, `planner::defer_keep_scan` uses the same budget to
choose check order. After stack, binding and purity checks succeed, the
full cycle-aware compact scan runs on the original arguments before
callback substitution. Effects, unsupported callbacks, compact candidates
and failed execution still fall back. The implementation never trims a
closure or caches a successful assumption about mutable pairs.

## Evidence

At 1,000 rows, the old planner recorded 1,001 capture declines per call.
A scalar list also took 25.28 s (16.88 s CPU) with zero character guard
budget exits. Single structural comparison of distinct equal triples took
0.69 ms and a shallow spine copy 0.31 ms. Narrowing the closure alone took
7.68 ms. Even a constant true predicate took 24.76 s versus 85 ms for
constant false (two warm receipt samples on the original indexed-write CLI).
In a separate in-process sweep, retaining all rows cost 263 ms CPU at 500
and 1,145 ms at 550. Discarding all cost 231 and 338 ms respectively.
This is consistent with stack-sensitive fallback near the 512-frame
region guard. The experiment does not isolate the exact stack cutoff
or establish an asymptotic law. A two-second macOS sample of the old
1,000-row inline call showed evaluator dispatch, scope lookup, argument
preparation and value drops among the busiest frames.

## Reproduce

Run from the repository root with Python 3 and the repository Rust toolchain.
The commands below use a separate directory for the parent of the fix.
Both modes use the same optimized executable without PGO. The first call
is cold. All later calls are warm.

```sh
d=areas/rbel/performance/removal
out=$(mktemp -d)
mkdir "$out/base"
git archive b0f29c68a11d22e489e7067c78b5659f8b9bc902 areas projects coworkers/rbel-bootstrap | tar -x -C "$out/base"
(cd "$out/base" && coworkers/rbel-bootstrap/build.sh "$out/original" --no-pgo)
coworkers/rbel-bootstrap/build.sh "$out/fixed" --no-pgo
python3 "$d/test_keep.py" "$out/fixed"
python3 "$d/run.py" "$out/original" --sizes 100 1000 > "$out/original.jsonl"
python3 "$d/run.py" "$out/fixed" --runs 8 > "$out/fixed.jsonl"
python3 "$d/run.py" "$out/fixed" --sizes 1000 --stats > "$out/selection.jsonl"
python3 "$d/run.py" "$out/fixed" --sizes 1000 --runs 6 --cases narrow scalar single single-distinct copy identity distinct tail missing true false walk > "$out/factors.jsonl"
# Optional in-process clocks and counters for both revisions
(cd "$out/base" && python3 "$OLDPWD/$d/build.py" "$out/timed")
python3 "$d/run.py" "$out/timed" --timed --sizes 10 100 250 500 1000 > "$out/before.jsonl"
python3 "$d/run.py" "$out/timed" --timed --sizes 1000 --cases narrow scalar single copy >> "$out/before.jsonl"
python3 "$d/run.py" "$out/timed" --timed --sizes 1000 --cases single-distinct walk false > "$out/extra.jsonl"
python3 "$d/run.py" "$out/timed" --timed --sizes 500 510 520 550 --cases true false --runs 3 --modes planner > "$out/retain.jsonl"
python3 "$d/run.py" "$out/original" --sizes 1000 --cases false true --runs 3 --modes planner > "$out/trivial.jsonl"
python3 "$d/build.py" "$out/timed-fixed"
python3 "$d/run.py" "$out/timed-fixed" --timed --runs 8 > "$out/timed-fixed.jsonl"
python3 "$d/run.py" "$out/timed-fixed" --timed --sizes 1000 --runs 6 --cases narrow scalar single copy identity distinct tail missing true false walk > "$out/timed-factors.jsonl"
python3 "$d/summarize.py" "$out"/*.jsonl
```

A fresh process loads each mode, size and case. Setup includes startup,
parsing, constructing data and the oracle. Empty markers measure timing
overhead separately. Each interval includes assignment and the next marker
call. Result comparison, loop control and final output are outside.
The release CLI uses unbuffered parent receipt times. For a cross-check,
build.py instruments a temporary source copy at the stderr marker, recording
monotonic time and process CPU (clock at 1 MHz on macOS), capture budget
hits and character lookup budget exits. The parent also records whole-process
CPU seconds and peak RSS (bytes on macOS), including startup. Parent scheduling
can distort short receipt intervals. Use --stats separately for selection.

The default dataset shares the target with the first element. Distinct
asserts structural equality and different pair identity. Narrow moves only
the callback construction into a one-argument factory. Walk uses all? with
an always-true predicate, copy uses append with nil, and single compares
only the first element. Single-distinct uses a separately allocated target.
True retains every row and false discards every row.
