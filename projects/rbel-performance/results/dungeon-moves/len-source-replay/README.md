# Original-source len replay

Status: confirmation complete; retained for review and merge. Frozen runtime commit `a145b23000fc7f023033c29725100b76c4f0539f` is based on merged main `dca1e8a`. The executable control from `18d5eb1` has identical runtime source to that main. Binary digests are in validation-metadata.json.

The production change is two membership additions in library.rs. They let the existing guarded VM group replay the already Bel-parsed, unchanged PG definition of len and its existing private dependencies. There is no Rust length algorithm, generated len native plan, replacement Bel definition, or protected source change. Eleven focused semantic checks pass. Tests cover exact source/body, public zero identity and aliases, nonzero freshness, transitive helper guards, dynamic/lexical shadowing, source mutation, improper-input error payloads, queue mutation and repaired cyclic spines.

## Initial paired screen

Five alternating samples use the exact official len-eight-symbols-dynamic case: prepared eight-symbol input, original lock/err bindings, ten timed calls per sample, and canonical numeric result 8. Every expectation passed. Median baseline 56.879150 ms; candidate 8.155933 ms, 85.660944% faster. The 1 ms target is still missed. The raw samples, exact fixture and runners are retained alongside summaries.

Three alternating controls all passed: empty 0.412295 → 0.137595 ms; 32-item plain 229.889058 → 31.882479 ms; 32-item dynamic 234.734817 → 31.966563 ms. No samples were discarded.

## Fixture corrections

Initial failed logs are intentionally retained. Returning error handlers resume an improper len computation and loop in the baseline too; error-parity probes now use nonlocal handlers, while the primary keeps its original returning handler. The original scheduler fixture incorrectly treated private fu as a public binding; its corrected runtime-form fixture uses the actual public len descriptor and queued worker. These are fixture corrections, not weakened workloads or production fixes.

## Native, Wasm and document confirmation

The frozen source passed all 188 native tests in 769.06 seconds. Wasm passed 11 len tests, 29 closure-region tests, 5 canonical macro tests, the computed-operator regression, 2 static tests, the unchanged shape/image regression, language examples and call/syntax errors. Full raw logs and stage timings are retained. No test/build overlapped benchmark measurements.

All 62 official document cases passed on both binaries in five alternating paired sweeps (620 expected results). The len median repeated at 56.921721 → 8.121975 ms (85.73% faster). Pure withs was 18.150273 → 18.209460 ms (+0.33%); withs writes was 20.132212 → 20.308808 ms (+0.88%). The complete raw outputs, all five samples, ranges and summaries are in document-confirmation/.

One case flagged above 10% with overlapping ranges: bel-list-traversal-8 was 0.004611 → 0.005903 ms (+28.02%). The protocol's one extra paired diagnostic preserved the full root document, changing only that case's scratch batching from 3 to 10000. Both binaries passed all 52 expectations and measured 4.888 → 4.540 µs (-7.12%). The original flag did not repeat in this authorized pair; the original five and extra result remain separately preserved. No additional selected reruns were taken. Smaller median increases include integer sort +9.83%, integer formatting +9.44% and tokenization +7.31%; the full summary records every case, not just gains.

Both document and real runners execute through direnv exec from the trusted checkout, then use the frozen workload archive and explicit binaries. Invocation/cwd/tool/environment metadata is preserved. Direnv logs include failed reload-helper chmod attempts followed by successful cached-dev-shell loading; runners continued in the recorded Nix environment. Initial local screens used explicit frozen binaries directly; their builds used direnv. These distinct invocations are not relabeled.

## Real workflow confirmation and decision

An excluded prime plus five alternating measured real Dungeon pairs all completed, with zero provider calls and byte-identical phase submissions/rendered output. The parent independently audited every pair. All samples, ranges, raw JSON and full transcripts are retained in real-confirmation/, real-summary.json and real-parity.json.

| Phase | Baseline median | Candidate median | Change |
|---|---:|---:|---:|
| Startup | 22 ms | 22 ms | 0.00% |
| Prepared adventure load | 26134 ms | 19209 ms | -26.50% |
| Examine bell | 255 ms | 255 ms | 0.00% |
| Leave crypt | 330 ms | 285 ms | -13.64% |

Retain the two-entry source-replay change: the primary gain repeats, semantic checks pass, and no regression above 10% repeated under the prescribed guardrail protocol. Merge this milestone before further production work. The 1 ms len target and both 20 ms end-to-end move targets remain unmet. Next, isolate the private increment/composition costs before selecting another optimization. Absolute scratch paths in runners record original provenance and require adaptation for reuse.
