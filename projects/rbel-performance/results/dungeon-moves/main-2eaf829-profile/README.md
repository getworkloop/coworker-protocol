# Merged main 2eaf829 after-len lifetime diagnostic

One provider-free observed Dungeon workflow, built from a full disposable git archive of merged main 2eaf829. This does not build on append PR68. The archived existing lifetime-only patch dry-run and application both passed all seven files; its only adaptation is the distinct `/tmp/rbel-profile-after-len` output path. The copied driver changes its saved runtime metadata to 2eaf829. Protected/runtime worktree files are unchanged. No production code or commit was created.

Build used `direnv exec .` from the actual trusted checkout. The instrumented build and one workflow run owned the exclusive CPU slot; the slot was released immediately after completion, before offline analysis. Metadata and executable/fixture hashes are in metadata.json. No repeat run or performance candidate was tested.

## Exact parity and wall timing

The uninstrumented control is the existing `/tmp/rbel-append-scan/real-baseline.json`, runtime equivalent to 2eaf829 (head field also 2eaf829). Full phase submissions and rendered output match exactly after removing only anchored PUBLIC_LIFETIME, HOST_LIFETIME, LIFETIME_META, and LIFETIME_SPANS diagnostic lines. Both completed, with zero provider calls. parity.py/parity.json preserve this check. Full transcripts remain in control.json and profile-v2.json.

|Phase|Control seconds|Diagnostic seconds|Traced interval ms|
|---|---:|---:|---:|
|Startup|0.019|0.134|not traced|
|Load prepared adventure|19.098|20.053|19593.315250|
|Examine bell|0.266|0.268|259.984459|
|Leave crypt|0.281|0.297|288.657625|

These single runs are diagnostic observations, not speedup estimates. PTY timings include input/output; lifetime timing starts at Enter after name inventory, and excludes the final redraw. The startup observation is especially perturbed. Both inherited drivers recorded PTY EOF not exiting within ten seconds and terminated after measurements.

## Balanced observed segments

The offline sweep excludes all completed intervals whose name has any unmatched lifetime. Bell has five unmatched and five crossing observations; exit has five unmatched and six crossings. Shared excluded labels: cwr/demo-post, cwr/demo-dispatch-response, text-adventuring/submit-reply, cwr/request-invocation, cwr/demo-request-message-invocation. Every timeline segment is assigned to its latest-started active remaining observation; sums reproduce each full traced interval exactly. This is observed lifetime attribution, not independent exclusive CPU cost or proof of causation. The patch's original child-subtraction deepest statistic is not used for ranking.

|Balanced observed segment|Bell ms|Exit ms|
|---|---:|---:|
|text-adventuring/rule-response|30.689|31.085|
|cwr/demo-finish-response|25.778|25.240|
|cwr/demo-read|22.435|29.219|
|cwr/read-resource|15.439|22.606|
|cwr/demo-authorize|13.967|17.858|
|cwr/send-message|16.692|16.483|
|cwr/demo-admit-response|11.269|11.346|
|cwr/open-session|7.330|7.298|
|put (4 calls each)|4.228|4.099|
|rem (4 calls each)|2.788|2.692|
|keep (5 calls each)|0.731|0.680|
|some (10 / 12 calls)|0.934|1.038|
|std/field (56 / 64 calls)|0.985|1.127|
|append (15 / 14 calls)|0.290|0.278|

Rule-response is the largest named balanced segment shared by both moves. Its actual source still begins with three-binding `withs`, and its roll branch has another three-binding `withs`. The approximately 31ms residual survives the merged len change, so the previously isolated general withs opportunity remains relevant. This trace does not isolate macro expansion/binding from the rest of that residual; it supports prioritizing a component experiment, not attributing all 31ms to withs or promising an improvement.

The exit-only dungeon-play/move residual is 53.212ms; bell has 66.743ms unobserved versus exit 9.801ms. This asymmetry reflects source-definition/name-snapshot coverage, so neither is a directly comparable exclusive application cost. Exit len is now observed as one 8.409ms call; its surrounding reduce attribution from the older profile is absent. There are no observed descriptors named graphcall/graphcalls in this run; absent names are not zero execution cost. Compiled public regions can collapse inner named calls into their caller.

Prepare-region guard spans overlap the public segments: 18.392ms bell (281 probes, 143 successes), 18.383ms exit (311 probes, 160 successes). These are not additive cost. Host event inclusive timings are 259.565/288.559ms. Host terminal-lines is 0.0065/0.0162ms, and view 0.0432/0.0458ms; final redraw remains outside the traced interval. This instrumentation does not separately attribute every private evaluation/framing step.

Load is dominated by unobserved 11248.946ms and map 4885.437ms, then all 1365.703, dups 696.170, mem 498.232, and foldl 433.764 ms. Loading is recorded for completeness; both observed moves remain the optimization target.

The raw spans-v2-* files retain the original profiler output under the names used by the inherited portable sweep script. sweep.py, sweep.txt, sweep.json contain all counts/inclusive values/rankings; parity.py validates text. The source archive, instrumented executable and build log remain scratch proof only. No production edit is proposed by this diagnostic.
