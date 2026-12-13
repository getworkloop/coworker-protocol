# Fifth M4 run on d761cf83

The PR head passed the local runner and all three CI checks. **Withhold it.** A separate experiment transferred the actual application function and public validators between two evaluators. Replacing the conditional expander at the same revision exposed an older difference in branch selection on both def60fb2 and d761cf83. The original run and all its readings are retained here.

## Full response

The M4 Max on AC used five groups of seven A/A pairs, five screening groups and ten fresh groups with the executable locations swapped. At 0.57% calibrated noise the 2% minimum applied. Screening won 5/5 with a 10.29% gain. Confirmation won 10/10 with a 10.60% gain. The two warm medians were 45.414 and 40.532 ms. The median of the paired savings was 4.769 ms. Keep these measurements separate from clean merged main.

The schema-free control gained 12.15%, notification 6.10% and one field 2.48%. The full correctness pass took 87.98 seconds. The suite had 116 targets met and no new misses. The exact full response passed in Wasm. All 94 additional checks agreed across reference native, candidate native and Wasm, and 261 targeted Rust checks passed.

## Costs on other workloads

The repeats compare def60fb2 and frozen 31fdaf43 separately with the candidate. The 43 longer workloads each ran five A/A, five A/B and ten fresh reversed pairs. None crossed both material thresholds. At both original location lengths all 65 micro cases and three branch callers were below the combined thresholds on both references.

| Repeated work | Change from #224 | Change from #213 |
| --- | ---: | ---: |
| Catch and throw | −1.18% | +3.06% |
| First row by identity | −0.74% | −15.60% |
| End test, 8,000 calls | +64 µs | +108 µs |
| Public map, one item | −1.86% | +2.89% |
| Public map, eight items | −2.57% | +4.26% |
| Prepared map, eight items | −1.07% | −10.39% |
| Two input lists | −2.69% | +1.53% |
| Left fold, eight items | −3.72% | −22.13% |
| Right fold, eight items | −0.27% | −25.83% |

The catch and first-row rechecks added 41 and 250 ns per operation against #224 and #213 respectively. The end test added 8 ns per operation against #224 and 13.5 ns against #213. The table includes the accumulated end-test costs to help compare them with the 1,000-call public map and fold results. The replay of 32-item list traversal was 90.74% faster than #224.

## Live binding behavior

After unrelated pair mutations, a second evaluator can receive the original closure and install a new expander for `if`. The original public method of binding variables had already expanded the affected condition. The optimized route could instead take the new branch. The first check found five divergences in twelve comparisons. A second check transferred `all`, `some`, `map` and `okparms`. Running the real predicate and map initializer fixed six of eight failing forms. The remaining two were the omitted and supplied optional argument to `drain`. Executing actual parameter validation with the bound variable as the result resolved those differences.

Replaying the initializer in the full evaluator was too expensive. In [M4 isolation](binds225/summary.tsv), the repair alone, the repaired traversal and the larger compiler trial each regressed both numeric pattern matching and captured pushes in every reversed pair at both path lengths. With the repaired traversal, eight pushes added 3.230 and 3.264 ms. Numeric pattern matching added 0.691 and 0.695 ms. Keep those results as failed exploration. The same initial repair on the Studio retained only 2.58% of full improvement over #224, with five wins. The standard Studio executable has separate samples.

The stack-depth check also found that a near-limit public call could leave a different conditional on the shared map procedure. Test the original path and compiler together after every change, including the real caller with pending futures and the peer’s returned value.

## Diagnosis and follow-up checks

[Live comparisons](live-bindings/checks.tsv) record the input commits, patch digests, archived outputs and any missing filters. A Studio arm is reconstructed from clean #224 and the patches in its row. M4 comparisons use the recorded local commit. These experiments were untimed.

- The two original Studio failures are in [arc135](live-bindings/arc135-marked.txt) and [arc140](live-bindings/arc140-before.txt). The third arc135 build failed before its checks ran. The first optional-parameter draft on the M4 also failed to build. The next draft handled the unmatched pattern explicitly.
- The [focused candidate](live-bindings/binding225c-candidate.txt) passed 263 checks. Further testing on the same revision exposed the [deep stack difference](live-bindings/binding225d-peer.txt). At 508 and 512 caller frames, preparing an ordinary atomic call can fall back to Bel and warm the original conditional in the shared map function. The peer then returns nil. With an inappropriately shallow private context it returned the alternate expansion. Leave room for binding and splice frames and return to ordinary evaluation above 448 frames.
- The first extra depth test on the repaired code incorrectly predicted the literal representation in an outstanding future. The separate 84-history comparison passed. The corrected extra test compares with the actual ordinary result, checks the real call path and repeats the displaced helper invocation. Its [eight checks](live-bindings/binding225h-deep.txt) passed. One other filter was absent from that run. [The next run](live-bindings/binding225i-audit.txt) included it and matched the old and new compilers across 48 histories and later accesses.
- The raw [preparation trace](live-bindings/binding225d-cost.txt) counted 23,685 of 31,962 warm VM steps in the extra binding expressions for eight pushes. Even the parallel initializer with no additional restored public sites affected evaluator-local programs. Preserve the actual initializer callback for each name and verify both the name and quoted expression identities. Its temporary concatenation is private. Verify the actual callbacks, original, displaced and optional calls, malformed operands, registry mutations, pending revisions and evictions.
- [Two-path M4 comparisons](bindj225/summary.tsv) for the compiled binding condition showed that visiting only the selected static controls reduced the regression on eight pushes to 12.34% and 11.19%, still over the limits. Linking additional public calls at this stage produced 13.31% and 13.25%. The first A/A run on the ordinary call version showed large dispersion on many siblings. Keep the whole run including both observations of the push cost, +26.43% and +29.40%.
- [Additional isolation](bindk225/summary.tsv) checked the caller context once, then retained the authenticated closures but checked their current plans at use. Alone each version still exceeded the limit at one location. With the linked compiler the same workload added 127.27 and 130.67 µs, or 8.63% and 8.94%. Check shorter captures as well. [Storage tests](live-bindings/arc149-storage.txt) cover aliases to the root and interior, weak references, malformed shapes and restoration of earlier immediate targets. [Deep histories](live-bindings/arc149-depth.txt) also passed.

These exploratory results do not certify a later commit. All retained candidates must repeat the complete reference run, validation of caller impact against both baselines and CI.

## Location check with exclusive storage

The [M4 repeats](bindl225/summary.tsv) used the same five A/A, five A/B and ten fresh reversed pairs at each of the two locations for all 65 workloads. All three builds were below the combined regression limits. On the traversal and binding build (`standard`), eight captured pushes added 50.62 and 48.54 µs per operation (+3.41% and +3.28%). The 32-cell traversal saved 89.73% and 89.54%. Integer addition added 355 ns in the shorter location. Dungeon multiline narration added 2.50 µs (+9.22%) in the longer one. Keep the corresponding callers and both locations in verification. The `retained` arm removes shared initializer setup. The `linked` arm adds the independent cross-function compiler changes. Keep their samples distinct.

On the [Studio](../discovery/arc150-summary.tsv), preserving the private wrappers improved eight pushes by another 5.63% over the preceding revision. The same difference moved full decode by −0.24% paired gain. Against clean #224 the traversal and binding build improved full decode 11.25% in five of five pairs, one field 4.70% and 32-cell traversal 90.99%. The Studio was used for discovery only. The additional test of cyclic and malformed inputs affects test builds alone.
