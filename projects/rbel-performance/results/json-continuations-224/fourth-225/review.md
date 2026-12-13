# Fourth M4 run on 7fc9e3b4

The unchanged head from the third run passed the local runner. All three CI checks also passed. **Do not accept this revision.** An additional peer test reproduced a preexisting constructor error on both the comparison revision and this candidate. The local report is unchanged. The expanded tests must pass before another acceptance attempt.

Five A/A groups, five screening groups and ten fresh confirmation groups each used seven pairs for the full response with all original expectations. Locations were swapped for confirmation. The threshold was 2%. The median paired improvement reached 10.28% in screening and 10.50% in confirmation, with all 15 groups positive. Paired confirmation saved 4.733 ms. The schema-free control improved 10.12%, notification 5.56%, one field 5.85%. All 94 supplemental checks agreed on reference native, trial native and Wasm. The exact complete response passed separately in Wasm. The full M4 suite took 86.94 s for correctness and showed no new missed targets.

## Cumulative costs

All 43 repeats used five alternating A/A pairs, five alternating A/B pairs, then ten fresh reversed-location pairs per reference. Below, negative changes mean faster and the references are #224 and frozen #213 in that order.

On 8,000 first-row lookups I measured −24 µs (−1.12%) against #224 and −376 µs (−15.01%) against #213. These runs used the full public call. The frozen single-call precheck was +312.5 ns and the repeat +209 ns. Last-row lookup with a default repeated at +21 ns against #224. Its 8,000-call totals moved +44 µs and −6.64 ms.

The other totals here follow the same reference order. The populated scope caller changed by +8 µs and +52 µs, the isolated miss loop by 0 and −248 µs. Public eight-cell append changed by −12 µs and −368 µs. On 1,000 walks, 16 cells saved 4.98 ms and 4.71 ms, 32 cells saved 10.36 ms and 9.94 ms. Integer round trip at 999 took 851.5 µs in the suite. Generating ten random values changed by −2.13% and −15.88%. Two-list map changed by −0.73% and +5.12%, capture with a branch by −2.16% and −17.80%, and 25-part concatenation by −0.84% and +5.11%. Two-list map and concatenation were slower in all ten pairs against #213 and remain worth tracking. Eight thousand integer sorts added 784 µs (+6.50%) and 280 µs (+2.24%).

The exact public sort by length added 187.5 ns on the #224 micro repeat. For 1,000 calls it saved 27.5 µs (1.99%) and 42.5 µs (3.15%). The second captured closure changed by 0 and −300 µs. The original branch controls at two executable lengths added at most 2.24%. All 65 micro workloads repeated at both lengths. Against #213, append added 208 ns and 229 ns per operation. Length sort added 271 ns and 21 ns.

Retain the aggregate warning for the 8,000-call end-test stress case. It runs the same prepared single test as the 2,000-call nano workload. Against #224 it added 5 ns (+3.38%) or 40 µs overall. Against #213 it added 15 ns (+10.64%) or 120 µs overall. That crosses both limits for the whole loop. Test every actual user of this exhaustion check. The 1,000-call public map with one item changed −0.36% and +4.71%, eight items −0.02% and +6.85% (+1.02 ms in total against #213). Prepared one-item map changed +1.92% and −10.45%, eight items +1.25% and −9.75%. For the same number of eight-item calls, left fold changed −0.91% and −20.00%, right fold +0.43% and −24.84%. Keep these controls and investigate this signal on the next revision.

## Additional correctness cases

Warm a macro twice, change an unrelated pair, call it again, then have another evaluator change the shared primitive association for `join`. Reading the result of `((lit prim join) (lit . held) nil)` should still yield `((lit . held))` when the ordinary call has already resolved the original primitive. Instead ten of fifteen forms produced nil with the optimized template. These failures were identical on def60fb2 and 7fc9e3b4. A distinct expansion trial for while and loop also failed. It was never included in this candidate.

A 90-case comparison across first and later uses found that a cold expansion also skipped lookups for car, id and type. Mixing the templates with unrelated writes and peer edits gave 321 different sets of resolved primitives in 405 comparisons on both revisions. Restoring only join fixed the first probe but left 132 differences in the mixed history. An earlier probe passed an entire foreign evaluator machine to applyf and got overargs in both arms. The mixed test instead performs an equal-valued peer edit on the actual shared operand. Each evaluator runs its own machine. Keep the errors from both probes.

## Repair and separate verification

A second repair invoked the real public compiler on the exact helper shapes used by the verified constructors. It matched all 405 comparisons and all thirteen cache states across two 256-entry fills, including the keys and order of evictions. An initial attempt to apply this diagnostic on #224 missed the surrounding comment in library.rs. The corrected context on #224 gave the same results.

Three new permanent tests cover the lookup sets, actual returned values after shared edits, and rejection of a replaced target before publication. All three failed on clean #224 and 7fc9e3b4. The second repair passed two but failed on an existing substitution for car. The third also checks the live registry, current targets, actual argument shapes and formal lists. It passed all three, the original peer and matrix cases, mixed calls and cache pressure on both bases. See [test outcomes](constructors/results.tsv) and the original [peer](constructors/join225a-main.txt) and [matrix](constructors/join225b-main.txt) observations.

The test under [constructor-mixed225-data.rs.txt](constructors/constructor-mixed225-data.rs.txt) belongs in aot.rs alongside the constructor tests. [constructor-fifo225.rs.txt](constructors/constructor-fifo225.rs.txt) belongs in the tests module in closure_regions.rs. Run the Rust test binary built with startup images and use the filters `constructor_resolution_tests`, `mixed_template_resolutions` and `constructor_template_fifo` in a single test thread. Mixed calls compare the visible resolution history after each step. Cache pressure compares the actual prepared syntax and dispatch targets in eviction order. The earlier two-form probe for while and loop used a separate unmerged experiment.

No results in this directory serve as acceptance for a new commit.
