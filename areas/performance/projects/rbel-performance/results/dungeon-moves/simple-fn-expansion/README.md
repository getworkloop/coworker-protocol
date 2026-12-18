# Guarded simple private fn expansion

The frozen `f990ddc` runtime extends merged `2eaf829`. Its optional plan admits simple inputs to the original pattern-aware private `fn` transformer. The compiler verifies the original callable and related helpers, and the plan checks the existing canonical private `if` snapshot. A bounded Bel scan accepts symbol parameter lists, including dotted rest parameters. It returns fresh expansion cells sharing the original parameter and body objects. Unsupported inputs and changed dependencies return to the original transformer. [Attachment proof and six focused checks](ATTACHMENT-PROOF.md)

## Prepared component screen

Five alternating pairs passed all 130 expectations. The direct one-symbol transformer moved from 0.789 µs (0.779–0.808) to 0.227 µs (0.222–0.303), a 71.2% reduction. The wrapped two-symbol case moved from 1.077 to 0.343 µs. The wrapped destructuring control measured 41.008 and 40.455 µs, with broad overlapping ranges. [Raw paired screen](screen/summary.tsv)

Two unchanged controls flagged increases above 10% in the original screen. They used 100 calls and measured 0.317 → 0.353 µs direct and 0.433 → 0.479 µs wrapped. In one separate pair of the full 13-case document, only their scratch call counts increased to 10,000. Direct measured 0.308 → 0.337 µs (+9.42%) and wrapped 0.424 → 0.426 µs (+0.47%). The existing helper's generated code is byte-identical across variants. The direct control still shows a smaller increase in that follow-up. [Longer batch](control-diagnostic/summary.tsv) · [Generated helper comparison](generator-control-audit.json)

## Original Dungeon screen

The single native PTY pair matched exact submissions and rendered output in all four phases and completed with zero provider calls. Startup was 18 → 24 ms, adventure load 18.901 → 16.538 s, bell 250 → 228 ms and exit 276 → 249 ms. These are initial observations. The startup flag and apparent gains require independent five-pair confirmation. [Raw real pair](real-screen/)

## Frozen verification

All 194 native tests passed in 699.02 seconds. The nine selected Wasm groups passed, including the six new expansion checks, 29 closure region checks, and the language and error tests. [Correctness logs](confirmation/)

Five alternating runs of all 64 official document workloads passed all 640 expectations. Every previously met latency target stayed met. The largest median increase was 5.53% for integer comparison, from 0.001500 to 0.001583 ms. The 256-example checked submission improved from 26.525 to 22.060 ms. Native cold startup measured 12.374 and 12.502 ms. [All document samples](confirmation/document-confirmation/)

Five alternating real PTY pairs followed an excluded priming pair. All twelve runs completed with zero provider calls and matched the original submissions and rendered output in every phase. The direct native binary supplies the startup interval.

| Phase | Baseline median and range (ms) | Candidate median and range (ms) |
|---|---:|---:|
| Startup | 22 (21–22) | 21 (21–22) |
| Adventure load | 18,807 (18,748–18,905) | 16,542 (16,498–16,778) |
| Examine the bell | 248 (248–250) | 226 (225–231) |
| Leave the crypt | 275 (274–277) | 251 (249–258) |

The initial startup flag did not repeat. The five-pair bell and exit medians improved 8.9% and 8.7%, with disjoint ranges. Both moves remain above 20 ms. The measured component gain and full guardrails support retaining this change for review. [Raw paired PTY runs](confirmation/real-confirmation/) · [Independent audit](confirmation/independent-audit.json)
