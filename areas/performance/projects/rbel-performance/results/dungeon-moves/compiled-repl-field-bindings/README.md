# Compiled private REPL field binding

The corrected change was verified on merged #91. All five Dungeon pairs improved on both moves. The 256-example checked submission fell from 24.158 to 13.295 ms. [Corrected comparison, raw replays and tradeoffs](corrected-on-91/report.md)

### Original standalone comparison on #90

The official 256-example checked submission fell from 24.685 to 13.005 ms in five alternating pairs on merged #90 (`3234b19bb0a7ddf651c0def386fa06aa36d054b0`). The candidate passed the original example checks. The single checked submission fell from 0.581 to 0.330 ms, and reader-only paste took 0.712 → 0.679 ms. [Official submission samples](submission/summary.json)

The prepared checked-example runner fell from 87.831 to 46.852 µs. The finish helper fell from 33.662 to 11.949 µs. The separate instrumentation counted 776 direct bindings in the 256-example submission, including 256 two-field and 516 three-field bindings. The baseline observer saw these calls under a current compiler dependency check after the REPL source loaded. [Prepared components](prepared/summary.json) · [Runtime admissions](admission-summary.json)

The compiler certifies the current ordinary field-binding macro, its helper closures, and the protected bootstrap macros and registry. The VM lowers a list of distinct field names with a bound lexical initializer when the current scope and compiler dependencies still match. It reads the fields in order and binds the original input under the authored hidden name before evaluating the original body. Unsupported shapes use the original macro. Focused tests cover input identity, missing values, lexical shadowing, malformed inputs, and a changed builder in a restored image.

All 12 provider-free Dungeon replay transcripts matched the frozen source and rendered output. Measurements started at the original terminal submission and ended at the next prompt.

| Phase | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Examine bell | 126 ms | 123 ms | 3 ms |
| Leave crypt | 137 ms | 135 ms | 3 ms |
| Load adventure | 10.808 s | 10.611 s | 93 ms |
| Direct-binary initial prompt | 20 ms | 19 ms | 0 ms |

Bell saved 2, 0, 12, 5 and 3 ms. Exit saved 1, 1, 6, 3 and 3 ms. The separate counter recorded 6,614 load, 148 bell and 119 exit bindings. The moves remain above 20 ms and the checked batch remains above 1 ms. [Exact moves](moves/paired-savings.json) · [Timed executable identities](executables.sha256)

All 255 native tests and all 27 focused WASI tests in each ahead-of-time compilation mode passed. [Native suite](native-full.log) · [WASI enabled](wasi-focused.log) · [WASI disabled](wasi-focused-disabled.log)

Five wider pairs passed 830 benchmark expectations with no new target misses. The checked batch improved 24.198 → 13.479 ms in this separate cohort. The larger rejoin batch moved −3.5%, while the original batch moved +4.2%. In the final eight-item append repeat, the original, 10,000-call and 100,000-call batches moved +5.0%, +1.1% and +3.6%. The prefix append and fraction-add flags also cleared. The longer prefix append was +5.7% and the longer fraction addition was +0.2%. [Wider samples](wider-summary.json) · [Rejoin rechecks](rejoin-recheck.json) · [Append rechecks](append-eight-final.json) · [Prefix and fraction rechecks](recheck-0-micro.json)

The official cached Nix launcher reached the same prompt in 0.906 → 0.913 s. The five warm pairs met the 1 s target in both arms. [Launcher samples](launcher/startup-samples.json)
