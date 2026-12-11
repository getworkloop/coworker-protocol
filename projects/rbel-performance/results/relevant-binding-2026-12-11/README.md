# Character guard binding validation

Baseline `1f558da`, candidate `dcc24d6`, reference Mac, native PGO. Both were rebuilt after the non-tail recursion change. The later main commit `b1c37cb` adds experiment records only and does not change the runtime. The candidate watches global binding structure, keys and relevant values and reuses a successful guard binding check while the watched revision is unchanged. Writes that can affect a cached check, including writes through another evaluator and newly inserted rows, invalidate it.

The 616-byte public text-read screen used five alternating pairs and a predeclared 3% threshold after five A/A pairs varied by at most 2.54%. All five screen pairs improved; median paired improvement was 4.15%. Ten fresh alternating confirmation pairs all improved; median paired improvement was 5.81%. Raw data: `latest-large-noise.json`, `latest-large-screen.json`, and `latest-confirm-screen.json`.

Five paired guardrail samples found no repeatable regression above 10% on the one-byte read, 2,048-byte read, JSON decode, REPL reader paste, or prepared bootstrap closure. The 2,048-byte median was 1,863.8 → 1,753.7 ms. See `latest-guardrails.json`.

All 462 native tests passed. The full five-sample `bench.sh all` suites completed on the baseline and candidate; each reported 130 cases and no previously met target was lost. One `bel-catch-throw` median was 250 → 292 ns in the separate full runs, but a fresh ten-pair run showed only two slower pairs and a paired median favoring the candidate; this single-operation timing has coarse quantization. See `all-baseline.log.gz`, `all-candidate.log.gz`, and `catch-pairs.json`. The final Wasm build and smoke test are recorded in the PR.
