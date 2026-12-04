# Cold-region split diagnostic

Independent disposable source archive of merged2eaf829. First-stage trace and artifacts in /tmp/rbel-region-cost-diagnostic are preserved unchanged. prepare.py starts with a clean archive, applies the exact reviewed first-stage patch (retained as first-stage.patch), then adds this cold split. cold-split.patch is the complete patch against merged source. No tracked code, candidate or benchmark changes.

Retains the original two-move PTY driver and exact collect/submit functions, phase arming2/3 after inactive adventure load, prefix-only rendered-output parity and report validation. Prefix is separately labeled RBEL_REGION_COLD_SPLIT_V1. control.json is the verified byte copy of PR69's clean original control, SHAe75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234. There is one workflow, not a baseline/candidate benchmark pair.

Cold dependency discovery now has two child intervals: cold_symbol_bindings_globe and cold_dependencies_walk. The original two dependency-walk early-return branches count dependencies_budget_decline and dependencies_bounded_arguments_decline; symbol extraction failure counts cold_symbol_bindings_invalid. No new traversal or node clock. Counts correspond exactly to actual return branches, not inferred nil causes.

Inside existing make_region, substages measure public_region_bridges, lowerer environment/fuel arguments, actual PUBLIC_REGION call, and successful factory assembly/runtime_form. Span::current_stage inherits the true currently active preparation root and makes the active stage its temporal parent. It never creates a new preparation body or relabels a parent as a body. Nested preparations retain ancestry across all calls. Lowerer Result errors are distinguished from Ok(Nil) and other nonpair values, and an already-materialized error String is compared exactly to public-plan-lookup-budget; no extra formatting, exceptions or behavior changes.

All first-stage parent labels and raw intervals remain. Offline sweep validates closure/IDs/containment/LIFO/active ancestry, attributes once to the deepest stage, and preserves unexplained_prepare_body gaps and outside_measured_region. Inclusive sums across nesting are not additive. Distributions are across observed activation intervals in one perturbed trace, not repeated-run benchmark medians or CPU self-times. Error formatting already performed by the original lowerer remains inside the lowerer-call interval.

Authorized invocation (from trusted checkout):

```sh
direnv exec . sh /tmp/rbel-region-cold-split/source/coworkers/rbel-bootstrap/build.sh /tmp/rbel-region-cold-split/rbel

direnv exec . python3 /tmp/rbel-region-cold-split/trace-dungeon.py \
 --binary /tmp/rbel-region-cold-split/rbel --cwd /tmp/rbel-region-cold-split/source \
 --reference-json /tmp/rbel-region-cold-split/control.json \
 --output /tmp/rbel-region-cold-split/run/diagnostic.json

python3 /tmp/rbel-region-cold-split/analyze.py /tmp/rbel-region-cold-split/run/diagnostic.json --output /tmp/rbel-region-cold-split/analysis
python3 /tmp/rbel-region-cold-split/outcomes.py
```

Limits follow the first diagnostic: wall intervals contain timer/recording/scheduling overhead, omit final JSON serialization/report printing/prompt drawing, and do not isolate earlier public guard work or post-root local destruction. The actual original behavior and workload remain authoritative. No optimization is selected by these measurements. See status/metadata and raw output for completed run results once available.

## Completed one-workflow trace

Build and driver exit0 through direnv, analyzerexit0 after CPU release. No fixture/runtime repair or extra workflow. Exact source/submission/output parity, zero providers, exactly two closed valid reports. Temporal containment/LIFO/active ancestry and each stage's actual preparation root inheritance all validate. First trace unchanged. Actual binary hash in STATUS.json; frozen source digests verified unchanged. Full raw stdout/JSON, build/patch logs and reference retained.

Bell/exit aggregate intervals (one perturbed trace): symbol_bindings(globe)47calls2.458875/2.476921ms; dependencies walk47calls5.052420/5.071954ms. All26 walk declines are the exact2048-node budget branch, costing3.599627/3.635579ms;21 walks complete costing1.452793/1.436375ms. No bounded-malformed argument or symbol-bindings failure observed.

PUBLIC_REGION21calls6.961166/6.926499ms. Nineteen successful Nil declines cost6.733625/6.700083ms;2 successful lowered values cost.227541/.226416ms. Zero Result errors, including zero exact lookup-budget errors. Therefore error formatting is not supported as the cause of these observed lowerer declines. public_region_bridges21calls.701123/.702706ms, lowerer arguments.127165/.123666ms, factory assembly/runtime_form2calls.026000/.026667ms. The outer cold_bel_lowering residual .254962/.255921ms stays attributed to its parent, including interstage/cloning/destruction and instrumentation overhead; it is not assigned to a guessed leaf. The existing canonical bridge filter12calls/924rows costs.267081/.265499ms.

Activation distributions (inclusive intervals within this one trace, not repeated-run medians): globe extraction median.051959/.052125ms, max.060500/.061959; budget-declined walk median.135500/.135792ms, max.201125/.201666; Nil-lowerer decline median.403583/.374333ms, max.743125/.719625. Full min/median/nearest-rank p95/max by stage/outcome in analysis/distributions.tsv and JSON. Inputs differ by activation; these distributions cannot imply steady-state speedups.

All first-stage labels, explicit prepare_body gaps, full-phase outside attribution and nested raw intervals remain in analysis/summary.tsv/json, raw-events.json and intervals.json. Outcomes distinguish counted branch facts from generic early-return labels. No per-node clocks, runtime/candidate/official benchmark changes or optimization selected.
