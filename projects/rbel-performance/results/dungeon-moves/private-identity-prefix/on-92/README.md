# Bounded identity prefix comparison on merged #92

The measured release sources were merged main `26604ca` and candidate `7d79880`. The original terminal fixture sends identical provider-free submissions, then measures to the next prompt. Each cohort excluded one prime per release and measured five alternating warm pairs. The second cohort reversed the initial measured order. All 24 transcripts matched the frozen source and rendered output. [Commit and tree IDs](refs.txt) · [Release hashes](binaries.sha256)

| Workload | First cohort, baseline → candidate | Median paired saving | Second cohort, baseline → candidate | Median paired saving |
| --- | ---: | ---: | ---: | ---: |
| Examine bell | 118 → 117 ms | 1 ms | 119 → 113 ms | 4 ms |
| Leave crypt | 130 → 128 ms | 2 ms | 133 → 125 ms | 8 ms |
| Adventure load | 10.590 → 10.556 s | 316 ms | 10.672 → 10.089 s | 578 ms |
| Direct initial prompt | 22 → 22 ms | 0 ms | 21 → 22 ms | −1 ms |

Across the ten measured pairs, bell and exit each improved in eight. Median paired savings were **3.5 ms on bell and 4.5 ms on exit**. Load improved in nine pairs with a 510 ms median paired saving. The first cohort had three faster pairs on each move, and the second had five. [First pairs](moves/paired-savings.json) · [Independent repeat](moves-repeat/paired-savings.json)

The prepared two-cell mismatch fell from 2,477 to 85 ns and a full match from 3,469 to 105 ns. The separate observer admitted 1,551 calls on bell and 1,627 on exit. The checked default and custom comparator paths still use ordinary evaluation. The prepared custom comparator slowed from 3,831 to 3,920 ns in all five pairs. [Prepared samples](prepared/summary.json) · [Admission evidence](admission-summary.json)

All 262 native tests passed, along with 34 focused Wasm tests in each compiler mode. The wider suite passed 830 expectations and increased from 71 to 73 of 83 targets met. No workload introduced a new target miss. Two controls were slower in all five wider pairs. The captured three-argument rest call went from 220 to 225 ns (+2.27%), and cold CLI startup went from 14.720 to 15.334 ms (+4.17%). The checked batch measured 13.463 to 13.684 ms. Cached launcher startup was 0.907 to 0.919 s at the median, with a high candidate sample of 1.039 s and matching prompts. [Wider samples](wider-summary.json) · [Native](native-full.log) · [Wasm on](wasi-focused.log) · [Wasm off](wasi-focused-disabled.log) · [Launcher](launcher/startup-summary.json)
