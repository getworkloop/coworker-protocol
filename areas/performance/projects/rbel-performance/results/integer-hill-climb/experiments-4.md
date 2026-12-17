# Integer performance experiments: fifth batch

Baseline: `10b6f9f`, including the append improvement in PR #157. The registered three integer round trips remain the acceptance cases.

## Experiment 21: inspect parser splitting and assembly

Measure prepared `split` with the actual sign and decimal predicates, `rev`, `charint`, and `i+` alongside `parsed` of 999. These stages are nested or separately prepared and cannot be added to derive elapsed time. Five same-build pairs may identify a general next bottleneck; do not change parsing semantics.

Five same-build pairs measured decimal split 1.875 ms and sign split 1.912 ms, reverse 0.021 ms, charint 0.640 ms, i+ on the prepared 999-sized value 0.771 ms, and parsed 4.721 ms (`stages-21-repeat.json`). An initial cohort overlapped the independent review and is retained only as a diagnostic (`stages-21.json`). The independent checkpoint review also identified general public-region admission of nonsymbol operators as a candidate, with optional-argument recursion as a separate obstacle.

## Experiment 22: test the cost of split predicate construction

Compare the existing split against a separately named, idiomatic short-circuit control on fixed inputs. This is a diagnostic, not a replacement: it may differ when globals are rebound or callbacks have effects. Check normal output before comparing, then profile general closure application if the cost is meaningful.

On five same-build pairs, ordinary results agreed for no match, first match and middle match. The direct-control medians were 0.710, 0.182 and 0.539 ms versus 1.819, 0.492 and 1.455 ms for the original (`split-22.json`). This isolates significant predicate-construction overhead, but does not prove equivalence under rebinding, callback effects or non-list inputs. Do not replace split based on this control.

## Experiment 23: compare closure factory call shapes

Measure a fixed-arity immediate factory call, the same call through a local binding and a direct fixed-arity control. Five same-build pairs determine relative cost but do not alone establish planner admission. Inspect the public planner and prove the admission path before any general change.

Five same-build pairs gave immediate factory application 23.4 µs, named intermediate 79.7 µs, and the direct return control 0.9 µs (`closure-factory-23.json`). These are separate public calls with different work; timing alone does not prove compiler admission. A direct admission probe is running.

A direct `pure_public_closure` admission probe rejected the factory, both factory callers and `split`, while admitting the simple return control (`probe-23.log`). The probe was diagnostic only and has been removed from the source.

## Experiment 24: compare fixed and optional tail recursion

The independent review found that optional accumulator parameters may prevent the planner from admitting recursive calls. Compare otherwise equivalent fixed and optional walks over the same prepared 16-cell list in five same-build pairs; then inspect admission before designing any change. The walks are diagnostic controls, not the 999 scorecard.

Five same-build pairs found the fixed 16-cell walk at 0.011 ms and the optional walk at 1.792 ms (`optional-recursion-24.json`). The owned-function path in `public-regions.bel` requires symbol-only fixed parameters for the self-recursive target; this is a planner limitation, though timing alone is not an admission proof.

## Experiment 25: combine direct predicate and fixed-arity controls

Compare separately named fixed-arity and optional-arity split controls on the same three-character inputs and checked results, alongside the real split. This bounds the possible improvement if both general planner limitations can be addressed; it is not a semantics-preserving replacement or a candidate implementation.

Five same-build pairs measured original / optional-control / fixed-control medians of 1.901 / 0.699 / 0.371 ms for no match, 0.512 / 0.173 / 0.111 ms for first match, and 1.374 / 0.524 / 0.334 ms for a middle match (`split-25.json`). All checked values agreed. These controls alter call construction and parameter shape and do not establish semantic equivalence for rebinding or effects. No optimization was retained in experiments 21–25.

## Experiment 26: bind simple trailing optional arguments on the existing interpreter path

The checkpoint review identified that the verified `applylit`/`applyclo` binder declines simple optional parameters, including the public `split` accumulator. Extend that existing general binder only for proper lists of ordinary symbol parameters followed by exactly one `(o name)` with implicit nil default; retain the existing fallback for every other form. Compare against PR #157 and require at least 6% median paired 999 gain with four of five wins, then ten fresh confirmation pairs and normal guardrails. Verify omitted and supplied optional values, binding-cell and value identity, lexical shadowing, required/more arguments, dotted and malformed inputs, explicit defaults, typed patterns, dynamic bindings, and machine-state fallback.

Five same-build 999 pairs varied by at most 4.87%, so the predeclared 6% threshold remains above observed noise (`aa-26.json`). The focused test confirms that both real split and the registered 999 round trip use the new binder, and checks argument identity and decline cases (`build-test-26.log`). In five screening pairs, 999 improved in all five, median 13.023 to 11.628 ms (10.4% median paired gain). A small launch-cons guardrail was flagged for repeat. In ten fresh confirmation pairs, 999 improved in all ten, median 13.297 to 11.815 ms (13.5% median paired gain); 1000 and the large negative case remained below 1 ms, and the flagged guardrail did not repeat a >10% regression (`screen-26.json`, `confirm-26.json`). Full native, Wasm and wider guardrail checks are pending.

Separately, a single long-read invocation took 52.63 seconds wall time on the PR #156 baseline, with a timed portion of 26.27 seconds; one invocation on PR #157 took 4.36 seconds wall time, with a timed portion of 2.06 seconds (`longread-check.log`, `longread-candidate.log`). These are unpaired diagnostics; the complete five-pair sweep remains outstanding.

Experiment 26 correctness: all 370 native tests passed; the affected test also passed on Wasm (`tests-26.log`, `wasm-26.log`). The checked `optional-binding-checks.rbel.md` examples passed on the candidate, including an effectful explicit default, supplied-value identity and split-tail identity. Broader workload comparisons are running.

Five paired nano samples showed no median paired regression over 10%. REPL paste measured 0.505 to 0.497 ms; checked submission 11.048 to 11.363 ms; checked single 0.308 to 0.299 ms (`nano-26.json`, `repl-26.json`). Retain the binder as commit `56bcce0`; the complete benchmark sweep remains unconfirmed.

## Experiment 27: bind supplied trailing optional values with explicit defaults

Many ordinary public functions, including `digit`, have a final optional symbol with an explicit default. When that argument is supplied, the reference binder never evaluates the default. Extend experiment 26 to accept the three-element optional form only when its argument is present; decline on absence so the reference interpreter evaluates the default. Preserve argument, environment and effect behavior. Compare against commit `56bcce0`; set a 2% minimum 999 median paired gain, increasing it to the measured A/A noise floor before screening, and require four of five improving pairs. Test effectful defaults, omitted values, invalid patterns, argument identity and the ordinary fallback.

Five alternating long-read pairs subsequently confirmed the PR #157 result: baseline median 26.053 seconds, candidate 2.088 seconds, a 92.0% median paired improvement, with all five pairs improving (`longread-pairs-17.json`, `longread-pairs-17.log`). This confirms that case, not the remaining benchmark buckets or complete sweep.
