# Compiled append scan limit

Status: initial screen passed. Full confirmation pending.

The candidate raises the scan fuel for the existing compiled Bel append loop from 12 to 512. The same loop, final-tail semantics, and 13-argument ceiling apply. Three focused native tests pass. The 513-cell direct plan still declines; the full call can enter on the shorter prefix after the reference evaluator takes a step.

Five alternating paired samples through direnv passed all 80 expected results. Append of a prepared 31-cell prefix improved from 78.658 to 2.313 µs. The 512-cell case improved from 1.993208 to 0.041208 ms. See summary.tsv for all medians and ranges, and samples.json for individual observations. The increment and eight-item len cases changed by about 1–4%.

The initial real workflow pair reproduced every submitted source and rendered output with zero provider calls. Bell was 266 → 269 ms and exit was 281 → 289 ms in this single pair. Startup observed 19 → 22 ms and adventure load 19.098 → 19.326 s. This does not establish a speedup or repeatable regression. Full document and workflow confirmation will use the frozen source and check the new 512-cell benchmark.
