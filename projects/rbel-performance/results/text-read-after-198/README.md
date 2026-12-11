# Text reads after PR #198

Pinned main `38f682a`, rebuilt native PGO on the reference Mac. Five checked samples gave medians 2.740 ms for one byte, 642.926 ms for 616 bytes, 2,213.035 ms for 2,048 bytes, and 281.160 ms for JSON decoding. The machine was active and these are not paired against earlier runs. Five A/A pairs for the 616-byte workload had absolute differences 1.64%, 2.93%, 2.13%, 0.95%, and 0.38%; see `large-noise.json`.

## Trial: watched public binding index

Revisit the earlier public-index trial on the newly merged character-guard baseline. Its prior independent 616-byte screen passed, but confirmation missed the then-predeclared 6% noise threshold. The current post-merge profile still shows `public_cell` and map allocation; the combined effect can differ. Watch the indexed global spine and binding entries, rebuilding on watched writes while retaining live-cell lookup and conservative fallback. The trial must preserve cross-evaluator mutation, duplicate and malformed rows, key edits, bounded lookup and cycle behavior.

Before broader testing, run five alternating pairs of the unchanged checked 616-byte read against the pinned baseline, requiring at least 3.5% median paired gain and four improving pairs. If it passes, use ten fresh confirmation pairs at the same threshold and at least eight wins; check the one-byte, larger-read, JSON, reader-paste and bootstrap-closure guardrails. Run focused public-index tests before timing. See the prior patch and evidence in `../text-read-2026-12-11/`.

Screen: all five pairs improved; median paired gain 7.01%, exceeding the predeclared 3.5% floor. Baseline/candidate pairs were 528.4/488.2, 496.8/463.4, 505.1/469.7, 514.6/457.1, and 496.6/470.8 ms. All six focused public-index tests passed. Run the predeclared ten fresh alternating confirmation pairs, requiring a 3.5% median gain and eight wins. See `large-screen.json`.

Confirmation: all ten pairs improved, with median paired gain 5.97%, above the predeclared 3.5% floor. Baseline/candidate pairs were 538.4/478.6, 511.7/466.8, 502.3/466.2, 489.8/478.8, 491.4/477.2, 490.5/467.2, 507.2/458.1, 509.5/463.0, 489.9/466.7, and 498.1/475.4 ms. Broader validation is required. See `confirm-screen.json`.
