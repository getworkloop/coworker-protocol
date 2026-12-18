# Integer performance experiments: fourth batch

## Experiment 16: measure guarded append admission

Baseline: the third checkpoint's combined build. The independent checkpoint
review found that the 10-by-99 unary product appends 99 shared ten-cell
prefixes, while the existing general append plan admits at most 13 arguments
and 512 prefix/transition steps. Measure prepared 13-, 14-, and 99-argument
appends, 512/513-cell scans, and the map that builds those prefixes. Inspect
the actual plan bounds and verify which cases enter it. This diagnostic does
not change behavior or substitute for the registered 999 round trip.

The existing native tests `compiled_append_scan_boundaries_count_prefix_cells_and_transitions`
and `compiled_append_copies_prefixes_and_preserves_the_final_tail` directly
inspect the attached plan, its `(0, 13)` arity and the 512/513 step boundary;
they passed in the current full native suite. The prepared timing controls
are pending the review-fix verification, to avoid concurrent benchmark load.

Five same-build pairs measured 13 arguments at 0.062 ms, 14 at 0.097 ms,
99 at 4.52 ms, 512 cells at 0.102 ms, 513 at 0.117 ms, and the prepared
99-item constant map at 8.56 ms (`aa-16.json`). Median absolute paired noise
was 4.6% for append-99 and 1.3% for the map. The dispatcher checks actual
argument count against the attached plan's 13-argument maximum; the tested
512/513 helper boundary independently confirms its scan limit.

## Experiment 17: widen the existing general append plan

Hypothesis: raising the guarded append arity to 128 and scan budget to 2,048
will admit the prepared 99-prefix operation and reduce the registered 999
round trip without adding an integer-specific operation. Five same-build
round-trip pairs showed a maximum absolute 999 change of 5.1%; set a 6%
minimum median paired gain and require four of five improving pairs. Check
all copied cells remain fresh, the final tail retains identity, improper and
cyclic prefixes decline, live rebinding invalidates the plan, and short
append and ordinary workload guardrails do not regress by >10% repeatably.
Baseline: `a7afb23`; raw noise pairs: `aa-roundtrip-17.json`.

Screen: five pairs improved 999 in all five, with medians 17.5 ms to 13.5 ms (about 23%). The prepared 99-prefix append fell from 4.21 ms to 0.151 ms, while the prepared map was unchanged (`screen-controls-17.json`, `screen-17.json`). Ten fresh confirmation pairs improved 999 in all ten: 17.381 ms to 13.257 ms (23.7%, 4.12 ms saved); 1000 was 0.402 to 0.384 ms and the large negative case 0.553 to 0.521 ms (`confirm-17.json`). A greater-than-10% change in the tiny append-eight guardrail was not repeated from the screen; other headline cases passed. The four focused append correctness tests pass (`build-test-17.log`); full native and Wasm checks are pending.

## Experiment 18: rerank the remaining construction costs

On the retained append candidate, measure prepared parsenum, parseint, parsesr and buildnum with five same-build pairs. The append win may change their relative importance; do not assume the pre-append profile still applies. These nested timings overlap and must not be added. Use the result to choose the next general optimization.

Five same-build pairs measured parsenum at 11.62 ms, parsesr at 7.42 ms, parsed at 4.66 ms and parseint at 2.54 ms. These are nested public calls, not additive (`components-18.json`). The prepared `(i* i10 parser-99)` control took only 0.274 ms, despite a separately prepared 99-item `map (con i10)` taking 8.4 ms; these controls do not establish that the latter is the route used inside the public multiplication. Investigate the actual `parsed` and `parsesr` paths before choosing the next candidate.

## Experiment 19: locate the append win within parsing

Compare five alternating pairs of the same prepared components on `a7afb23` and experiment 17. Determine which components improve with wider append admission and whether the 99-prefix append control represents the actual slow path. These diagnostics overlap and cannot be added to estimate the total.

## Experiment 20: isolate the signed-real construction stages

Prepare the exact parsed rational and denominator for `parsesr` on 999, then time its public `r/` and `simplify` calls independently alongside an ordinary `parsed` control. Five same-build pairs on experiment 17 identify which stage warrants further profiling; calls are measured independently rather than summed.

Experiment 17 verification: 369 native tests and all four affected compiled-append tests on Wasm passed (`tests-17.log`, `wasm-17.log`). Five paired 0-nano samples flagged one timing near the clock resolution; ten repeat pairs measured the same median (0.125 µs) in both builds (`nano-17.json`, `nano-repeat-17.json`). Five paired 1-ms-bucket guardrails measured REPL paste 0.498 to 0.500 ms, checked submission 11.506 to 11.426 ms, and checked single 0.311 to 0.305 ms (`repl-17.json`). Full bucket sweep remains incomplete because the existing 2048-byte text-read case exceeded 30 seconds on both baseline and candidate in the previous checkpoint.

Experiment 19: five pairs located the win in parseint, 6.615 to 2.408 ms, and its unary-product control, 4.210 to 0.272 ms. parsenum changed 15.918 to 11.759 ms and parsesr 11.608 to 7.600 ms (`components-19.json`). These nested changes overlap. The standalone 99-item map control does not represent the same evaluator path as i*, though the direct product comparison confirms that the append candidate helps the product.

Experiment 20: prepared `parsed` of 999 measured 4.596 ms; `r/` on the prepared parsed numerator and unit denominator measured 0.168 ms, and `simplify` on its prepared signed result 0.472 ms (`signed-real-20.json`). These are separate public calls with prepared data and are not additive. Profiling remains necessary to explain the rest of parsesr.
