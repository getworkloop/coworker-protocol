# Keep singleton cost attribution

Runtime baseline 8304ade. The public keep/predicate/control definitions match 90aa446. Build a disposable archive of baseline, apply instrumentation.patch with git apply, then build via direnv exec . ./coworkers/rbel-bootstrap/build.sh /tmp/keep-profile. Run profile.rbel.md five times with --benchmark, saving stdout and stderr together. Run the same fixture with the uninstrumented runtime for controls.

The diagnostic saves existing public continuation identities and measures matching returns. Spans are inclusive. Every sample had zero unmatched spans. Five-sample median within-sample mean times for the accepted singleton were 2.745 ms inside keep, 1.011 ms inside its predicate, 0.349 ms inside recursive keep on nil, and 0.003675 ms inside cons. The put comparator's 0.571 ms is nested in the predicate.

Subtracting the predicate, empty recursion and cons from keep within each sample leaves a median 1.381 ms. Outer entry/bindings and return beyond keep add 0.395 ms. The residual includes argument evaluation, branch/macro machinery, dispatch and guard work, and nested no calls. These probes do not yet split that residual by VM phase.

Uninstrumented controls measured accepted keep at 3.041 ms (3.010–3.074), rejected keep at 2.745 ms, empty keep at 0.701 ms, standalone prepared predicate at 1.314 ms, and keep with an always-true predicate at 0.503 ms. Accepting a row costs about 0.30 ms more than rejecting it while cons itself takes only about 0.004 ms in the diagnostic. This points to evaluating the accepted branch and its calls.

The always-true case's keep span is 0.00645 ms in the instrumented build. The complex predicate case spends milliseconds inside keep. This is consistent with a compiled-region coverage difference. Confirm guard acceptance and fallback events before choosing a VM change.

Instrumentation adds selection and event overhead during evaluation. These measurements identify where time accumulates. Uninstrumented controls establish the actual workflow duration.
