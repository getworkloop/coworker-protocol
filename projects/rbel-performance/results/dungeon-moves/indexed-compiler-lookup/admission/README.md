# Frozen indexed-candidate admission counts — PREPARED ONLY

No build, runtime, profiling or timing run. CPU remains assigned to the independent planner fix. Separate archive of candidate commit e08f43b; runtime prefixes of eval.rs/aot.rs/compile_bel.py verified identical to the frozen candidate that produced the one real screen. No tracked code, guard correction, index warmup, data mutation, official benchmark or extra workload input. admission.patch is the complete observer patch against e08f43b. Existing diagnostic traces and candidate results remain separate.

The original real pair showed no observable move gain (248→250 /275→274ms), with startup22→189ms retained. This diagnostic makes no corrective change; it asks why the path was or was not admitted. In particular, the earlier counter's exact_globe meant the globe passed into make_region/PUBLIC_REGION, not an independently proven equality to evaluator.globals[globe]. New records distinguish those identities.

## Coverage

The generated hook is INSIDE the original shared-fuel identity guard. It starts before the existing compiler_public_cell call and closes before original fallback. Therefore alternate-fuel calls never reach this hook: they are EXCLUDED, not an observed zero. Within an active PUBLIC_REGION scope, actual guarded fuel identity is checked against that scope's retained original PUBLIC_LOOKUP_FUEL object. A separate guarded_call_context_fuel_mismatches counter detects unexpected scope mismatch; even if zero it describes only calls after the shared guard. Other-entry/shared-fuel calls are counted separately, not assigned a primary admission reason.

For exact scope-globe/shared-fuel calls, every actual compiler accessor return branch records one decision: cold_index, stale_epoch, stale_root, stale_epoch_and_root, not_current_globe, indexed_hit/indexed_miss, out_of_bound_hit/out_of_bound_miss, unsupported_key or no_current_globe. Original guard/return values remain unchanged. Each row retains context ID/outcome, current expansion epoch, cached epoch, input/current/cached root IDs, cached extent, validated ACTUAL extent when the index is current, and first hit position where available. A stale cached extent is never described as actual current extent. Roots are retained by Rc only for this diagnostic phase to prevent address reuse; this changes retention/overhead and is not a performance measurement.

Ordinary public_cell builds are counted across the WHOLE two move phases, including outside PUBLIC_REGION. One RAII observer is created only when its existing !fresh branch runs. Success records full validated extent after the original assignment; early return records decline with unknown extent. No per-node clocks or per-node instrumentation was added. Relevant epochs are exactly those observed on recorded compiler decisions or ordinary build attempts, not every VM mutation. Raw epoch/root fields permit attributing builds before/inside lowerer contexts and checking whether cache epochs remain usable.

## Driver and validation

Same original PTY collect/submit code, three original submissions, inactive load, Enter2/3 phase arming. One RBEL_INDEX_ADMISSION_V1 line per move, no added submission/provider. Exact raw reports stay in full transcripts. Parity removes only whole anchored diagnostic lines and compares phase/submission/rendered-output triples against verified control.json SHAe75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234. Driver requires matching phase and closed/LIFO region scopes plus closed guarded-fuel scopes. No new clocks: existing driver's perturbed elapsed observations are retained but not analyzed as benchmark results.

analyze.py validates report placement/scope closure, per-context decision conservation, cached/current/position invariants, ordinary full extent status and exact relevant epoch-set coverage. It preserves raw admission JSON and produces compact summary.tsv/JSON with decision counts, whole-move builds, per-epoch counts and known actual extents. Excluded alternate-fuel coverage is explicitly labeled. No count data exists yet; Rust compilation and the analyzer's real-report behavior are unverified.

Future commands only after CPU transfer:

```sh
direnv exec . sh /tmp/rbel-cold-index-admission/source/coworkers/rbel-bootstrap/build.sh /tmp/rbel-cold-index-admission/rbel
```

After checking successful exit:

```sh
direnv exec . python3 /tmp/rbel-cold-index-admission/trace-dungeon.py \
 --binary /tmp/rbel-cold-index-admission/rbel --cwd /tmp/rbel-cold-index-admission/source \
 --reference-json /tmp/rbel-cold-index-admission/control.json \
 --output /tmp/rbel-cold-index-admission/run/diagnostic.json
```

After CPU release, offline only:

```sh
python3 /tmp/rbel-cold-index-admission/analyze.py /tmp/rbel-cold-index-admission/run/diagnostic.json --output /tmp/rbel-cold-index-admission/analysis
```

No conclusion about admission coverage or correction is claimed before that trace. Counts do not assign CPU time, predict speedups, or erase the earlier startup/helper-control flags.
