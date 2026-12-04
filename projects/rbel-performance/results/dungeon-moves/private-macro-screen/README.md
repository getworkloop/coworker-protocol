# Private macro cache: diagnostic upper bound

This is an **unsafe exploratory probe, not a production change**. It measures caching expansions of the default private `and`, `or`, `case`, and `fu` normal macros using the existing HostExpansion mechanism. Their `mac` tags remain unchanged, and evaluating a cached AST still constructs fresh runtime closures. Snapshot identity alone does not prove transformer/helper purity or expansion freshness under arbitrary syntax consumers.

All measurements use the old **0f24e23** VM and Dungeon workflow. Main later advanced to 9cc3884 with changed runtime/workload behavior; these numbers must not be presented as measurements of the new main. The baseline binary was the accepted error-arm runtime `/tmp/e9-error-regions/rbel-final`, confirmed runtime-equivalent to 0f24e23. No executables, build logs or source archives are included here.

## Component screen

The exact three fences and original call counts are in components.rbel.md. One excluded prime pair preceded five alternating baseline/candidate pairs. Every expectation passed; all measured samples were retained.

|Component|Baseline median|Probe median|Change|
|---|---:|---:|---:|
|Loaded field/read sequence|4.191363 ms|3.574792 ms|-14.7%|
|Literal two-write sequence|3.280804 ms|2.780112 ms|-15.3%|
|Loaded writer|0.972658 ms|0.899467 ms|-7.5%|

The baseline field/read sequence had one 9.027429 ms sample, retained in its range. Its other four samples were 4.127–4.224 ms. component-summary.json preserves median/range/all five values; component-rows.json includes the prime pair; component-N-VERSION.txt and components.log are raw output.

## Real workflow screen

One serial baseline/probe workflow pair used the unchanged stock submissions, zero provider calls, and normal completion. Submitted source and rendered output strings match exactly in every phase after ANSI and carriage-return normalization; real-baseline.json and real-candidate.json retain complete transcripts.

|Phase|Baseline|Probe|Change|
|---|---:|---:|---:|
|Load|4385 ms|3256 ms|-25.7%|
|Examine bell|626 ms|498 ms|-20.4%|
|Leave crypt|719 ms|563 ms|-21.7%|

These are single-pair diagnostic results, not confirmation measurements.

## Ablations and scope-guard cost

The separate selective build accepts startup-only RBEL_DIAGNOSTIC_MACRO_CACHE (comma-separated names; unset=all). RBEL_DIAGNOSTIC_MACRO_SCOPE_GUARD enables five consumer-identity lookups (`fn`, `if`, `quote`, `let`, `future-frame`) at normal-macro eligibility and all cached expansion paths. This five-name set is incomplete as a safety proof: later audit also requires `id`, `car`, `cdr`, `and`, and `or`, plus full provenance/epoch/freshness rules.

One excluded prime round preceded three serial samples for every variant. ablation.rbel.md has only the two sequence fences; all expectations passed.

|Variant|Field/read ms|Change|Literal two-write ms|Change|
|---|---:|---:|---:|---:|
|Baseline|4.143642|—|3.230642|—|
|and only|4.078367|-1.6%|3.138665|-2.8%|
|or only|4.247758|+2.5%|3.014678|-6.7%|
|case only|4.109504|-0.8%|3.239937|+0.3%|
|fu only|4.071750|-1.7%|3.168163|-1.9%|
|All four|3.477283|-16.1%|2.685070|-16.9%|
|All + five scope guards|3.554417|-14.2%|2.754778|-14.7%|

The gains are not additive across isolated constructors. Five scope checks cost ~70–77 µs per sequence against the unguarded-all build while retaining most of its gain. ablation-summary.json preserves ranges and all three samples; ablation-rows.json includes the prime round; individual text files and ablation.log retain raw outputs.

## Code and limits

initial-probe.patch exactly reproduces the all-enabled component/real screen. selective-scope-probe.patch reproduces the later selector and five-guard ablations. Both apply to 0f24e23 and include a focused test for unchanged tags, fresh and/or/case closures, fresh fu frames/closures, and uncached replacement-macro effects (test.txt).

The probe initializes snapshots in generic startup decoding and lacks a production trust certificate. It must never be merged in this form. In particular, custom decoded images, body/helper mutations, reattachment, lexical syntax consumers, decoded normal-cache entries, and all early/immediate cache paths need explicit policy and regression coverage. The component setups perform public writes before timing, invalidating any revision-zero startup cache entries; startup selector behavior itself is not certified by this ablation.

For a scratch reproduction, archive 0f24e23, apply the chosen patch, and build with the trusted checkout's direnv environment. Run `python3 components.py BASELINE_BINARY PROBE_BINARY` or `python3 ablate.py BASELINE_BINARY SELECTIVE_BINARY` from this artifact directory. These scripts preserve the original fences/call counts and write raw samples plus JSON summaries. Run driver.py from a matching 0f24e23 repository/workflow checkout: `python3 driver.py OUTPUT.json BINARY`. Reproduction writes result files beside these scripts, so use a disposable artifact copy. No production sources were changed by this diagnostic task.
