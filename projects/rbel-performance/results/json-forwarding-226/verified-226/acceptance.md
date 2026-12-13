## Compile through a live Bel caller

Keep the real continuation through selected nested calls, including a pending initializer. A helper can stop after a complete assignment and leave the remainder to the ordinary evaluator. A resumed closure sees the same captured cell. Preserve the order of effects and the selected dynamic bindings. Check literal arguments and return paths against the current source and operator plans.

Share a bounded, checked suffix between adjacent stack walks. Each caller still checks its own limits and guards. Writes from any evaluator invalidate the cached walk. The fallback handles malformed, shared, displaced and unsupported cases. Regression tests cover captures, redefinition, observable edits, suffix identity, failed branches and public fallback.

This changes the shared VM and compiler. The public Bel sources, schema, original 1,785-byte response, complete result, warmup and measured call are unchanged.

## Evidence

The [clean M4 Max refresh](https://github.com/getworkloop/coworker-protocol/tree/96415523b46a5fbcf2953cbdf698386d8c7a5f5d/projects/rbel-performance/results/json-segments-225/README.md) on #225 measured 39.057 ms with schema and 38.251 ms plain. The [history](https://github.com/getworkloop/coworker-protocol/tree/96415523b46a5fbcf2953cbdf698386d8c7a5f5d/projects/rbel-performance/results/json-segments-225/clean-m4.md) and [earlier acceptance](https://github.com/getworkloop/coworker-protocol/tree/96415523b46a5fbcf2953cbdf698386d8c7a5f5d/projects/rbel-performance/results/json-segments-225/verified-225/summary.json) retain the cumulative baseline and caller review, including the isolated end-test stress flag.

[Studio discovery](https://github.com/getworkloop/coworker-protocol/tree/96415523b46a5fbcf2953cbdf698386d8c7a5f5d/projects/rbel-performance/results/json-segments-225/discovery/arc172-summary.tsv) on the initial linked revision showed a 22.98% paired gain on full decode with five wins in five pairs. The [focused tests](https://github.com/getworkloop/coworker-protocol/tree/96415523b46a5fbcf2953cbdf698386d8c7a5f5d/projects/rbel-performance/results/json-segments-225/checks-225/studio-next.txt) passed on that host. These comparisons guide selection only.

## Reattachment and caller costs

I withheld the [initial revision](https://github.com/getworkloop/coworker-protocol/tree/96415523b46a5fbcf2953cbdf698386d8c7a5f5d/projects/rbel-performance/results/json-segments-225/first-226) after a separate constructor trial exposed a compiler reattachment error. It reproduces on #225 with the public loop and in an ordinary transformer. Read the two pending function cells from the real protected branch handler on every attachment. Check the public result and exact cell identity. The earlier failing replay passed with the repair.

In separate M4 comparisons the repair alone added 0.439 ms on full decode. Linked calls saved 9.135 ms against that repaired control. An early capture check reduced the added cost of 8,000 list end tests at both path lengths. These are discovery measurements. The constructor trial remains separate.

## M4 Max acceptance

Compared native profile-guided builds of 5a6a409d6f and 96415523b4 on AC. The complete response with schema is the primary. All 1,785 bytes including LF, the entire result, warmup and timing boundaries are unchanged. Equal-length paths and alternating order, with paths swapped for confirmation. Paired gains and savings are medians of within-pair changes.

The A/A control set the threshold at 2.00%. Each group uses 7 pairs.

| Stage | Baseline ms (range) | Candidate ms (range) | Paired ms saved | Gain | Wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| A/A | 38.543 (38.063–48.084) | 38.590 (38.023–49.375) | +0.0030 | +0.01% | 3/5 |
| Screening | 38.838 (38.107–52.071) | 29.219 (28.920–36.191) | +9.5601 | +24.59% | 5/5 |
| Confirmation | 38.627 (37.997–50.207) | 29.253 (28.825–36.053) | +9.2151 | +24.07% | 10/10 |

<details><summary>All full response pairs</summary>

| Pair | Order | A ms | B ms | Gain |
| --- | --- | ---: | ---: | ---: |
| A/A 1 | AB | 38.778292 | 39.258416 | -1.238% |
| A/A 2 | BA | 38.248125 | 38.527250 | -0.730% |
| A/A 3 | AB | 39.267417 | 38.195167 | +2.731% |
| A/A 4 | BA | 44.880417 | 38.503625 | +14.208% |
| A/A 5 | AB | 38.571625 | 38.592291 | -0.054% |
| A/A 6 | BA | 38.311875 | 38.654875 | -0.895% |
| A/A 7 | AB | 38.228084 | 38.409416 | -0.474% |
| A/A 8 | BA | 38.370792 | 46.794708 | -21.954% |
| A/A 9 | AB | 38.542750 | 38.805209 | -0.681% |
| A/A 10 | BA | 40.227875 | 38.355500 | +4.654% |
| A/A 11 | AB | 38.213250 | 38.566375 | -0.924% |
| A/A 12 | BA | 38.495083 | 40.891916 | -6.226% |
| A/A 13 | AB | 38.758125 | 38.433916 | +0.836% |
| A/A 14 | BA | 39.163625 | 38.477625 | +1.752% |
| A/A 15 | AB | 38.415917 | 49.375250 | -28.528% |
| A/A 16 | BA | 38.247500 | 38.244500 | +0.008% |
| A/A 17 | AB | 38.539084 | 38.589959 | -0.132% |
| A/A 18 | BA | 38.459542 | 38.271250 | +0.490% |
| A/A 19 | AB | 46.837083 | 38.750583 | +17.265% |
| A/A 20 | BA | 38.425125 | 38.023500 | +1.045% |
| A/A 21 | AB | 38.063500 | 38.906209 | -2.214% |
| A/A 22 | BA | 48.083750 | 38.883250 | +19.134% |
| A/A 23 | AB | 38.570500 | 38.754542 | -0.477% |
| A/A 24 | BA | 38.849625 | 38.905708 | -0.144% |
| A/A 25 | AB | 38.502750 | 38.404958 | +0.254% |
| A/A 26 | BA | 39.944250 | 39.208083 | +1.843% |
| A/A 27 | AB | 38.266042 | 38.944959 | -1.774% |
| A/A 28 | BA | 38.655375 | 38.444167 | +0.546% |
| A/A 29 | AB | 38.714542 | 38.500542 | +0.553% |
| A/A 30 | BA | 38.377125 | 47.155000 | -22.873% |
| A/A 31 | AB | 38.456667 | 38.445625 | +0.029% |
| A/A 32 | BA | 38.953875 | 38.127583 | +2.121% |
| A/A 33 | AB | 38.668750 | 44.652542 | -15.474% |
| A/A 34 | BA | 38.370875 | 38.969167 | -1.559% |
| A/A 35 | AB | 39.455708 | 38.562459 | +2.264% |
| Screening 1 | AB | 38.288542 | 29.460250 | +23.057% |
| Screening 2 | BA | 38.746917 | 29.219417 | +24.589% |
| Screening 3 | AB | 45.125791 | 29.090292 | +35.535% |
| Screening 4 | BA | 39.154625 | 29.594541 | +24.416% |
| Screening 5 | AB | 38.464333 | 29.201583 | +24.081% |
| Screening 6 | BA | 49.994250 | 28.995750 | +42.002% |
| Screening 7 | AB | 39.344875 | 28.919875 | +26.496% |
| Screening 8 | BA | 38.719625 | 29.102417 | +24.838% |
| Screening 9 | AB | 38.408541 | 29.116792 | +24.192% |
| Screening 10 | BA | 38.332959 | 33.662042 | +12.185% |
| Screening 11 | AB | 39.058292 | 29.250666 | +25.110% |
| Screening 12 | BA | 38.107083 | 29.144750 | +23.519% |
| Screening 13 | AB | 38.941917 | 35.456625 | +8.950% |
| Screening 14 | BA | 38.535209 | 29.290875 | +23.989% |
| Screening 15 | AB | 38.676917 | 29.515333 | +23.687% |
| Screening 16 | BA | 40.563916 | 33.045875 | +18.534% |
| Screening 17 | AB | 52.071333 | 29.131333 | +44.055% |
| Screening 18 | BA | 38.536750 | 29.666167 | +23.019% |
| Screening 19 | AB | 38.870958 | 29.249583 | +24.752% |
| Screening 20 | BA | 46.276583 | 29.183834 | +36.936% |
| Screening 21 | AB | 38.876541 | 29.069958 | +25.225% |
| Screening 22 | BA | 39.030791 | 29.173542 | +25.255% |
| Screening 23 | AB | 38.693875 | 29.841791 | +22.877% |
| Screening 24 | BA | 38.529791 | 33.668708 | +12.616% |
| Screening 25 | AB | 38.848041 | 29.178875 | +24.890% |
| Screening 26 | BA | 38.422167 | 29.113250 | +24.228% |
| Screening 27 | AB | 38.837625 | 36.190584 | +6.816% |
| Screening 28 | BA | 38.686584 | 29.345917 | +24.144% |
| Screening 29 | AB | 39.010917 | 29.340917 | +24.788% |
| Screening 30 | BA | 38.764834 | 29.055000 | +25.048% |
| Screening 31 | AB | 45.147709 | 29.148334 | +35.438% |
| Screening 32 | BA | 38.751875 | 29.165084 | +24.739% |
| Screening 33 | AB | 38.708666 | 29.580833 | +23.581% |
| Screening 34 | BA | 48.164834 | 29.678458 | +38.381% |
| Screening 35 | AB | 39.167000 | 29.115917 | +25.662% |
| Confirmation 1 | AB | 38.987000 | 28.972709 | +25.686% |
| Confirmation 2 | BA | 38.188667 | 29.207083 | +23.519% |
| Confirmation 3 | AB | 38.727125 | 29.192667 | +24.620% |
| Confirmation 4 | BA | 38.718250 | 35.620916 | +8.000% |
| Confirmation 5 | AB | 38.582792 | 29.800125 | +22.763% |
| Confirmation 6 | BA | 38.138292 | 29.147792 | +23.573% |
| Confirmation 7 | AB | 38.811125 | 33.853375 | +12.774% |
| Confirmation 8 | BA | 38.311458 | 29.114375 | +24.006% |
| Confirmation 9 | AB | 38.758792 | 31.906042 | +17.681% |
| Confirmation 10 | BA | 38.733458 | 29.279834 | +24.407% |
| Confirmation 11 | AB | 50.207167 | 29.318750 | +41.604% |
| Confirmation 12 | BA | 38.326917 | 28.943667 | +24.482% |
| Confirmation 13 | AB | 38.857375 | 28.972334 | +25.439% |
| Confirmation 14 | BA | 47.661250 | 29.307917 | +38.508% |
| Confirmation 15 | AB | 38.410208 | 30.920209 | +19.500% |
| Confirmation 16 | BA | 38.658250 | 29.193916 | +24.482% |
| Confirmation 17 | AB | 39.396417 | 29.289917 | +25.653% |
| Confirmation 18 | BA | 38.122625 | 35.534083 | +6.790% |
| Confirmation 19 | AB | 38.366375 | 29.644500 | +22.733% |
| Confirmation 20 | BA | 38.773709 | 29.084708 | +24.989% |
| Confirmation 21 | AB | 38.398792 | 34.777625 | +9.430% |
| Confirmation 22 | BA | 38.282084 | 28.825000 | +24.704% |
| Confirmation 23 | AB | 42.429000 | 29.020834 | +31.601% |
| Confirmation 24 | BA | 38.378166 | 29.081500 | +24.224% |
| Confirmation 25 | AB | 47.339875 | 30.750541 | +35.043% |
| Confirmation 26 | BA | 38.718209 | 29.120416 | +24.789% |
| Confirmation 27 | AB | 38.851958 | 29.191625 | +24.864% |
| Confirmation 28 | BA | 47.305583 | 29.381000 | +37.891% |
| Confirmation 29 | AB | 38.771458 | 29.744458 | +23.283% |
| Confirmation 30 | BA | 38.595583 | 29.085917 | +24.639% |
| Confirmation 31 | AB | 38.365208 | 30.431625 | +20.679% |
| Confirmation 32 | BA | 39.182500 | 36.053250 | +7.986% |
| Confirmation 33 | AB | 38.589208 | 29.130041 | +24.512% |
| Confirmation 34 | BA | 38.509583 | 29.113458 | +24.399% |
| Confirmation 35 | AB | 38.140708 | 34.745459 | +8.902% |
| Confirmation 36 | BA | 38.434667 | 29.360167 | +23.610% |
| Confirmation 37 | AB | 38.415125 | 29.246333 | +23.868% |
| Confirmation 38 | BA | 39.819000 | 29.038084 | +27.075% |
| Confirmation 39 | AB | 40.962667 | 29.186791 | +28.748% |
| Confirmation 40 | BA | 38.889375 | 29.350000 | +24.530% |
| Confirmation 41 | AB | 38.555500 | 31.478625 | +18.355% |
| Confirmation 42 | BA | 48.423500 | 29.259791 | +39.575% |
| Confirmation 43 | AB | 39.372583 | 29.184333 | +25.877% |
| Confirmation 44 | BA | 38.458625 | 29.143625 | +24.221% |
| Confirmation 45 | AB | 38.568541 | 29.578958 | +23.308% |
| Confirmation 46 | BA | 38.591500 | 32.751250 | +15.134% |
| Confirmation 47 | AB | 38.551709 | 29.184917 | +24.297% |
| Confirmation 48 | BA | 38.350375 | 29.130625 | +24.041% |
| Confirmation 49 | AB | 38.384375 | 34.816166 | +9.296% |
| Confirmation 50 | BA | 38.751583 | 29.736833 | +23.263% |
| Confirmation 51 | AB | 38.136750 | 29.372167 | +22.982% |
| Confirmation 52 | BA | 38.446208 | 29.392084 | +23.550% |
| Confirmation 53 | AB | 43.236625 | 29.008709 | +32.907% |
| Confirmation 54 | BA | 38.713125 | 29.264417 | +24.407% |
| Confirmation 55 | AB | 38.221958 | 29.011458 | +24.097% |
| Confirmation 56 | BA | 46.831958 | 29.160250 | +37.734% |
| Confirmation 57 | AB | 39.738375 | 30.454250 | +23.363% |
| Confirmation 58 | BA | 37.997333 | 29.234000 | +23.063% |
| Confirmation 59 | AB | 38.530000 | 29.041166 | +24.627% |
| Confirmation 60 | BA | 39.043416 | 35.003375 | +10.348% |
| Confirmation 61 | AB | 39.660792 | 30.963584 | +21.929% |
| Confirmation 62 | BA | 39.538750 | 28.986792 | +26.688% |
| Confirmation 63 | AB | 38.595875 | 31.912875 | +17.315% |
| Confirmation 64 | BA | 38.189209 | 29.481750 | +22.801% |
| Confirmation 65 | AB | 38.376833 | 28.930833 | +24.614% |
| Confirmation 66 | BA | 38.175125 | 29.141042 | +23.665% |
| Confirmation 67 | AB | 43.590125 | 30.327292 | +30.426% |
| Confirmation 68 | BA | 38.767459 | 29.136208 | +24.844% |
| Confirmation 69 | AB | 38.323500 | 29.171041 | +23.882% |
| Confirmation 70 | BA | 44.770166 | 29.037916 | +35.140% |

</details>

### Plain response and controls

| Workload | Baseline ms (range) | Candidate ms (range) | Paired ms saved | Gain | Wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| json-decode-empty-object | 0.127 (0.126–0.151) | 0.121 (0.121–0.125) | +0.0056 | +4.38% | 5/5 |
| json-decode-empty-object-schema | 0.497 (0.490–0.502) | 0.486 (0.484–0.491) | +0.0095 | +1.92% | 4/5 |
| json-decode-one-field | 1.416 (1.406–1.540) | 1.373 (1.371–1.414) | +0.0450 | +3.18% | 5/5 |
| json-decode-one-field-object-schema | 1.631 (1.617–1.757) | 1.614 (1.580–1.627) | +0.0176 | +1.08% | 4/5 |
| json-decode-one-field-property-schema | 2.124 (2.071–2.377) | 2.064 (2.043–2.232) | +0.0598 | +2.83% | 4/5 |
| json-decode-string-1 | 0.392 (0.386–0.397) | 0.387 (0.376–0.396) | +0.0029 | +0.75% | 3/5 |
| json-decode-string-8 | 0.391 (0.389–0.394) | 0.380 (0.376–0.390) | +0.0089 | +2.29% | 5/5 |
| json-decode-true | 0.362 (0.357–0.377) | 0.351 (0.340–0.363) | +0.0169 | +4.66% | 4/5 |
| json-decode-true-boolean-schema | 0.565 (0.557–0.574) | 0.553 (0.545–0.560) | +0.0102 | +1.81% | 5/5 |
| json-decode-notification | 2.236 (2.220–3.220) | 2.175 (2.142–2.499) | +0.0781 | +3.52% | 4/5 |
| control-check | 0.007 (0.007–0.008) | 0.007 (0.007–0.009) | -0.0002 | -2.41% | 1/5 |
| control-prefix | 0.037 (0.036–0.046) | 0.039 (0.038–0.050) | -0.0020 | -5.58% | 0/5 |
| codex-thread-start-decode-plain | 38.002 (37.689–38.495) | 29.183 (29.036–35.300) | +8.5808 | +22.77% | 5/5 |

### Correctness and regression review

The candidate passed 331 targeted tests, 94 focused tests, 4 with compilation disabled, 29 examples, 35 native CLI comparisons, 11 terminal submissions and 65 three-way comparisons including Wasm. Counts can overlap.

An additional 126 checked expressions matched on baseline native, candidate native and candidate Wasm.

All 130 workloads have five samples. No new target misses. The single correctness run took 86.52 s (-3.12%).

Reader paste took 0.4118 ms against 0.4147 ms.

Bootstrap closure took 152.0000 ns against 146.0000 ns.

The first linked trial had no current-main repeat flags to precheck.

Prior flags checked before confirmation against frozen main with ten pairs for 22 cases.
- bel-continuation-dynamic-abort added 41.50 ns per call (+11.74%).
- bootstrap-closure-calls added 15.50 ns per call (+11.31%).
- public-get-first-id added 312.50 ns per call (+41.54%).

#### Current main

Under material-v1, ten fresh pairs per affected document covered 65 cases in one document. All siblings were checked.

Repeated flags and smaller slowdowns in at least eight of ten pairs. Positive time changes mean slower.

| Case | Initial time change | Repeat | Added ns/op | Slower |
| --- | --- | ---: | ---: | ---: |
| bel-append-eight | suite -0.07% | +10.55% | +145.50 | 7/10 |
| bel-compare-integers | suite +0.00% | +5.95% | +82.50 | 9/10 |
| bel-compare-ratios | suite +0.00% | +4.69% | +83.00 | 8/10 |
| bel-find-closure-predicate | suite +0.00% | +3.25% | +82.50 | 8/10 |
| bel-keep-rem-predicate-dynamic | suite -0.21% | +2.09% | +1118.50 | 9/10 |
| bel-list-traversal-8 | suite +6.42% | +6.40% | +83.00 | 8/10 |
| bel-map-two-lists | suite +1.44% | +1.45% | +125.00 | 9/10 |
| bel-put-comparator-dynamic | suite +0.83% | +2.15% | +827.00 | 8/10 |
| bel-put-eight-dynamic | suite -0.47% | +1.87% | +3529.50 | 8/10 |
| bel-set-generalized-place | suite -1.56% | +4.12% | +3563.50 | 8/10 |
| bel-tokenize-words | suite +1.41% | +3.08% | +188.00 | 9/10 |
| bootstrap-nested-arguments | suite +0.52% | +0.91% | +621.00 | 8/10 |
| dungeon-checkpoint-range | suite -0.56% | +2.84% | +1830.00 | 9/10 |
| dungeon-format-multiline-narration | suite -2.21% | +5.54% | +1438.00 | 8/10 |
| dungeon-record-version-lte-checkpoint | suite +0.06% | +3.62% | +1847.00 | 10/10 |
| increment-seven-dynamic | suite +1.20% | +2.21% | +455.00 | 8/10 |
| increment-thirty-one-dynamic | suite +2.41% | +2.59% | +559.50 | 9/10 |
| launch-destructure | suite +1.53% | +1.89% | +37.50 | 9/10 |
| len-eight-symbols-dynamic | suite +3.64% | +2.67% | +608.50 | 10/10 |
| loaded-two-writes-withs-dynamic | suite +2.58% | +1.12% | +1131.00 | 8/10 |
| public-get-last-default | suite +10.48% | +5.04% | +42.00 | 6/10 |

#### Frozen #213

Under material-v1, ten fresh pairs per affected document covered 22 cases in one document. All siblings were checked.

Repeated flags and smaller slowdowns in at least eight of ten pairs. Positive time changes mean slower.

| Case | Initial time change | Repeat | Added ns/op | Slower |
| --- | --- | ---: | ---: | ---: |
| bel-list-allocation | suite -1.41% | +5.77% | +62.50 | 9/10 |
| bel-two-parameter-call | suite -3.23% | +6.31% | +39.50 | 10/10 |
| bootstrap-closure-calls | suite +5.56% | +9.60% | +13.50 | 10/10 |
| bootstrap-some-no-one | suite +2.63% | +9.51% | +13.50 | 10/10 |
| public-get-first-id | suite +26.42% | +49.97% | +375.50 | 10/10 |
| runtime-append-eight | suite -0.89% | +3.26% | +21.50 | 9/10 |

### Caller review

The first full verification attempt on this revision stopped before timing. Rust reported all 94 focused tests passed. A warning shared one result line, leaving only 93 separately parseable records. I reran the unchanged commit and checks in a fresh directory. All 331 targeted, 94 focused and four compiler-disabled checks were verified there.

The new build kept every previously met target. Against #225 the last-row default lookup was 10.48% slower in the suite and 5.04% slower on repeat (+42 ns). For 8,000 lookups the paired total rose 116 µs (+3.32%) against #225 and fell 6.568 ms (64.63%) against #213. The eight-item append added 145.5 ns (+10.55%) in the document repeat against #225. Across 8,000 calls the Bel and runtime callers added 60 and 52 µs (+1.00% and +0.99%). Against #213 they saved 336 µs and added 172 µs (−5.28% and +3.35%).

Against #213 the isolated first-row lookup added 312.5 ns in the precheck and 375.5 ns (+49.97%) on repeat. The actual 8,000-lookup caller saved 336 µs (13.35%) against #213 and added 44 µs (2.08%) against #225. The initial dynamic abort flag added 41.5 ns (+11.74%). For 8,000 calls it added 20 µs (+1.52%) against #213 and saved 4 µs (0.30%) against #225.

The repeated branch lookup had been flagged on the earlier, withheld revision. At the two matched path lengths, 1,000 lookups now added 4.5 and 7.5 µs against #213 (+1.66% and +2.79%) and 6 and 4.5 µs against #225 (+2.20% and +1.58%).

In the matched location repeats the eight-item append added 62 and 271 ns (+5.13% and +22.48%) against #213. Against #225 it was flat or 21 ns faster. Across 65 microsecond benchmarks and three branch callers, neither path length crossed both material thresholds against either reference.

The list end test remains flagged in aggregate. Over 8,000 executions the increase was 16 µs (+1.30%) against #225 and 124 µs (+10.88%, 15.5 ns each) against #213. This stresses a single termination check. For 1,000 public map calls on one and eight elements the increases were 31 and 210.5 µs (+1.00% and +1.32%) against #225 and 222 and 1,055.5 µs (+7.10% and +6.68%) against #213. Prepared map calls changed by less than 0.5% against #225 and improved over 9% against #213. Keep the full aggregate cost visible. No public map caller crossed both thresholds.

For 1,000 left and right folds over eight items the changes were +2.00% and −0.40% against #225 and −21.20% and −27.14% against #213. One-byte reads changed by +0.02% and −1.24% versus #225 and improved by 6.31% and 5.03% versus #213. The eight-push caller improved 0.32% and 9.72%. Numeric dispatch added 0.64% against #225 and improved 23.72% against #213.

The isolated host-call wrapper added 15.5 ns (+11.31%) against #213 in the precheck, or 1.55 ms across its 100,000 calls. A fresh document repeat added 13.5 ns (+9.60%). Two more controls exercise the actual loaded rbel/compiled-find and rbel/map-onto functions. At both path lengths, 1,000 searches added 6 and 19.5 µs against #225 (+0.35% and +1.14%) and 159 and 84 µs against #213 (+9.31% and +5.12%). The 1,000 eight-item maps added 37.5 and 73 µs against #225 (+0.24% and +0.52%) and 798.5 and 452 µs against #213 (+6.04% and +3.36%).

All 49 repeated workloads and the two additional bootstrap callers ran against both references. The aggregate flag for the isolated end test remains recorded. No measured consumer lost a target or showed material harm. The full Wasm response matched. All 126 supplemental checks matched across baseline native, candidate native and candidate Wasm.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49108787829) passed on the measured head. Verified tree `8d0419b518d870eaee97d89b31be22e485ae3945`. Full suite SHA-256 `344614abfbbb7bfdcc6b6bc6bd6806d8b3ea1c0a52a667bdc0d6fbbe8967c95c`.

<details><summary>Full suite medians and ranges</summary>

```text
Correctness (one run): 86.52 s
Target tier 0-nano (median and range, ns/op)
bel-catch-throw 291.000000 (250.000000–291.000000) [meets target]
bel-continuation-dynamic-abort 292.000000 (291.000000–458.000000) [meets target]
bel-list-allocation 1117.000000 (1067.000000–1175.000000) [meets target]
bel-two-parameter-call 629.000000 (612.000000–650.000000) [meets target]
bootstrap-closure-calls 152.000000 (152.000000–183.000000) [meets target]
bootstrap-reduce-join-two 216.000000 (213.000000–219.000000) [meets target]
bootstrap-some-no-one 156.000000 (153.000000–161.000000) [meets target]
exact-compact-decimal-predicate 3371.000000 (3265.000000–4041.000000) [meets target]
exact-compact-integer-predicate 3065.000000 (3027.000000–3725.000000) [meets target]
launch-apply-or 192.000000 (188.000000–196.000000) [meets target]
private-branch-operands-true 133.000000 (132.000000–135.000000) [meets target]
public-get-first-id 1000.000000 (958.000000–1208.000000) [meets target]
runtime-append-eight 667.000000 (667.000000–708.000000) [meets target]
scope-overflow-miss-prepared 6.000000 (6.000000–6.000000) [meets target]
vm-captured-fixed-one 26.000000 (26.000000–31.000000) [meets target]
vm-captured-fixed-two 69.000000 (60.000000–72.000000) [meets target]
vm-captured-rest-three 103.000000 (102.000000–104.000000) [meets target]
vm-captured-rest-two 72.000000 (71.000000–75.000000) [meets target]
vm-uncaptured-fixed-one 26.000000 (25.000000–31.000000) [meets target]
vm-uncaptured-fixed-two 33.000000 (33.000000–35.000000) [meets target]
vm-uncaptured-rest-three 73.000000 (73.000000–74.000000) [meets target]
vm-uncaptured-rest-two 51.000000 (49.000000–52.000000) [meets target]

Target tier 0-micro (median and range, µs/op)
append-prefix-512 29.458000 (29.153000–40.111000) [meets target]
bel-add-fractions 56.833000 (56.458000–70.083000) [meets target]
bel-add-integers 3.750000 (3.750000–5.292000) [meets target]
bel-append-eight 1.416000 (1.292000–2.084000) [meets target]
bel-compare-integers 1.334000 (1.250000–1.541000) [meets target]
bel-compare-ratios 1.708000 (1.625000–2.250000) [meets target]
bel-dedup-characters 5.291000 (5.208000–7.334000) [meets target]
bel-find-closure-predicate 2.542000 (2.500000–3.750000) [meets target]
bel-format-fraction 11.667000 (10.416000–14.250000) [meets target]
bel-format-integer 12.416000 (12.208000–13.333000) [meets target]
bel-keep-rem-predicate-dynamic 53.910000 (53.887000–74.402000) [meets target]
bel-list-traversal-16 1.208000 (1.153000–1.264000) [meets target]
bel-list-traversal-32 1.181000 (1.153000–1.500000) [meets target]
bel-list-traversal-8 1.375000 (1.333000–1.792000) [meets target]
bel-map-two-lists 8.792000 (8.583000–9.792000) [meets target]
bel-nof-rand-ten 54.417000 (50.041000–65.834000) [meets target]
bel-pcase-number 439.444000 (430.264000–622.264000) [meets target]
bel-put-comparator-dynamic 38.583000 (38.425000–46.483000) [meets target]
bel-put-eight 170.938000 (169.900000–244.958000) [meets target]
bel-put-eight-dynamic 188.237000 (187.650000–248.692000) [meets target]
bel-read-bracket-shorthand 72.917000 (72.500000–90.083000) [meets target]
bel-read-decimal 18.750000 (18.333000–25.500000) [meets target]
bel-reader-checked-example 37.088000 (36.467000–51.663000) [meets target]
bel-set-generalized-place 89.250000 (88.542000–104.750000) [meets target]
bel-sort-by-length 1.750000 (1.625000–2.333000) [meets target]
bel-sort-integers 2.083000 (2.041000–3.333000) [meets target]
bel-string-concatenation-25 34.125000 (33.708000–54.459000) [meets target]
bel-string-concatenation-5 9.458000 (9.209000–14.541000) [meets target]
bel-tokenize-words 6.042000 (5.959000–8.541000) [meets target]
bootstrap-map-car-two 1.580000 (1.569000–1.963000) [meets target]
bootstrap-nested-arguments 66.847000 (66.107000–73.080000) [meets target]
captured-list-push-8 1440.750000 (1435.250000–1616.333000) [exceeds target]
captured-list-set-8 401.042000 (398.250000–412.917000) [meets target]
dungeon-checkpoint-range 64.129000 (63.958000–80.698000) [meets target]
dungeon-demo-read-lock-err 236.967000 (231.538000–282.831000) [meets target]
dungeon-find-record 139.685000 (136.563000–169.765000) [meets target]
dungeon-find-record-dynamic-err 154.890000 (147.340000–178.433000) [meets target]
dungeon-find-record-lock-err 160.931000 (155.058000–187.490000) [meets target]
dungeon-format-multiline-narration 25.833000 (25.292000–33.917000) [meets target]
dungeon-prs-roller-request-id 71.166000 (69.625000–83.042000) [meets target]
dungeon-record-version-lte-checkpoint 50.992000 (50.500000–66.610000) [meets target]
dungeon-session-binding-dynamic 74.229000 (71.967000–88.165000) [meets target]
exact-complex-multiply 172.200000 (170.073000–175.439000) [meets target]
exact-component-pop-control 176.233000 (173.779000–200.937000) [meets target]
exact-decimal-add 171.864000 (169.404000–195.000000) [meets target]
exact-decimal-compare 10.078000 (9.725000–10.613000) [meets target]
exact-decimal-expansion-power-100 215.975000 (213.773000–220.781000) [meets target]
exact-decimal-expansion-power-8 174.656000 (172.315000–176.265000) [meets target]
exact-decimal-first-component-thousandth 242.219000 (239.896000–243.871000) [meets target]
exact-integer-first-component-1000 228.840000 (225.792000–233.608000) [meets target]
exact-large-integer-cancellation 166.032000 (163.754000–172.232000) [meets target]
exact-mixed-integer-decimal-add 162.129000 (160.242000–198.280000) [meets target]
exact-nonterminating-fraction 172.887000 (171.554000–181.012000) [meets target]
increment-seven-dynamic 20.941000 (20.827000–23.903000) [meets target]
increment-thirty-one-dynamic 21.982000 (21.875000–22.202000) [meets target]
integer-roundtrip-1000 166.334000 (165.458000–169.541000) [meets target]
integer-roundtrip-999 817.709000 (806.459000–1569.834000) [meets target]
integer-roundtrip-negative-large 258.334000 (236.792000–261.583000) [meets target]
json-decode-empty-object 123.335000 (120.575000–134.662000) [meets target]
json-decode-empty-object-schema 492.004000 (490.629000–669.342000) [meets target]
json-decode-one-field 1411.242000 (1377.583000–1662.487000) [exceeds target]
json-decode-one-field-object-schema 1603.779000 (1583.867000–1728.933000) [exceeds target]
json-decode-one-field-property-schema 2074.887000 (2044.658000–2597.625000) [exceeds target]
json-decode-string-1 382.229000 (378.646000–514.342000) [meets target]
json-decode-string-8 383.321000 (377.238000–552.754000) [meets target]
json-decode-true 352.396000 (342.950000–425.992000) [meets target]
json-decode-true-boolean-schema 551.871000 (548.213000–754.767000) [meets target]
launch-cons-list 0.583000 (0.579000–0.792000) [meets target]
launch-destructure 1.988000 (1.958000–2.575000) [meets target]
len-eight-symbols-dynamic 23.838000 (23.383000–44.092000) [meets target]
loaded-sequential-writes 138.079000 (137.883000–148.721000) [meets target]
loaded-two-writes-dynamic 94.483000 (94.149000–105.635000) [meets target]
loaded-two-writes-withs-dynamic 103.329000 (101.670000–108.283000) [meets target]
loaded-writer-dynamic 73.487000 (73.248000–81.055000) [meets target]
nontail-copy-8 15.583000 (15.242000–57.850000) [meets target]
private-and-transformer-two 0.195000 (0.193000–0.200000) [meets target]
public-get-last-default 0.875000 (0.833000–1.458000) [meets target]
public-get-last-id 0.750000 (0.625000–1.250000) [meets target]
pure-loaded-withs-dynamic 33.217000 (32.768000–33.748000) [meets target]

Target tier 1ms (median and range, ms/op)
authorize-gm-read-resource-lock-err 0.339121 (0.337187–0.434073) [meets target]
dungeon-read-resource-lock-err 0.595021 (0.592646–0.772054) [meets target]
format-string-256 0.035167 (0.035042–0.055750) [meets target]
json-decode-notification 2.174250 (2.162416–2.313416) [exceeds buffer]
prs-nested-string-256 1.075417 (1.061791–1.170625) [uses buffer]
prs-nested-string-64 0.343167 (0.340917–0.406083) [meets target]
prs-proposal-history-one 0.579916 (0.575125–0.695125) [meets target]
prs-proposal-history-three 2.500667 (2.454750–3.159041) [exceeds buffer]
prs-proposal-thread-key 0.273458 (0.270625–0.350417) [meets target]
prs-string-64 10.096166 (10.070500–11.644083) [exceeds buffer]
read-text-single-byte 1.801375 (1.795167–1.825458) [uses buffer]
read-text-small-616 366.876792 (358.450000–395.082583) [exceeds buffer]
repl-checked-single 0.226667 (0.222667–0.238583) [meets target]
repl-checked-submission 8.026291 (7.920583–8.270291) [exceeds buffer]
repl-example-paste 0.411833 (0.394696–0.507338) [meets target]
source-match-early-1006 0.100625 (0.095666–0.101083) [meets target]
source-match-late-1006 63.415250 (61.274333–70.285541) [exceeds buffer]

Target tier 10ms (median and range, ms/op)
read-text-large-2048 1398.701458 (1362.388250–1416.081750) [exceeds target]

Target tier 20ms (median and range, ms/op)
bel-stdin-peek 13.145459 (12.876875–15.084750) [meets target]
bel-stdin-rdc 13.198416 (13.052792–15.261458) [meets target]
bel-stdin-read 13.266291 (13.152000–16.491959) [meets target]
cold-add-and-print 13.087750 (12.792500–15.529875) [meets target]
cold-print-integer 12.948708 (12.804666–16.029541) [meets target]
cold-read-and-print-decimal 12.718250 (12.680334–15.995458) [meets target]
cold-startup 13.076250 (12.749750–14.706584) [meets target]
examine_bell 18.000000 (18.000000–20.000000) [meets target]
leave_crypt 19.000000 (19.000000–26.000000) [meets target]

Target tier 100ms (median and range, ms/op)
No workloads assigned.

Target tier 1s (median and range, s/op)
startup 0.821000 (0.778000–0.837000) [meets target]

Target tier 10s (median and range, s/op)
No workloads assigned.

Target tier 1min (median and range, s/op)
load_prepared_adventure 0.737000 (0.732000–0.760000) [meets target]

Tracking tier long (median and range, s/op)
No workloads assigned.
```

</details>
