# Compile the bounded private `reduce` right fold

The candidate compiles a plain Bel right fold for canonical private `reduce` with the actual `join` primitive. The bounded helper accepts proper lists up to four cells and preserves the final item by identity. A reusable optional AOT condition verifies the canonical private `if` descriptor and transformer registry during compiler attachment. The existing dependency epoch invalidates a plan when its proved inputs change. Other callbacks, larger inputs, malformed spines, and unproved bindings use the original VM path. [Compiler patch](candidate.patch) · [Attachment proof](ATTACHMENT.md)

## Component screen

Three alternating pairs used the original prepared component fixture against merged `2eaf829`. All 72 expectations passed. The two-cell primary cleared the 10% trial gate. The separate arbitrary-callback control rose from 13.166 to 13.875 µs in this one-call proof. Other controls stayed within 3.3%, and `map` improved. [All sample ranges](screen-summary.tsv) · [Frozen build and sample metadata](final-metadata.json)

| Prepared case | Baseline median (range), ns | Candidate median (range), ns |
| --- | ---: | ---: |
| `reduce` with `join`, two items | 975 (974–984) | 464 (457–569) |
| `reduce` with `join`, three items | 1,435 (1,434–1,479) | 599 (597–751) |
| `map` with `car`, two pairs | 5,509 (5,489–5,581) | 4,639 (4,615–5,299) |

The optimized native build passed all five focused tests, including interpreter parity and identity through the four-cell boundary, fallback behavior, callback order and once-only errors, and live binding or registry changes. The original fixture failed to compile because `unwrap_err` required `Debug` on the success type. The replacement asserts the same error using `.err().expect(...)`. The original failure and repaired build are retained. [Focused output](focused-tests.log) · [Original build failure](build-tests.log) · [Fixture correction](fix-test.py)

## Original Dungeon screen

One warm exact provider-free PTY pair used the uninstrumented native executables. Bell measured 250 → 248 ms, exit 277 → 268 ms, and load 19.013 → 18.782 s. Startup measured 18 → 23 ms in this pair. Both moves remain above 20 ms. The startup flag carries into full confirmation. [Raw PTY pair](real-pair/) · [Exact parity metadata](real-pair/metadata.json)

## Full confirmation

The frozen candidate passed 193 native tests, nine selected Wasm groups, and all 670 expectations across five alternating samples of 67 benchmark cases per runtime. The root document includes three new 1 ms cases through the prepared bootstrap closure entry. The original document cases were also checked. No existing case crossed its nominal target and no median regressed by more than 10%. The existing public variadic `cons` benchmark improved from 1.879 to 1.029 µs. [Tests and benchmark ranges](confirmation/independent-audit.json) · [Raw document output](confirmation/document-confirmation/)

| New 1 ms case | Baseline median (range), µs | Candidate median (range), µs |
| --- | ---: | ---: |
| Prepared `some` with `no`, one item | 0.879 (0.867–0.907) | 0.871 (0.867–0.921) |
| Prepared `reduce` with `join`, two items | 0.973 (0.969–0.977) | 0.462 (0.457–0.467) |
| Prepared `map` with `car`, two pairs | 5.571 (5.526–5.624) | 4.612 (4.557–4.639) |

One excluded prime pair and five alternating warm PTY pairs matched the exact clean reference source and rendered output, with zero providers. Startup stabilized at 21 ms in both cohorts. The move ranges touch at one point each, and the median improvement is modest. Both moves still exceed 20 ms. These comparisons use an independent candidate on merged `2eaf829`. [Raw warm runs](confirmation/real-confirmation/) · [Parity proof](confirmation/real-parity-proof.json)

| Phase | Baseline median (range), ms | Candidate median (range), ms |
| --- | ---: | ---: |
| Startup | 21 (21–22) | 21 (21–22) |
| Load adventure | 18,793 (18,747–18,950) | 18,414 (18,347–18,745) |
| Examine bell | 249 (247–264) | 242 (241–247) |
| Leave crypt | 276 (275–306) | 270 (266–275) |

Retain the guarded fold based on the repeated component gains, the existing public `cons` improvement, and full parity. The new benchmarks preserve the `some` and `map` paths for profiling once the queued milestones land. [Confirmation checksums](confirmation/SHA256.json)
