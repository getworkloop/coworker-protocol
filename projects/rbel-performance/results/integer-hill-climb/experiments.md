# Integer performance experiments

Baseline: `ec8d0bb`, macOS arm64, optimized Nix toolchain. The registered
round trips remain the acceptance cases. The component diagnostic is
`components.rbel.md`; `components.log` contains five initial samples. The
native sample in `sample.txt` was collected at 1 ms intervals over a repeated
999 extraction; it is diagnostic, not a timing comparison.

The 999 component medians are approximately 16.3 ms construction and
125.9 ms extraction. A subsequent component run found `prs` at 8.2 ms,
captured `number` at 58.8 ms, and `int` at 62.9 ms. The extraction performs
both predicate checks. The large negative construction took 2.5–2.7 ms in
the initial samples. Construction/extraction component timings are not
strictly additive with the full round trip.

## Experiment 1: avoid comparing the same unary numerator twice

Hypothesis: `rbel/whole-count` spends most of its time structurally comparing
a number against an equivalent form containing the very same unary numerator.
Check the fixed-size outer number structure and denominator/imaginary parts
separately after the existing unary validation. Expected: at least 2% faster
999 round trips, with no observable changes to malformed, shared, cyclic, or
rebound numeric behavior. Baseline `ec8d0bb`; initial threshold 2% or the
measured paired A/A noise floor, whichever is larger. The normal and compact
number examples and existing runtime tests are the correctness checks.

Five sequential A/A pairs on the registered round trips varied by −2.96% to
+0.76% for 999 (median absolute change 0.76%). Other compute-intensive jobs
were active on the machine. Set the screening threshold to 3% before the
candidate pairs; raw samples are in `aa-pairs.json`.

Screen: five of five pairs improved; 999 median paired improvement 73.5%
(baseline 149–168 ms, candidate 39–44 ms). The 1000 and large round trips
were noisy and showed no consistent change. Focused predicate checks passed
on both builds. Raw pairs: `screen-1.json`. Confirmation and guardrails remain.

Confirmation: ten of ten pairs improved, median 73.3% (141.7 ms to 37.8 ms).
All 15 large-integer native tests passed. However, the five-pair 0-micro
guardrail comparison (`guardrail-1.json`) showed repeatable regressions:
`len-eight-symbols-dynamic` 102 µs to 4.52 ms and the increment cases around
39 µs to 600 µs. Reject this version despite its speedup.

## Experiment 2: retain the original path for short unary counts

Hypothesis: the expanded structural check helps large numerators but makes
small arithmetic substantially slower. Select the original comparison for
short counts and the new check only for a count of at least 48. Expected: a
3% or greater improvement in 999 round trips, and no repeatable regression
over 10% on the previously regressed length and increment cases. Start from
the experiment 1 working tree; compare against `ec8d0bb`.

Screen: the 999 median improved 73.4%, but the same three guardrails still
regressed by roughly 14–44 times (`screen-2.json`). Rejected. The common
cause is that editing `bootstrap-numeric.bel` changed an audited printer
source digest, disabling trusted compiled paths. The first two candidates
were measured with that fail-closed behavior; neither is suitable as-is.

## Experiment 3: reviewed numeric change with trusted source digest

Hypothesis: experiment 1's structural simplification still improves 999
when the audited digest is updated after printer correctness checks, and the
trusted paths restore the guardrails. Retain the same 3% paired threshold and
compare against `ec8d0bb`. Verify printer semantics before updating the
digest, then repeat the registered benchmarks and correctness checks.
Before the digest update, all seven native tests matching `printer` and the
real-number spelling/mutation test passed on the experiment 1 build; see
`printer-tests-1.log`.

Screen: five of five pairs improved on 999, with median paired improvement
82.1% (143.2 ms to 25.6 ms). The 0-micro sweep showed no repeatable
regression above 10%; 1000 and the large negative case were effectively
unchanged. Focused predicate checks passed. Raw pairs: `screen-3.json`.
Ten-pair confirmation and full checks remain.

Confirmation: ten of ten pairs improved, median paired improvement 81.5%;
999 median 144.1 ms to 26.7 ms. Other round trips changed by at most 1.6%
in median paired terms. `confirm-3.json` contains all pairs. All 364 native
tests passed on the digest-updated build (`tests-final.log`). Thirteen
baseline/candidate differential cases covering malformed forms, sharing, and
dynamic rebinding produced identical results (`differential.json`). The
five-pair nano and reader sweeps showed no repeatable regression over 10%;
bootstrap closure calls were 188 ns versus 186 ns, and reader-only paste
medians were 0.496 ms versus 0.491 ms (`nano-3.json`, `reader-3.json`).
All 15 focused large-integer tests also passed under Wasm
(`wasm-focused.log`). The full-suite benchmark remains outstanding.
The AOT-disabled documented-integer test did not finish after 109 seconds
and was stopped; AOT-disabled parity remains unverified. It overlapped the
first full-suite test sample, so that sample is subject to contention.

All five native test runs in the full benchmark passed (median 58.69 s).
The workflow portion initially stalled because the replay expected the old
clear-screen prompt sequence. The driver now accepts both the old sequence
and the current clear-line sequence; a full Dungeon replay completed with
the expected results (`replay-proof.log`). Rerun the benchmark buckets with
the corrected driver; the earlier stalled workflow produced no measurements.
The rerun reached the 2,048-byte text-read case, which took over 30 seconds
on both the base and candidate builds; the candidate completed its first
sample, but the sweep was stopped during the second to continue the integer
work. No full-bucket comparison is claimed.

## Experiment 4: combine unary validation passes

Hypothesis: the three separate cycle, proper-list, and all-`t` checks in
`rbel/whole-count` can be combined in one cycle-aware traversal. This may
reduce the residual validation cost without changing accepted shapes. Compare
with `f10a2a1` using the same 3% screen threshold and micro guardrails. Reject
if cycles, improper tails, non-`t` cells, shared values, or public rebinding
change behavior. Audit printer checks before updating the source digest.

Rejected before updating the digest: on five alternating pairs of untrusted
builds, 999 extraction worsened in every pair, median 21.6 ms to 28.5 ms;
the isolated reference-number check rose from 0.68 ms to 2.28 ms. The
candidate passed focused predicate and printer examples, but cannot clear
the performance screen. See `screen-4-untrusted.json`.

## Experiment 5: compile the combined unary validator

Hypothesis: experiment 4's single traversal was dominated by private Bel VM
call overhead. Compile the same source-defined helper with the existing
guarded bootstrap compiler, preserving its fallback. Compare with the
experiment 3 baseline. Require at least 3% improvement in the registered
999 round trip and no repeatable >10% micro guardrail regressions; verify
proper, improper, non-`t`, cyclic, and rebound behavior before retaining it.

Stopped before screening: the startup-image builder remained CPU-bound for
nearly two minutes, while previous trial builds passed that stage in roughly
20 seconds. A native sample in `build-5-sample.txt` showed it evaluating
bootstrap source; no completed binary or performance result was produced.
This trial is inconclusive and was removed from the candidate stack.

## Independent checkpoint review

An independent Astra review found the retained structural check equivalent
for finite canonical unary values, and requested differential coverage of
malformed outer and real parts, shared suffixes, and rebound numeric helpers.
It recommended measuring the trusted build's parser and printer separately.
The decimal `parsenum` path currently specializes binary input only; a
guarded source-defined decimal path might reduce construction. For printing,
the first numeric rendering attempt has a 128-cell fuel limit, while the
certified retry constructs 1,024 cells. Both are hypotheses to measure with
unchanged registered round trips and live-binding fallback.
