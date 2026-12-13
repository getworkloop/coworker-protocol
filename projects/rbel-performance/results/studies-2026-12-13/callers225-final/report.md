# Caller review

Candidate `56ce59ec23308267c8e51d9c62b440ccb628daf1` · material-v1

Positive changes mean slower. Control compares two baseline copies. The repeat swaps paths. Each percentage and time change is a paired median.

Calls are benchmark repetitions. Loop totals estimate the timed batch from seconds per call. Production frequencies are unknown. Consumer counts describe one invocation. Other rows are stress or component checks.

Review every signal, lost target, application budget and coverage gap. A loop flag marks >10% and ≥500 ns per batch. An operation flag meets both thresholds per call. This report cannot approve a change or replace caller review.

## Current reference `def60fb29ff2bc1619bc176a73989346b754afc2`


### callers

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-append-prefix-512` | stress / component | 128 | +0.41% | +6.42% | +5.06% | +1461.00 | +187.008 | 10/10 |  |
| `repeat-bel-append-eight` | stress / component | 8000 | +0.40% | -0.66% | -0.20% | -1.50 | -12.000 | 4/10 |  |
| `repeat-bel-catch-throw` | stress / component | 8000 | -0.00% | -1.18% | -0.59% | -1.00 | -8.000 | 4/10 |  |
| `repeat-bel-compare-integers` | stress / component | 1000 | +0.85% | +4.96% | +1.46% | +12.00 | +12.000 | 7/10 |  |
| `repeat-bel-compare-ratios` | stress / component | 1000 | +0.57% | +1.62% | +1.66% | +23.50 | +23.500 | 7/10 |  |
| `repeat-bel-list-traversal-16` | stress / component | 1000 | +0.37% | -83.28% | -82.51% | -4954.50 | -4954.500 | 0/10 |  |
| `repeat-bel-list-traversal-32` | stress / component | 1000 | +0.48% | -90.71% | -90.70% | -10331.50 | -10331.500 | 0/10 |  |
| `repeat-bel-list-traversal-8` | stress / component | 1000 | -0.24% | -68.94% | -68.79% | -2262.00 | -2262.000 | 0/10 |  |
| `repeat-bel-nof-rand-ten` | stress / component | 128 | +1.96% | -1.78% | -0.64% | -355.00 | -45.440 | 4/10 |  |
| `repeat-bel-two-parameter-call` | stress / component | 8000 | +0.18% | -0.36% | -0.27% | -1.50 | -12.000 | 3/10 |  |
| `repeat-bootstrap-reduce-join-two` | stress / component | 8000 | -0.49% | -0.97% | +0.69% | +1.50 | +12.000 | 6/10 |  |
| `repeat-launch-apply-or` | stress / component | 8000 | -1.19% | -0.60% | -0.30% | -0.50 | -4.000 | 1/10 |  |
| `repeat-launch-cons-list` | stress / component | 8000 | -0.20% | +0.58% | +0.68% | +3.50 | +28.000 | 6/10 |  |
| `repeat-len-eight-symbols-dynamic` | stress / component | 128 | -2.02% | -5.44% | -2.35% | -537.00 | -68.736 | 2/10 |  |
| `repeat-loaded-sequential-writes` | two field lookups and writes | 128 | +0.70% | -2.21% | -1.53% | -2104.00 | -269.312 | 3/10 |  |
| `repeat-populated-scope-caller` | stress / component | 8000 | -0.00% | -2.58% | +1.99% | +3.00 | +24.000 | 7/10 |  |
| `repeat-public-get-first-id` | stress / component | 8000 | -0.75% | -0.00% | -0.00% | -0.00 | -0.000 | 3/10 |  |
| `repeat-public-get-last-id` | stress / component | 8000 | +1.31% | -1.94% | -0.61% | -2.00 | -16.000 | 3/10 |  |
| `repeat-runtime-append-eight` | stress / component | 8000 | +0.77% | +0.15% | +2.44% | +16.50 | +132.000 | 9/10 |  |
| `repeat-scope-overflow-miss-prepared` | stress / component | 8000 | +11.11% | -33.33% | -25.00% | -2.00 | -16.000 | 0/10 |  |
| `repeat-vm-captured-rest-two` | stress / component | 8000 | -0.00% | -0.00% | +1.37% | +1.00 | +8.000 | 5/10 |  |

### choicecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-branch-fallback` | stress / component | 8000 | +5.59% | +0.87% | -0.26% | -0.50 | -4.000 | 5/10 |  |
| `repeat-branch-lookup` | stress / component | 1000 | +4.83% | +6.16% | +1.12% | +3.00 | +3.000 | 5/10 |  |
| `repeat-branch-return` | stress / component | 8000 | -0.99% | +3.85% | -0.32% | -0.50 | -4.000 | 5/10 |  |

### sortcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-integers` | stress / component | 8000 | +0.65% | +0.20% | -1.18% | -18.00 | -144.000 | 2/10 |  |
| `repeat-capture-and-branch` | stress / component | 1000 | +2.25% | -0.43% | -1.89% | -335.50 | -335.500 | 3/10 |  |
| `repeat-capture-and-rest` | stress / component | 1000 | +2.21% | -1.99% | -0.53% | -969.50 | -969.500 | 4/10 |  |
| `repeat-map-two-lists` | stress / component | 1000 | +1.83% | +0.80% | +0.63% | +46.50 | +46.500 | 6/10 |  |

### textcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-continuation-dynamic-abort` | stress / component | 8000 | +2.37% | -1.19% | +1.20% | +2.00 | +16.000 | 6/10 |  |
| `repeat-bel-dedup-characters` | stress / component | 1000 | +4.37% | -0.59% | -0.96% | -39.50 | -39.500 | 5/10 |  |
| `repeat-bel-string-concatenation-25` | stress / component | 128 | +1.88% | -0.44% | -0.04% | -7.50 | -0.960 | 5/10 |  |
| `repeat-public-get-last-default` | stress / component | 8000 | +2.05% | -1.58% | -0.90% | -4.00 | -32.000 | 4/10 |  |
| `repeat-vm-captured-fixed-one` | stress / component | 8000 | +3.85% | -0.00% | -1.67% | -0.50 | -4.000 | 3/10 |  |
| `repeat-vm-uncaptured-rest-two` | stress / component | 8000 | +1.96% | -1.96% | +2.82% | +1.50 | +12.000 | 8/10 |  |

### lengthcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-by-length` | stress / component | 1000 | -2.55% | -5.57% | -1.53% | -20.00 | -20.000 | 3/10 |  |
| `repeat-foldl-eight` | left fold, eight items | 1000 | +1.60% | -2.09% | -2.37% | -12034.00 | -12034.000 | 3/10 |  |
| `repeat-foldr-eight` | right fold, eight items | 1000 | +0.67% | -2.28% | -1.13% | -5508.00 | -5508.000 | 2/10 |  |
| `repeat-vm-captured-fixed-two` | stress / component | 8000 | -0.00% | -10.61% | -4.38% | -3.00 | -24.000 | 3/10 |  |

### somecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-end-test-one` | stress / component | 8000 | +0.68% | +3.42% | +4.05% | +6.00 | +48.000 | 10/10 |  |
| `repeat-public-map-eight` | public map, eight callbacks | 1000 | +0.45% | -1.29% | -1.39% | -222.50 | -222.500 | 3/10 |  |
| `repeat-public-map-one` | public map, one callback | 1000 | +1.15% | -0.59% | -0.51% | -15.50 | -15.500 | 4/10 |  |
| `repeat-runtime-map-eight` | prepared map, eight callbacks | 1000 | +0.56% | -0.08% | -0.57% | -30.50 | -30.500 | 4/10 |  |
| `repeat-runtime-map-one` | prepared map, one callback | 1000 | +0.43% | +0.55% | +0.22% | +2.00 | +2.000 | 6/10 |  |

### pushcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-number-dispatch` | stress / component | 48 | -2.94% | +5.04% | +4.24% | +17744.00 | +851.712 | 8/10 |  |
| `repeat-push-1` | map with one push | 24 | -2.93% | +0.83% | +0.80% | +1994.00 | +47.856 | 8/10 |  |
| `repeat-push-2` | map with 2 pushes | 24 | -2.47% | +0.31% | +0.87% | +3537.50 | +84.900 | 9/10 |  |
| `repeat-push-4` | map with 4 pushes | 24 | +0.87% | +0.20% | +0.17% | +1252.50 | +30.060 | 6/10 |  |
| `repeat-push-8` | map with 8 pushes | 24 | +0.51% | +0.27% | +0.67% | +9467.00 | +227.208 | 6/10 |  |
| `repeat-set-8` | map with eight assignments | 24 | -1.76% | -28.93% | -28.04% | -154235.00 | -3701.640 | 0/10 |  |

## Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`

- Retry precheck flagged `public-get-first-id` at +52.75% and +395.5 ns/op.
- Verification flagged `bootstrap-some-no-one` at +12.15% and +17.0 ns/op.
- Verification flagged `public-get-first-id` at +45.78% and +333.5 ns/op.

### callers

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-append-prefix-512` | stress / component | 128 | -0.82% | +1.92% | +3.43% | +1000.00 | +128.000 | 7/10 |  |
| `repeat-bel-append-eight` | stress / component | 8000 | -0.00% | -6.89% | -6.58% | -53.00 | -424.000 | 2/10 |  |
| `repeat-bel-catch-throw` | stress / component | 8000 | -0.00% | +1.84% | +2.14% | +3.50 | +28.000 | 6/10 |  |
| `repeat-bel-compare-integers` | stress / component | 1000 | +0.68% | -4.66% | -6.50% | -57.50 | -57.500 | 0/10 |  |
| `repeat-bel-compare-ratios` | stress / component | 1000 | -0.20% | -4.05% | -3.97% | -59.00 | -59.000 | 0/10 |  |
| `repeat-bel-list-traversal-16` | stress / component | 1000 | -0.10% | -81.95% | -81.72% | -4700.50 | -4700.500 | 0/10 |  |
| `repeat-bel-list-traversal-32` | stress / component | 1000 | -0.12% | -90.12% | -90.36% | -9882.00 | -9882.000 | 0/10 |  |
| `repeat-bel-list-traversal-8` | stress / component | 1000 | -0.64% | -66.84% | -67.65% | -2130.00 | -2130.000 | 0/10 |  |
| `repeat-bel-nof-rand-ten` | stress / component | 128 | -0.56% | -20.95% | -19.44% | -13069.00 | -1672.832 | 0/10 |  |
| `repeat-bel-two-parameter-call` | stress / component | 8000 | -0.55% | +2.78% | +2.58% | +14.00 | +112.000 | 8/10 |  |
| `repeat-bootstrap-reduce-join-two` | stress / component | 8000 | +0.46% | -5.91% | -4.82% | -10.50 | -84.000 | 2/10 |  |
| `repeat-launch-apply-or` | stress / component | 8000 | -1.80% | +0.61% | +1.22% | +2.00 | +16.000 | 6/10 |  |
| `repeat-launch-cons-list` | stress / component | 8000 | +0.18% | -4.91% | -8.59% | -48.50 | -388.000 | 1/10 |  |
| `repeat-len-eight-symbols-dynamic` | stress / component | 128 | -0.28% | -64.84% | -64.83% | -41534.00 | -5316.352 | 0/10 |  |
| `repeat-loaded-sequential-writes` | two field lookups and writes | 128 | -0.82% | -23.34% | -23.22% | -41505.50 | -5312.704 | 0/10 |  |
| `repeat-populated-scope-caller` | stress / component | 8000 | -0.68% | +4.73% | +2.34% | +3.50 | +28.000 | 8/10 |  |
| `repeat-public-get-first-id` | stress / component | 8000 | -0.63% | -15.87% | -14.92% | -47.00 | -376.000 | 1/10 |  |
| `repeat-public-get-last-id` | stress / component | 8000 | -0.57% | -12.43% | -13.85% | -49.50 | -396.000 | 0/10 |  |
| `repeat-runtime-append-eight` | stress / component | 8000 | -0.46% | -2.97% | +1.29% | +8.50 | +68.000 | 6/10 |  |
| `repeat-scope-overflow-miss-prepared` | stress / component | 8000 | -0.00% | -85.00% | -85.00% | -34.00 | -272.000 | 0/10 |  |
| `repeat-vm-captured-rest-two` | stress / component | 8000 | +2.73% | -33.64% | -34.55% | -38.00 | -304.000 | 0/10 |  |

### choicecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-branch-fallback` | stress / component | 8000 | +2.42% | -10.19% | -13.01% | -28.00 | -224.000 | 0/10 |  |
| `repeat-branch-lookup` | stress / component | 1000 | +2.55% | +4.00% | +3.01% | +8.00 | +8.000 | 8/10 |  |
| `repeat-branch-return` | stress / component | 8000 | +2.18% | -9.57% | -12.12% | -29.00 | -232.000 | 0/10 |  |

### sortcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-integers` | stress / component | 8000 | +1.67% | -4.30% | -2.85% | -44.50 | -356.000 | 1/10 |  |
| `repeat-capture-and-branch` | stress / component | 1000 | -1.05% | -16.97% | -17.91% | -3846.00 | -3846.000 | 0/10 |  |
| `repeat-capture-and-rest` | stress / component | 1000 | +3.39% | -18.15% | -18.54% | -40845.00 | -40845.000 | 0/10 |  |
| `repeat-map-two-lists` | stress / component | 1000 | +1.31% | +4.84% | +4.01% | +287.00 | +287.000 | 7/10 |  |

### textcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-continuation-dynamic-abort` | stress / component | 8000 | -0.61% | +0.50% | +2.76% | +4.50 | +36.000 | 10/10 |  |
| `repeat-bel-dedup-characters` | stress / component | 1000 | +0.08% | -32.44% | -23.02% | -1209.50 | -1209.500 | 0/10 |  |
| `repeat-bel-string-concatenation-25` | stress / component | 128 | +0.69% | +4.89% | +4.20% | +1329.00 | +170.112 | 10/10 |  |
| `repeat-public-get-last-default` | stress / component | 8000 | +0.87% | -66.19% | -65.55% | -833.50 | -6668.000 | 0/10 |  |
| `repeat-vm-captured-fixed-one` | stress / component | 8000 | -2.74% | -62.16% | -61.48% | -42.00 | -336.000 | 0/10 |  |
| `repeat-vm-uncaptured-rest-two` | stress / component | 8000 | -2.25% | -43.02% | -42.53% | -37.00 | -296.000 | 0/10 |  |

### lengthcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-bel-sort-by-length` | stress / component | 1000 | +0.52% | -3.38% | -4.19% | -59.50 | -59.500 | 1/10 |  |
| `repeat-foldl-eight` | left fold, eight items | 1000 | +0.68% | -22.83% | -23.32% | -151032.00 | -151032.000 | 0/10 |  |
| `repeat-foldr-eight` | right fold, eight items | 1000 | +0.69% | -25.32% | -26.77% | -180960.50 | -180960.500 | 0/10 |  |
| `repeat-vm-captured-fixed-two` | stress / component | 8000 | -0.97% | -31.37% | -39.06% | -41.00 | -328.000 | 0/10 |  |

### somecall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-end-test-one` | stress / component | 8000 | -1.67% | +11.68% | +11.64% | +16.00 | +128.000 | 10/10 | loop |
| `repeat-public-map-eight` | public map, eight callbacks | 1000 | +0.15% | +6.56% | +6.31% | +941.50 | +941.500 | 9/10 |  |
| `repeat-public-map-one` | public map, one callback | 1000 | -0.06% | +6.18% | +6.66% | +190.50 | +190.500 | 10/10 |  |
| `repeat-runtime-map-eight` | prepared map, eight callbacks | 1000 | -0.39% | -9.53% | -9.41% | -552.50 | -552.500 | 1/10 |  |
| `repeat-runtime-map-one` | prepared map, one callback | 1000 | +0.20% | -8.94% | -9.44% | -100.00 | -100.000 | 0/10 |  |

### pushcall

| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `repeat-number-dispatch` | stress / component | 48 | +1.05% | -25.11% | -23.94% | -139826.50 | -6711.672 | 0/10 |  |
| `repeat-push-1` | map with one push | 24 | -0.35% | -5.19% | -8.70% | -23863.00 | -572.712 | 0/10 |  |
| `repeat-push-2` | map with 2 pushes | 24 | +0.73% | -6.75% | -10.12% | -46142.50 | -1107.420 | 0/10 |  |
| `repeat-push-4` | map with 4 pushes | 24 | +1.96% | -7.27% | -10.53% | -86552.00 | -2077.248 | 0/10 |  |
| `repeat-push-8` | map with 8 pushes | 24 | -0.05% | -10.70% | -10.09% | -159825.50 | -3835.812 | 0/10 |  |
| `repeat-set-8` | map with eight assignments | 24 | +0.92% | -41.78% | -42.02% | -279451.00 | -6706.824 | 0/10 |  |
