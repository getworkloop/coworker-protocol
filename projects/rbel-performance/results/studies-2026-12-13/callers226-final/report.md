# Caller review

Candidate `96415523b46a5fbcf2953cbdf698386d8c7a5f5d` · material-v1

Positive changes mean slower. Control compares two baseline copies. The repeat swaps paths. Each percentage and time change is a paired median.

Calls are benchmark repetitions. Loop totals estimate the timed batch from seconds per call. Production frequencies are unknown. Consumer counts describe one invocation. Other rows are stress or component checks.

Review every signal, lost target, application budget and coverage gap. A loop flag marks >10% and ≥500 ns per batch. An operation flag meets both thresholds per call. This report cannot approve a change or replace caller review.

## Current reference `5a6a409d6f8260f34880e630ec2b98c9e29b64db`

- Verification flagged `bel-append-eight` at +10.55% and +145.5 ns/op.

### callers

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-append-prefix-512` | stress / component | 128 | -0.32% | +0.04% | +0.35% | +102.00 | +13.056 | 6/10 |  |
| `repeat-bel-append-eight` | stress / component | 8000 | -0.80% | +0.66% | +1.00% | +7.50 | +60.000 | 8/10 |  |
| `repeat-bel-catch-throw` | stress / component | 8000 | -0.00% | +1.19% | +0.30% | +0.50 | +4.000 | 5/10 |  |
| `repeat-bel-compare-integers` | stress / component | 1000 | +0.85% | +0.60% | +1.07% | +9.00 | +9.000 | 9/10 |  |
| `repeat-bel-compare-ratios` | stress / component | 1000 | +1.21% | -0.27% | +1.80% | +26.00 | +26.000 | 9/10 |  |
| `repeat-bel-list-traversal-16` | stress / component | 1000 | +0.48% | +0.28% | +2.11% | +22.00 | +22.000 | 10/10 |  |
| `repeat-bel-list-traversal-32` | stress / component | 1000 | +0.28% | -0.19% | +0.47% | +5.00 | +5.000 | 7/10 |  |
| `repeat-bel-list-traversal-8` | stress / component | 1000 | +0.29% | +0.48% | +0.83% | +8.50 | +8.500 | 7/10 |  |
| `repeat-bel-nof-rand-ten` | stress / component | 128 | -2.55% | +1.97% | +3.76% | +1990.50 | +254.784 | 8/10 |  |
| `repeat-bel-two-parameter-call` | stress / component | 8000 | +0.72% | +1.25% | +1.53% | +8.50 | +68.000 | 9/10 |  |
| `repeat-bootstrap-reduce-join-two` | stress / component | 8000 | +0.47% | +4.33% | +1.92% | +4.00 | +32.000 | 8/10 |  |
| `repeat-launch-apply-or` | stress / component | 8000 | +0.60% | +1.21% | +0.60% | +1.00 | +8.000 | 7/10 |  |
| `repeat-launch-cons-list` | stress / component | 8000 | -0.19% | +1.16% | +0.87% | +4.50 | +36.000 | 7/10 |  |
| `repeat-len-eight-symbols-dynamic` | stress / component | 128 | +1.25% | +2.84% | +3.09% | +702.00 | +89.856 | 9/10 |  |
| `repeat-loaded-sequential-writes` | two field lookups and writes | 128 | +0.75% | +1.32% | +1.10% | +1460.50 | +186.944 | 8/10 |  |
| `repeat-populated-scope-caller` | stress / component | 8000 | -1.92% | +3.12% | +3.54% | +5.50 | +44.000 | 9/10 |  |
| `repeat-public-get-first-id` | stress / component | 8000 | -0.00% | +1.50% | +2.08% | +5.50 | +44.000 | 8/10 |  |
| `repeat-public-get-last-id` | stress / component | 8000 | +0.33% | +2.61% | +2.28% | +7.00 | +56.000 | 8/10 |  |
| `repeat-runtime-append-eight` | stress / component | 8000 | +0.46% | +0.88% | +0.99% | +6.50 | +52.000 | 8/10 |  |
| `repeat-scope-overflow-miss-prepared` | stress / component | 8000 | -0.00% | -0.00% | -0.00% | -0.00 | -0.000 | 2/10 |  |
| `repeat-vm-captured-rest-two` | stress / component | 8000 | +1.37% | -1.35% | -0.00% | -0.00 | -0.000 | 4/10 |  |

### choicecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-branch-fallback` | stress / component | 8000 | -3.23% | +9.44% | +5.19% | +10.00 | +80.000 | 9/10 |  |
| `repeat-branch-lookup` | stress / component | 1000 | -0.36% | +8.79% | +1.81% | +5.00 | +5.000 | 8/10 |  |
| `repeat-branch-return` | stress / component | 8000 | -4.31% | +10.29% | +4.68% | +9.50 | +76.000 | 8/10 |  |

### sortcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-integers` | stress / component | 8000 | -3.84% | +6.79% | +2.96% | +46.50 | +372.000 | 7/10 |  |
| `repeat-capture-and-branch` | stress / component | 1000 | +3.10% | +4.54% | +1.39% | +245.50 | +245.500 | 6/10 |  |
| `repeat-capture-and-rest` | stress / component | 1000 | +0.45% | -0.69% | -1.15% | -2068.00 | -2068.000 | 2/10 |  |
| `repeat-map-two-lists` | stress / component | 1000 | +0.37% | +1.22% | +1.04% | +76.00 | +76.000 | 8/10 |  |

### textcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-continuation-dynamic-abort` | stress / component | 8000 | -0.00% | +0.60% | -0.30% | -0.50 | -4.000 | 3/10 |  |
| `repeat-bel-dedup-characters` | stress / component | 1000 | -2.31% | -0.17% | +0.16% | +6.50 | +6.500 | 5/10 |  |
| `repeat-bel-string-concatenation-25` | stress / component | 128 | +1.73% | +0.79% | +0.18% | +60.50 | +7.744 | 5/10 |  |
| `repeat-public-get-last-default` | stress / component | 8000 | +0.46% | +1.83% | +3.32% | +14.50 | +116.000 | 8/10 |  |
| `repeat-vm-captured-fixed-one` | stress / component | 8000 | -0.00% | -0.00% | -0.00% | -0.00 | -0.000 | 3/10 |  |
| `repeat-vm-uncaptured-rest-two` | stress / component | 8000 | +1.69% | -0.00% | -1.84% | -1.00 | -8.000 | 3/10 |  |

### lengthcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-by-length` | stress / component | 1000 | +1.13% | -2.15% | +3.80% | +49.00 | +49.000 | 7/10 |  |
| `repeat-foldl-eight` | left fold, eight items | 1000 | +0.50% | +0.23% | +2.00% | +9921.00 | +9921.000 | 7/10 |  |
| `repeat-foldr-eight` | right fold, eight items | 1000 | +0.76% | -0.24% | -0.40% | -1964.00 | -1964.000 | 5/10 |  |
| `repeat-vm-captured-fixed-two` | stress / component | 8000 | +11.86% | -0.00% | +0.69% | +0.50 | +4.000 | 5/10 |  |

### somecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-end-test-one` | stress / component | 8000 | -1.94% | -0.65% | +1.30% | +2.00 | +16.000 | 7/10 |  |
| `repeat-public-map-eight` | public map, eight callbacks | 1000 | -3.79% | +1.39% | +1.32% | +210.50 | +210.500 | 8/10 |  |
| `repeat-public-map-one` | public map, one callback | 1000 | -4.27% | +0.79% | +1.00% | +31.00 | +31.000 | 8/10 |  |
| `repeat-runtime-map-eight` | prepared map, eight callbacks | 1000 | -1.37% | -0.39% | +0.18% | +9.50 | +9.500 | 5/10 |  |
| `repeat-runtime-map-one` | prepared map, one callback | 1000 | -0.43% | -0.33% | -0.49% | -4.50 | -4.500 | 4/10 |  |

### pushcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-number-dispatch` | stress / component | 48 | -0.09% | +1.11% | +0.64% | +2794.00 | +134.112 | 7/10 |  |
| `repeat-push-1` | map with one push | 24 | -1.35% | -1.72% | -2.59% | -7497.50 | -179.940 | 0/10 |  |
| `repeat-push-2` | map with 2 pushes | 24 | -0.87% | -1.23% | -2.52% | -10540.50 | -252.972 | 0/10 |  |
| `repeat-push-4` | map with 4 pushes | 24 | -1.15% | -1.60% | -0.46% | -3476.00 | -83.424 | 3/10 |  |
| `repeat-push-8` | map with 8 pushes | 24 | -1.33% | -0.40% | -0.32% | -4568.50 | -109.644 | 3/10 |  |
| `repeat-set-8` | map with eight assignments | 24 | +0.79% | +0.57% | +0.73% | +2843.50 | +68.244 | 5/10 |  |

## Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`

- Retry precheck flagged `bel-continuation-dynamic-abort` at +11.74% and +41.5 ns/op.
- Retry precheck flagged `bootstrap-closure-calls` at +11.31% and +15.5 ns/op.
- Retry precheck flagged `public-get-first-id` at +41.54% and +312.5 ns/op.
- Verification flagged `public-get-first-id` at +49.97% and +375.5 ns/op.

### callers

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-append-prefix-512` | stress / component | 128 | -0.41% | +0.54% | -0.97% | -282.50 | -36.160 | 4/10 |  |
| `repeat-bel-append-eight` | stress / component | 8000 | -2.94% | -3.39% | -5.28% | -42.00 | -336.000 | 1/10 |  |
| `repeat-bel-catch-throw` | stress / component | 8000 | +2.47% | +1.83% | +1.22% | +2.00 | +16.000 | 7/10 |  |
| `repeat-bel-compare-integers` | stress / component | 1000 | +0.34% | -1.14% | -5.60% | -49.50 | -49.500 | 1/10 |  |
| `repeat-bel-compare-ratios` | stress / component | 1000 | +0.54% | -0.88% | -4.54% | -67.50 | -67.500 | 0/10 |  |
| `repeat-bel-list-traversal-16` | stress / component | 1000 | +1.22% | -81.51% | -81.35% | -4677.50 | -4677.500 | 0/10 |  |
| `repeat-bel-list-traversal-32` | stress / component | 1000 | +0.09% | -90.17% | -90.19% | -9858.50 | -9858.500 | 0/10 |  |
| `repeat-bel-list-traversal-8` | stress / component | 1000 | +0.10% | -66.72% | -66.96% | -2109.00 | -2109.000 | 0/10 |  |
| `repeat-bel-nof-rand-ten` | stress / component | 128 | +0.68% | -17.28% | -18.45% | -12519.00 | -1602.432 | 0/10 |  |
| `repeat-bel-two-parameter-call` | stress / component | 8000 | +0.18% | +5.14% | +5.57% | +30.00 | +240.000 | 9/10 |  |
| `repeat-bootstrap-reduce-join-two` | stress / component | 8000 | -7.23% | -1.83% | -1.61% | -3.50 | -28.000 | 1/10 |  |
| `repeat-launch-apply-or` | stress / component | 8000 | +0.61% | +2.45% | +1.22% | +2.00 | +16.000 | 6/10 |  |
| `repeat-launch-cons-list` | stress / component | 8000 | -0.00% | -3.76% | -6.20% | -34.50 | -276.000 | 1/10 |  |
| `repeat-len-eight-symbols-dynamic` | stress / component | 128 | -0.65% | -64.05% | -63.72% | -40842.50 | -5227.840 | 0/10 |  |
| `repeat-loaded-sequential-writes` | two field lookups and writes | 128 | +0.39% | -22.83% | -24.13% | -43004.00 | -5504.512 | 0/10 |  |
| `repeat-populated-scope-caller` | stress / component | 8000 | +0.68% | +10.07% | +9.49% | +14.00 | +112.000 | 8/10 |  |
| `repeat-public-get-first-id` | stress / component | 8000 | +0.32% | -13.74% | -13.35% | -42.00 | -336.000 | 1/10 |  |
| `repeat-public-get-last-id` | stress / component | 8000 | +0.57% | -9.30% | -11.83% | -42.00 | -336.000 | 0/10 |  |
| `repeat-runtime-append-eight` | stress / component | 8000 | +1.41% | +3.44% | +3.35% | +21.50 | +172.000 | 8/10 |  |
| `repeat-scope-overflow-miss-prepared` | stress / component | 8000 | -4.88% | -84.62% | -84.62% | -33.00 | -264.000 | 0/10 |  |
| `repeat-vm-captured-rest-two` | stress / component | 8000 | +3.64% | -32.74% | -34.67% | -39.00 | -312.000 | 0/10 |  |

### choicecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-branch-fallback` | stress / component | 8000 | +0.97% | -5.29% | -10.60% | -22.00 | -176.000 | 0/10 |  |
| `repeat-branch-lookup` | stress / component | 1000 | +3.45% | +8.96% | +3.69% | +10.00 | +10.000 | 9/10 |  |
| `repeat-branch-return` | stress / component | 8000 | +4.72% | -7.69% | -9.05% | -21.00 | -168.000 | 1/10 |  |

### sortcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-integers` | stress / component | 8000 | -0.00% | +0.23% | +5.31% | +84.50 | +676.000 | 8/10 |  |
| `repeat-capture-and-branch` | stress / component | 1000 | +0.08% | -18.64% | -17.84% | -3834.50 | -3834.500 | 0/10 |  |
| `repeat-capture-and-rest` | stress / component | 1000 | +0.34% | -17.04% | -19.78% | -42927.50 | -42927.500 | 0/10 |  |
| `repeat-map-two-lists` | stress / component | 1000 | -1.68% | +5.37% | +5.10% | +360.50 | +360.500 | 10/10 |  |

### textcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-continuation-dynamic-abort` | stress / component | 8000 | -0.00% | +1.22% | +1.52% | +2.50 | +20.000 | 8/10 |  |
| `repeat-bel-dedup-characters` | stress / component | 1000 | -0.60% | -22.84% | -22.18% | -1156.50 | -1156.500 | 0/10 |  |
| `repeat-bel-string-concatenation-25` | stress / component | 128 | +0.90% | +3.99% | +2.98% | +961.00 | +123.008 | 8/10 |  |
| `repeat-public-get-last-default` | stress / component | 8000 | -0.14% | -64.54% | -64.63% | -821.00 | -6568.000 | 0/10 |  |
| `repeat-vm-captured-fixed-one` | stress / component | 8000 | -0.00% | -61.43% | -61.87% | -43.00 | -344.000 | 0/10 |  |
| `repeat-vm-uncaptured-rest-two` | stress / component | 8000 | -2.08% | -40.91% | -42.12% | -38.00 | -304.000 | 0/10 |  |

### lengthcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-by-length` | stress / component | 1000 | +3.79% | -1.93% | -2.24% | -31.00 | -31.000 | 1/10 |  |
| `repeat-foldl-eight` | left fold, eight items | 1000 | +1.51% | -20.89% | -21.20% | -136787.50 | -136787.500 | 0/10 |  |
| `repeat-foldr-eight` | right fold, eight items | 1000 | -0.40% | -25.23% | -27.14% | -177351.50 | -177351.500 | 0/10 |  |
| `repeat-vm-captured-fixed-two` | stress / component | 8000 | -0.00% | -28.43% | -41.95% | -42.50 | -340.000 | 0/10 |  |

### somecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-end-test-one` | stress / component | 8000 | +2.94% | +10.71% | +10.88% | +15.50 | +124.000 | 10/10 | loop |
| `repeat-public-map-eight` | public map, eight callbacks | 1000 | +3.12% | +6.99% | +6.68% | +1055.50 | +1055.500 | 10/10 |  |
| `repeat-public-map-one` | public map, one callback | 1000 | +1.62% | +8.87% | +7.10% | +222.00 | +222.000 | 10/10 |  |
| `repeat-runtime-map-eight` | prepared map, eight callbacks | 1000 | +1.05% | -11.65% | -9.29% | -549.50 | -549.500 | 0/10 |  |
| `repeat-runtime-map-one` | prepared map, one callback | 1000 | +0.23% | -8.31% | -9.58% | -97.50 | -97.500 | 1/10 |  |

### pushcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-number-dispatch` | stress / component | 48 | -0.83% | -24.92% | -23.72% | -137070.50 | -6579.384 | 0/10 |  |
| `repeat-push-1` | map with one push | 24 | +1.42% | -8.69% | -7.72% | -21062.00 | -505.488 | 4/10 |  |
| `repeat-push-2` | map with 2 pushes | 24 | +0.13% | -10.73% | -6.54% | -29675.50 | -712.212 | 3/10 |  |
| `repeat-push-4` | map with 4 pushes | 24 | -0.87% | -10.62% | -7.90% | -65374.50 | -1568.988 | 2/10 |  |
| `repeat-push-8` | map with 8 pushes | 24 | -1.50% | -11.34% | -9.72% | -153500.00 | -3684.000 | 2/10 |  |
| `repeat-set-8` | map with eight assignments | 24 | -0.92% | -41.67% | -40.41% | -267791.00 | -6426.984 | 0/10 |  |
