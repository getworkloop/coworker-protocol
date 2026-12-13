# Caller-visible result construction on 6f8373a

Reject this revision. The original Bel dispatcher calls `cons`
to push a successful library result. Its fast path constructed
the pair directly. The private constructor uses a right reduction.
A second evaluator can replace the reduction's conditional for a
particular revision without replacing the installed closure.
The direct helper observed that change. The returned result from
the compiled dispatcher still missed it.

Compare the same warmed `(no nil)` call with only the dispatcher
plan removed, including the original public globe and machine.
For each row, run before and after a real write. In the rows marked
`skip=true` the first call was omitted deliberately. The two
differences both return `t` where Bel returned `nil`. A subsequent
write recovered the original result in the current-revision test.

```text
BOX reduce None skip=false ordinary=("t", "t") compiled=("t", "t")
BOX reduce Some(0) skip=false ordinary=("nil", "t") compiled=("t", "t")
BOX reduce Some(1) skip=true ordinary=("skipped", "nil") compiled=("skipped", "t")
BOX reduce Some(1) skip=false ordinary=("t", "t") compiled=("t", "t")
BOX append None skip=false ordinary=("t", "t") compiled=("t", "t")
BOX append Some(0) skip=false ordinary=("t", "t") compiled=("t", "t")
BOX append Some(1) skip=true ordinary=("skipped", "t") compiled=("skipped", "t")
BOX append Some(1) skip=false ordinary=("t", "t") compiled=("t", "t")
BOX some None skip=false ordinary=("t", "t") compiled=("t", "t")
BOX some Some(0) skip=false ordinary=("t", "t") compiled=("t", "t")
BOX some Some(1) skip=true ordinary=("skipped", "t") compiled=("skipped", "t")
BOX some Some(1) skip=false ordinary=("t", "t") compiled=("t", "t")
```

A fallback must occur before entering the library. Replaying an
effect after the call returns would be observable. The new test
compares all twelve histories and verifies the fast result and
the identity of the active dispatcher before the comparison.

## Performance evidence

[The M4 Max run](report.md) completed on AC. The noise-adjusted
floor was 8.67%, screening won 5/5 and confirmation won 10/10.
With schema, medians were 100.250 and 89.344 ms, with a paired
saving of 10.288 ms (9.76%). Plain improved by 10.30%. Notification
added 0.26%. The [complete suite](suite.txt) took 89.54 seconds for
correctness. All three repository CI jobs passed on this head.

Against #222 the last-row lookup added 83.5 ns (11.86%) in the
document repeat. Replaying 8,000 last-row lookups added 48 µs
(+1.93%). The same number of first-row lookups added 4 µs (+0.20%).
Against frozen #213 the first-row result added 146 ns (19.03%)
on repeat, after a 166.5 ns (22.20%) signal in precheck. The
corresponding 8,000 first-row calls saved 388 µs (15.25%). The
last-row replay also saved 388 µs (13.45%). Retain both the
[current](callers/base222/repeat-totals.json) and
[frozen](callers/base213/repeat-totals.json) comparisons.

The [constructor histories](constructor-checks.tsv) compare the
rejected broad guard (`hot-latest`) and tested owner-specific guard
(`hot-narrow`) with the previous ordinary reference. The broad
version changed 66 writer and 34 optional results. The selected
version preserved all 1,296 results. Compared with the same build
with the corresponding fast entry held, it also matched every exit
inventory. Against the historical inventory the sole change was
the private reduce site, exposed on 647 writer and 645 optional cases.
The 18 unaffected cases retained the optimized path.

Across 34 repeated callers per baseline, no case crossed both
thresholds. All 48 extra expressions passed in the three-way
comparisons. The complete checked Wasm response also passed.
