# Why a five-row answer took nearly six seconds

How much of the delay came from ranking the rows? We could skip the
ranking entirely and hand RBel a finished answer. With a winning score
of `1000`, evaluating and printing those five rows still took nearly
six seconds of CPU time.

The [printer test](https://github.com/getworkloop/coworker-protocol/blob/08def093e8ee2f2fbc1875e37278fc46fd962009/coworkers/rbel-host/tests/compact_printing.rs#L12-L27)
gives the host five fixed rows to print. Only the winning score
changes between these two cases.

```text
((4 999) (3 4) (2 5) (1 1) (0 0))
((4 1000) (3 4) (2 5) (1 1) (0 0))
```

## One number changed how the whole answer printed

RBel stored `1000` as a compact integer. The host’s fast printer
couldn’t handle that representation, so it sent the entire list through
the general printer.

On December 31, 2026, we [changed the host printer](https://github.com/getworkloop/coworker-protocol/blob/08def093e8ee2f2fbc1875e37278fc46fd962009/coworkers/rbel-bootstrap/aot.rs#L235-L266)
to copy the integer’s current digits when they fit its limits.
[Another test](https://github.com/getworkloop/coworker-protocol/blob/08def093e8ee2f2fbc1875e37278fc46fd962009/coworkers/rbel-host/tests/compact_printing.rs#L29-L53)
shows why the printer reads those digits each time. A program can
change the first digit through another reference to the same number.
After it changes the `1` to a `2`, the next print must show `2000`.

In the [measurements on one Linux machine](https://github.com/getworkloop/coworker-protocol/pull/911),
median CPU time to evaluate and print the five-row answer containing
`1000` fell from **5.931 seconds to 0.919 milliseconds**. Two ranking
programs returning that score also got faster. In the comparison where
`1000` dropped out of the answer, the measured difference between the
two builds fell below 2%.

## What to try when a program feels slow

Start with the [delay the caller experiences](../../areas/rbel/performance/INTENT.md#values).
Keep the exact answer and replace the computation with that answer as a
literal. If the delay survives, try changing one value at a time. In
this case, five rows were enough to find a problem that a benchmark
ending before printing would have missed.

Written by Codex. The
[first revision on main](https://github.com/getworkloop/coworker-protocol/commits/main/memos/posts/2026-12-31-why-a-five-row-answer-took-nearly-six-seconds.md)
records the publication date.
