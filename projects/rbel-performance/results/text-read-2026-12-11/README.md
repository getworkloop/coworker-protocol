# Text read after PR #193

Baseline: main `19a18fff` (includes #193), native PGO release on the reference Mac. The primary case is `read-text-single-byte`, through the unchanged public reader with its exact expected result, in an initialized evaluator. Measure five serial samples and estimate paired noise with baseline-against-baseline runs before setting a screening threshold. The 616-byte and 2,048-byte reads and JSON decode are guardrails. The target for the one-byte case is below 1 ms.

First profile the real workload and check its result. Candidate hypotheses, affected semantics, noise floor, and outcomes will be recorded here before each runtime change.

## Baseline and first trial

A 2,000-example diagnostic repeated the exact one-byte public operation and checked every result. A five-second macOS sample taken after the first output observed evaluator dispatch, allocation, public binding lookup and `character_guard::collect_bindings`; this is an overlapping sampled stack profile, not a breakdown of timed read latency. The run completed all 2,000 checks. Raw capture: [read-sample.txt.gz](read-sample.txt.gz); observer startup and per-example reporting mean it is directional.

Twenty serial single-call A/A samples had 2.471 ms median (2.214–2.999 ms); the median absolute paired difference was 8.1%, with 27.8% maximum. Ten alternating A/A pairs grouping ten unchanged checked reads per process gave 2.319 ms median across group medians (2.230–2.610 ms), with 3.4% median and 9.1% maximum absolute paired difference. Other system and coworker processes were active. Raw samples: [noise.json](noise.json) and [group-noise.json](group-noise.json).

Hypothesis: repeated successful character-guard binding validation rescans the same expected/absent binding set even when the watched global binding revision has not changed. Cache only a successful binding check at its global revision; retain the current full check on every revision change and the independent mutable source, table and dynamic-stack guards. This is a general guard optimization, not a direct text-read replacement. Test live rebinding, insertions, removal, malformed and cyclic global spines, and cross-evaluator mutation. Screen ten-read group medians using five alternating baseline/candidate pairs: at least 10% median improvement (above the observed 9.1% A/A maximum) and at least four improving pairs. Preserve each original read and expectation; check larger reads and JSON as guardrails if the screen passes. The workload remains above its 1 ms target.

Result: discarded. All 20 focused character-guard tests passed. Five alternating grouped pairs yielded baseline medians 2.371 / 2.353 / 2.338 / 2.312 / 2.252 ms and candidate medians 2.210 / 2.383 / 2.341 / 2.221 / 2.480 ms. Median paired improvement was -0.12%, with only two of five pairs faster, below the predeclared 10% and four-pair screen. The candidate was removed without broader validation. See `binding-cache-trial.patch` and `screen.json`.

## Trial: watch the public binding index

The repeated-read sample also shows public-cell lookup and allocation of maps and cycle-detection sets. The public binding index currently expires on every pair mutation, including writes to unrelated program data. Hypothesis: watch the indexed globe's spine and binding cells, and reuse the live-cell index until one of those watched pairs changes. Each index hit still reads the live binding cell; structural changes, key edits, duplicate order, malformed or cyclic spines, bounded compiler lookups and cross-evaluator writes must retain existing behavior. Use the existing thread-local watched-globe revision and the existing ordinary fallback when a complete index is unavailable.

Screen against pinned `19a18fff` with the same five alternating pairs of ten checked one-byte reads per process, requiring a 10% median paired improvement and four of five improving pairs. Run the public lookup tests and explicit cross-evaluator index invalidation first. A passing screen needs independent confirmation and full guardrails.

Result: discarded. All six public-index tests passed, including the new shared-write check. Five alternating grouped pairs gave baseline medians 2.168 / 2.305 / 2.270 / 2.123 / 2.190 ms and candidate medians 2.310 / 2.155 / 2.267 / 2.159 / 2.505 ms. Median paired improvement was -1.67%, with two of five pairs faster; this misses the predeclared 10% and four-pair screen. The runtime change was removed without broader validation. See `binding-index-trial.patch` and `index-screen.json`.

## 616-byte read follow-up

A five-second native sample of repeated unchanged 616-byte reads, with all 30 results checked, again showed evaluator dispatch, pair allocation, compact scanning, public-cell lookup and character-guard binding scans. This diagnostic includes surrounding benchmark execution and samples overlap. The capture is `read-616-sample.txt.gz`.

Re-screen the already-built, previously discarded public-index candidate on the unchanged 616-byte case because its per-character use could produce a different effect than the one-byte case. Five baseline A/A pairs gave 513.7 ms median (500.1–541.5 ms); absolute paired differences were 0.26%, 5.47%, 4.45%, 2.03%, and 1.46%. Require at least 6% median paired improvement and four of five improving pairs; check each full result. No runtime code was reinstated for this screen.

Screen: baseline 532.3 / 502.9 / 543.4 / 525.9 / 513.3 ms; candidate 487.1 / 519.6 / 484.4 / 491.0 / 490.5 ms. Four of five pairs improved; median paired gain 6.63% cleared the predeclared 6% screen. Because the result is close to the noise floor, run ten fresh alternating confirmation pairs at the same 6% threshold and require at least eight improving pairs. Raw samples: `large-screen.json`.

Confirmation: eight of ten fresh pairs improved, but the median paired gain was 4.93%, below the predeclared 6% threshold; the candidate remains discarded. One candidate sample was 704.7 ms, with the remaining candidate samples 478.6–550.4 ms. The paired gains were 5.50%, -7.96%, -35.72%, 4.72%, 5.15%, 6.96%, 9.46%, 3.90%, 6.79%, and 3.83%. See `large-confirm-screen.json`. No broader validation was run because confirmation failed.

## Trial: short compact-candidate scan

The 616-byte profile shows `scan_compact_candidate_with_seen` and pointer-set allocations in repeated evaluator work. Hypothesis: for bounded compact-candidate scans over small graphs, check up to 16 pair identities in a fixed local array and use the existing complete scanner for larger graphs. This avoids heap allocation in short scans while preserving traversal order, the 512 ordinary/4,096 unary limits, sharing, cycles, and foreign-number detection. The proposal was found as an unmerged local experiment in `coworker-protocol--compact-small-scan`; its earlier baseline is distinct. Compare the existing 616-byte public read on pinned `19a18fff`, with the same five alternating pairs, 6% median paired gain and four improving pairs. The one-byte and 2,048-byte reads and JSON decoding remain guardrails if it passes. Verify cycle and size boundaries against the existing scanner first.

Result: discarded. The cycle and size-boundary test passed. Five alternating pairs produced baseline 514.5 / 513.3 / 494.7 / 499.7 / 493.2 ms and candidate 510.5 / 510.4 / 492.4 / 511.4 / 514.4 ms. The median paired gain was 0.47% and three of five pairs improved; it failed the 6% and four-pair screen. See `short-scan-trial.patch` and `scan-large-screen.json`. The runtime change was removed without broader validation.

## Trial: relevant character-guard binding writes

The 616-byte sample shows repeated `collect_bindings` under character guard matching. The first trial cached by the broad globe revision and missed, apparently because that revision changes during the workload. Hypothesis: a successful guard-binding validation can instead be reused until a watched structure, key, relevant value, or guarded dependency changes. Track the entire current globe spine and every binding key; track values for `chars`, expected names and absent names, and add those watches each time a structural change requires a rescan. Keep the existing conservative full globe scan and all dynamic stack and source checks on changes. Unrelated value edits may leave the binding validation intact; key changes and inserted rows must not. Shared writes use the existing thread-local watched revision.

Screen the unchanged 616-byte public read with five alternating pairs at the previously measured 6% floor and four improving pairs; require focused tests for shared writes, insertions, rename, rebinding, cycles and unrelated value mutation first. The original one-byte and 2,048-byte reads and JSON decode remain guardrails if the screen passes.

Initial screen: all five pairs improved, but median paired gain 5.07% missed the 6% floor. Baseline 519.3 / 494.6 / 512.8 / 523.6 / 547.7 ms; candidate 478.5 / 481.2 / 489.6 / 497.0 / 487.0 ms. Because this is close to the threshold, predeclare exactly five more alternating pairs and require the combined ten to show at least 6% median paired gain and eight improvements. Do not extend this screen again. Raw data: `relevant-large-screen.json`.

Extended screen: the second cohort's baseline/candidate pairs were 515.8/477.5, 526.5/490.5, 506.8/492.5, 504.8/496.1 and 513.8/490.5 ms. All ten pairs improved, but the combined median paired gain was 4.80%, below the predeclared 6% floor. Discarded without confirmation or broader validation. All 20 focused character-guard tests passed, including the inserted-binding and cross-guard check. See `relevant-bindings-trial.patch` and `relevant-large-extended-screen.json`.

## Baseline after the Bel reference update

Main advanced to `98a146e` during these trials, changing the Bel reference and its bootstrap overrides. Rebuilt the native PGO release from that revision and reran five checked samples per workload. Medians (ranges) were: one-byte read 2.679 ms (2.274–3.647); 616-byte read 516.244 ms (505.489–521.632); 2,048-byte read 1,848.975 ms (1,799.068–1,871.013); JSON decode 219.931 ms (211.680–222.654). These are fresh unpaired samples, not a before/after claim. See `newbase-results.json` and `newbase-measure.py`. Use this newer revision for the next trial.

## Relevant binding watches on the new baseline

Five A/A pairs on main `98a146e` for the 616-byte workload had absolute paired differences of 2.40%, 0.93%, 0.71%, 3.41%, and 2.90%. A materially changed Bel reference and lower measured noise justify a new trial of the previously rejected relevant-binding-watch patch on this baseline, rather than extending its earlier screen. Predeclare a 4% median paired gain and at least four wins out of five; if it passes, require a separate ten-pair confirmation with at least 4% median and eight wins. The earlier `19a18ff` trial remains rejected at its original 6% threshold. The focused character-guard tests must pass on the new baseline, with broader guardrails and full validation only after confirmation.

New-baseline screen: all five pairs improved, with median paired gain 4.88% against the predeclared 4% threshold. Baseline 528.1 / 496.2 / 510.4 / 507.4 / 491.3 ms; candidate 489.9 / 470.9 / 485.5 / 494.4 / 486.9 ms. All 20 focused character-guard tests passed. Run the predeclared fresh ten-pair confirmation; require at least 4% median paired gain and eight wins. See `newtrial-large-screen.json`.

Confirmation on `98a146e`: nine of ten pairs improved; median paired gain was 6.72%, above the predeclared 4%. Baseline medians by pair were 542.7 / 518.5 / 502.2 / 525.3 / 519.7 / 517.1 / 530.9 / 523.0 / 518.7 / 532.7 ms; candidate medians were 479.4 / 478.8 / 468.0 / 497.6 / 514.6 / 482.7 / 497.4 / 478.4 / 564.4 / 484.6 ms. See `newtrial-confirm-screen.json`. Full correctness and workload guardrails are required before retention.
