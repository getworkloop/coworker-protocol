# Indexed bounded compiler lookup

The trial at `e08f43b` extends the VM's existing public binding index with first-cell positions and the validated list extent. The compiler consults it only for the current globe, a current index, a symbol key and the original shared 512-cell fuel. A hit within the bound returns the original live binding cell. The existing generated Bel walk handles cold indexes, alternate operands and fuel, and out-of-bound paths. [Frozen source](frozen-source.json) · [Unchanged fallback proof](generated-fallback-proof.json)

## Prepared lookup screen

Five alternating pairs passed all 90 expectations. Both test binaries use the same fixture and check binding-cell identity outside the timer. The primary places the expected binding at the 450th cell and prepares the existing index before timing.

| Case | Baseline median | Candidate median |
|---|---:|---:|
| Warm hit at cell 450 | 10,408.2 ns | 26.7 ns |
| Warm miss in 480 cells | 10,899.6 ns | 19.8 ns |
| Warm first-cell hit | 18.0 ns | 26.7 ns |
| First-cell hit before a malformed row | 17.6 ns | 29.0 ns |
| Cold hit in a 600-cell list | 9,903.9 ns | 9,359.2 ns |

The first-cell diagnostics added 8.6 and 11.4 ns. Both still complete well below 1 ms. These increases remain part of the candidate assessment. The move trace found 30 first-cell hits and 316 hits at positions 129–512 per move among 424 current-globe hits in the cold lowerer. Confirm actual move impact with the uninstrumented workflow. [All input controls and sample ranges](measurements/summary.tsv)

## Focused behavior checks

All five checks passed after separating the malformed lookup fixture from the existing printer stall. The final fixture retains the original malformed and cyclic operands and exercises normal error formatting for those operands from a fresh valid evaluator. The timeouts and marked test output are preserved. The original cyclic-current-globe formatter case is a separate compiler-decline regression. [Focused output](focused-tests-corrected.stdout.txt) · [Baseline stall reproduction](../planner-budget-printer/README.md)

## Original Dungeon screen

The first uninstrumented pair matched all original submissions and rendered outputs with zero provider calls. Bell measured 248 → 250 ms, exit 275 → 274 ms, and adventure load 18.970 → 18.891 s. Startup measured 22 → 189 ms in this pair. Preserve that flag alongside the first-cell control increases. The prepared lookup speedup did not produce an observable move gain in this pair. Measure how often the live cold lowerer can reuse a current index before advancing the candidate. [Raw PTY pair and frozen build metadata](real-screen/)

## Admission during the original moves

A count-only replay on the frozen candidate matched the original source and rendered output and completed with zero provider calls. Each of the 424 current-globe lookups with shared fuel used the index in both moves. The covered lookups showed zero cold, stale, alternate-root, or out-of-bound declines. Another 78 lookups per move used other lists with shared fuel. Calls with other fuel were outside this diagnostic. The existing VM built its ordinary index nine times on bell and ten on exit, outside the measured lowerer calls. The known globe extent was 490 and 491 cells respectively.

Index admission is already complete for the measured group. Compare identical stage instrumentation on baseline and candidate to see whether the cold lowerer itself speeds up and where any savings are offset. [Decision counts and epoch summary](admission/analysis/summary.json) · [Raw matched admission replay](admission/run/diagnostic.json.gz)

## Matched stage comparison

One matched diagnostic pair used identical timing hooks on both revisions. Both runs preserved the exact original source and rendered output across all four phases with zero provider calls. The Bel lowerer stage improved from 7.852 to 3.675 ms on bell and from 7.168 to 3.633 ms on exit. The union of measured region preparation intervals improved from 19.597 to 13.891 ms and from 17.890 to 13.805 ms. Time outside region preparation varied in opposite directions across the two moves. These are diagnostic stage intervals from a single pair. The frozen candidate advances to full document and independently paired warm PTY verification. [Stage comparison](stage-comparison/comparison.tsv)

## Frozen runtime confirmation

Run the optimized binaries serially through `direnv exec .` against merged `2eaf829`. Alternate baseline and candidate order across five samples of the three benchmark documents. All 640 expectations passed. No median newly missed its tier. The first-cell lookup increases in the prepared screen remain. The only document regression above 10% was integer sort at 2.291 → 2.542 µs with ranges that touch at 2.375 µs. One paired run of the full root document with only the sort case set to 10,000 calls passed all 108 expectations and measured that case at 1.916 → 1.808 µs. The original flag did not repeat in this longer diagnostic. [Document samples and range audit](confirmation/independent-audit.json) · [Longer sort diagnostic](confirmation/sort-diagnostic/)

The rebuilt optimized native suite passed 193 tests with zero failures and zero ignored tests. An earlier test executable also passed those tests but listed a diagnostic fixture absent from the frozen commit. Its raw results and executable hash are retained and excluded from confirmation. Nine selected Wasm groups passed from the same frozen source. The measured CLI was built from the verified frozen source throughout. [Clean test manifest](confirmation/confirmation-stages.json) · [Excluded test run](confirmation/excluded-supplied-native/metadata.json)

Run an excluded prime pair and five alternating warm pairs through the real PTY. All 12 executions match the clean control's submitted source and rendered output in all four phases, with zero provider calls. Times are from terminal submission through the next prompt for the two moves.

| Phase | Baseline median (range), ms | Candidate median (range), ms |
| --- | ---: | ---: |
| Startup | 21 (21–22) | 21 (21–22) |
| Load adventure | 18,804 (18,708–18,816) | 18,747 (18,712–18,786) |
| Examine bell | 249 (248–249) | 246 (244–251) |
| Leave crypt | 275 (274–278) | 272 (270–272) |

Warm startup did not repeat the initial 189 ms flag. The bell ranges overlap. Exit improved by 3 ms with disjoint ranges on this machine. Both moves still exceed 20 ms. Retain the compiler lookup improvement for review based on the prepared lookup and matched stage results, with a small end-to-end gain on exit. The prepared lookup benchmark uses the private shared fuel object and the actual indexed call. It stays in the experiment fixtures so the public benchmark suite can continue using its normal entry points. [All warm transcripts](confirmation/real-confirmation/) · [Checksums](confirmation/SHA256.json)
