# Compiled append scan limit

Status: native and Wasm validation passed. All five paired document sweeps passed. Real workflow confirmation passed.

The candidate raises the scan fuel for the existing compiled Bel append loop from 12 to 512. The same loop, final-tail semantics, and 13-argument ceiling apply. Three focused native tests pass. The 513-cell direct plan still declines; the full call can enter on the shorter prefix after the reference evaluator takes a step.

Five alternating paired samples through direnv passed all 80 expected results. Append of a prepared 31-cell prefix improved from 78.658 to 2.313 µs. The 512-cell case improved from 1.993208 to 0.041208 ms. See summary.tsv for all medians and ranges, and samples.json for individual observations. The increment and eight-item len cases changed by about 1–4%.

The initial real workflow pair reproduced every submitted source and rendered output with zero provider calls. Bell was 266 → 269 ms and exit was 281 → 289 ms in this single pair. Startup observed 19 → 22 ms and adventure load 19.098 → 19.326 s. This does not establish a speedup or repeatable regression. Full document and workflow confirmation will use the frozen source and check the new 512-cell benchmark.

All 190 native tests passed in 766.07 seconds. Selected Wasm tests passed for append (3), length (11), closure regions (29), canonical macros (5), computed operator (1), static expansion (2), startup image (1), language examples (1), and errors (1). The excluded full-root preflight passed all 55 cases. Snapshot metadata records the tested source and workload identities.

All 65 document cases passed on both binaries in five alternating pairs through direnv (650 expectations). The parent verified that each sweep has the exact frozen case IDs in document order. The official 512-cell append improved from 1.996070 to 0.036125 ms (98.19%). No document case had a median slowdown above 10%. The official increment-seven, increment-thirty-one and eight-item len medians changed by -0.04%, -5.87%, and +1.48%, respectively. The original single-run startup flag remains in the record pending the five real pairs.

## Five warm real Dungeon pairs

An excluded prime and all five measured pairs matched each of the four phases exactly. Every run completed and reported zero provider calls. The recorded driver adaptation changes only working directory, explicit binary selection, and provenance metadata relative to the checked-in reproducer. It preserves the workload and PTY timing boundaries. Independent output and sample audit is in parent-real-parity.json.

| Phase | Baseline median (range) | Candidate median (range) |
|---|---:|---:|
| Startup | 23 ms (21–23) | 23 ms (22–23) |
| Adventure load | 19,272 ms (19,126–19,294) | 19,260 ms (19,088–19,325) |
| Examine bell | 254 ms (250–272) | 262 ms (251–273) |
| Leave crypt | 284 ms (281–297) | 286 ms (284–304) |

The initial startup flag did not repeat. The move ranges overlap and both median changes are within 4%. Keep the append improvement for its independently repeated gain. Both Dungeon moves remain above the 20 ms target.
