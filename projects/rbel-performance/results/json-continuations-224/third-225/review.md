# Keep the first measurement of 7fc9e3b4

The [report](report.md) failed the M4 primary screen. In the [A/A control](primary/noise.jsonl),
the five three-pair groups showed apparent changes of 9.14%, 0.45%, 13.93%,
0.49% and 10.58%. Two host indexing processes were each using most of a
CPU core during screening. Power remained on AC, and the host reported no
thermal warnings. A snapshot of the background load cannot establish the
cause of the variation.

The floor of 18.29% exceeded the 11.52% gain recorded in the
[screening pairs](primary/screen.jsonl). There were four wins in five.
Confirmation and the suite did not run. Keep the failed report.
The 255 targeted tests passed, including all new shared-source cases.
Native and Wasm validation completed. The frozen first-row lookup
[recheck](precheck_frozen/0/pairs.jsonl) added 208 ns. All 65 cases at
both matched lengths cleared the material policy against both references
in [separate ten-pair replays](micro-locations). The 32-element traversal
improved 89.62% and 89.69% against #224.

Keep the revision fixed for one new comparison. Take seven fresh
alternating process pairs per primary group, preserving each warmup and
timed call. Require the larger of 2% or twice variation from five A/A
groups. Require four wins out of five screening groups and eight out of
ten fresh swapped confirmation groups. Start from the optimized builds,
passing the failed run for early checks. Repeat the whole suite, caller
reviews and location controls before certification.
