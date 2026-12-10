# Integer performance experiments: second batch

Baseline: `9354bc6`, including the first reviewed checkpoint. The existing
three round trips remain the acceptance cases. The first checkpoint's full
benchmark suite is running separately; collect timing pairs only once other
benchmark work on the machine has finished.

## Experiment 6: locate decimal construction cost

Measure `parsenum`, `parseint`, `parsesr`, and `buildnum` on prepared inputs
using `parser-components.rbel.md`. The round trip for 999 was about 26.7 ms
after the first checkpoint; earlier component runs put its construction at
about 16 ms. This is a diagnostic experiment rather than a code candidate.
Use the findings to choose a general guarded change while preserving Bel's
numeric shape, sharing, live bindings, and fallback behavior.

One exploratory run, while other CPU-intensive work was active, measured
`parsenum` 19.2 ms, `parseint` 13.0 ms, `parsesr` 14.3 ms, and `buildnum`
1.7 ms. These are not clean comparison samples; repeat after the full suite.
The indication is that unary construction inside `parseint` dominates. Its
existing use of `i*` and `append` can leave a shared base tail, so any
replacement must preserve identity as well as value.

## Deferred: guarded unary multiplication

Planned hypothesis: for bounded proper unary inputs, the existing Bel `i*`
can use the general unary-product helper instead of building an intermediate
mapped list. Preserve the reference's final shared left operand as the tail,
and decline for unsupported shapes, cycles, rebound helpers, and larger
inputs. Require a 3% paired improvement in 999, no repeatable >10% guardrail
regressions, and parity for value, sharing, and fallback before retention.
Start from the checkpoint baseline after the component measurement.

Deferred before prototyping: routing the specific public `i*` function to a
replacement through the host dispatcher is a function-specific shortcut, for
which the performance policy requires a host-boundary decision. Look for a
general VM improvement or an existing Bel path first.

One general VM hypothesis is that callbacks with an unused rest parameter
cannot currently enter a compiled public region because the argument-spine
copy would otherwise be observable. A bounded proof that the parameter is not
referenced, paired with the known callback arity, may safely admit more than
just numeric code. This needs evidence that callback admission is actually
on the hot path before implementing it, plus tests for arity, effects,
sharing, rebinding, and decline behavior.

## Experiment 7: admit a constant rest callback for single-list map

The five-pair A/A run (`aa-components-2.json`) measured the eight-item map
using `(con 'x)` at a median 0.502 ms versus 0.026 ms for an equivalent
one-argument callback. The callback is an ordinary closure with a rest
parameter, and the current region compiler always declines rest parameters
because their argument spine is observable. For a single-list map and an
atomic body that refers to a different symbol, the rest spine cannot be
observed. Try a one-argument equivalent through the existing guarded region
compiler. Preserve the captured value's identity and decline all other cases.
Require at least 3% on 999 and no repeatable >10% guardrail regressions;
compare against `9354bc6` with five alternating pairs and measure the direct
map case. A/A median absolute variation for the direct rest callback was 2.2%.

Screen: the direct map case improved in all five pairs (0.488 ms to 0.018 ms,
96.2% median paired improvement). The 999 round trip improved in all pairs
by a median 5.6% (25.7 ms to 24.2 ms). `bel-set-generalized-place` regressed
in four pairs, median 270 µs to 304 µs. Predeclare ten fresh alternating
confirmation pairs on the complete 0-micro document: retain only if 999
improves by at least 3% in median with eight improving pairs and the flagged
guardrail does not repeat a >10% regression with at least eight slower pairs.
Raw screen: `screen-components-7.json` and `screen-7.json`.

Confirmation: 999 improved 6.0% in all ten pairs, but the flagged
`bel-set-generalized-place` case regressed 21.1% in all ten; fraction
addition also regressed 11.4% in all ten. Reject this version. Raw data:
`confirm-7.json`.

## Experiment 8: limit constant-callback admission to longer maps

Hypothesis: the additional proof and descriptor work costs more than it saves
for short maps. Require at least eight input cells before trying this guarded
single-list map optimization. Compare with the checkpoint baseline, using a
3% threshold and five pairs, and repeat the two flagged guardrails. Keep only
if correctness passes and those cases no longer repeat a >10% regression.

Screen: the focused identity and fallback test passed, and 999 improved 5.3%
in all five pairs. However, generalized-place assignment regressed 12.5%,
fraction addition 10.6%, and captured-list assignment 21.7%, all in five of
five pairs. Reject this version (`screen-8.json`). The length guard did not
remove the wider cost.

## Experiment 9: use the existing wide printer budget directly

Hypothesis: the certified printer spends unnecessary time first trying a
128-cell budget on 999 and then allocating a 1,024-cell budget by appending
eight lists. Let its existing guarded numeric formatter try the existing
1,024-cell printer budget directly for top-level numeric literals, with the
unchanged fallback for all declines. This is a Bel formatter change, not a
new host number operation. Preserve mutable sharing, malformed/cyclic input,
and rebound-printer behavior. Require a 3% paired improvement in 999 and no
repeatable >10% regressions on the 0-micro guardrails. Test formatter parity
before updating the audited source digest.

Before updating the digest, the numeric formatter matched the public printer
for 0, 1, 127, 128, 129, 999, and 1,024, and declined 1,025. Eight native
printer tests also passed (`build-test-9.log`). The digest was then updated
for a trusted build and benchmark screen.

Screen: 999 improved in all five pairs, median paired gain 33.3% (26.9 ms to
17.9 ms). The other two registered cases changed by less than 5%, and no
0-micro case showed a repeatable regression over 10% (`screen-9.json`).
Confirm with ten fresh alternating pairs and rerun the targeted correctness
and wider guardrails before retaining.

Confirmation: 999 improved in all ten pairs, median 25.43 ms to 17.81 ms,
or 30.0% median paired improvement. The other integer cases were within 5%
in median paired terms, and no 0-micro workload repeated a >10% regression
in eight or more pairs (`confirm-9.json`). Trusted-build correctness checks
and the nano and reader guardrails are next.

Additional printer-specific guardrails uncovered repeatable regressions that
the tier sweep did not include: `prs` for 42 rose from 26.2 µs to 40.2 µs,
and negative and fractional cases rose by 66–75% (`printer-guard-9.json`).
Reject the unconditional wide-budget version despite its 999 improvement.

## Experiment 10: inspect public cycle-check admission

An exploratory run under build load put the 38-character public
`rbel/integer/finite-spine` call at 2.1 ms; the equivalent prepared private
`rbel/finite-spine` call took 1.3 µs. The same exploratory run measured the
string predicate, native compact validation and copy below 10 µs each. The
two cycle-check definitions have the same body apart from the recursive
name. Inspect the general public region compiler's admission and fallback for
this shape. A general compiler change must preserve live rebinding, mutation,
cycles, malformed inputs and error behavior; do not introduce a host shortcut
for this particular function. Compare against the retained experiment 9
candidate after its checks finish.

The public closure region declined this function in a direct admission probe
(`build-test-10.log`); a second probe is separating dependency discovery from
region generation.

The second probe found its closure has an empty lexical environment and
dependency discovery succeeds, but `make_region` declines
(`build-test-10b.log`). No compiler change was made. Follow up by identifying
the declined syntax in the general planner; the public function must remain
rebindable and cycle behavior must remain unchanged.

Independent Astra review identified a likely general planner limitation:
the `let` arm builds its body as a nested owner, so a tail-recursive call
under `let` is neither recognized as self-recursion nor admitted as a closed
callee. Compare direct tail recursion, recursion under `let`, and a
nonrecursive control before changing that planner. The review also noted
that the public and private cycle-check diagnostics use different timing
entry points, so their ratio includes harness overhead; a future change must
improve the public call and registered round trip, not just the private case.
