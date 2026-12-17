# Prepared authorization components — NOT RUN

Disposable archive pinned merged 2eaf829. No production/worktree edits, builds or measurements. `prepare.py` generates `authorize.rbel.md` and its archive-relative copy. The setup loads the exact same fresh Dungeon graph used by the official graph suite and opens the original you-rbel-session then GM person-backed sessions, in the unchanged Dungeon order. The real grant rows come from the original graph configuration, never synthetic grants installed by rebinding.

Sixteen cases use calls=20, timing=closure and both canonical benchmark dynamic frames: lock t and err `(fn (message) 'caught)`. For each actor (gm/you), the full original cwr/demo-authorize read-resource path checks the returned actor and original graph identity, returning `(gm t)` or `(you t)`; it includes the necessary result inspection in timing, like the original graph diagnostic identity check. This is a component, not a replay of each live operation or a replacement real workflow.

Smaller controls time the exact three-field destructuring predicate `(fn ((ref grantee operations)) (and (id actor grantee) (mem ref grants) (mem operation operations)))`: a some traversal with callback created in-call, some with prepared callback, direct matching-row invocation of that same callback, and its three same-input comparisons. Two further real-row controls use the first roller row (actor rejection) and GM read-receipt row (actor matches, grant ref rejection). Prepared closures/rows/operations/grant-list operands are all created outside timing. The some controls identity-check their original returned row suffix against an independently prepared suffix (four cdr steps for GM, two for you), including its fixed expected first ref checked outside timing; the timed id check is explicit. Direct predicate/comparison components retain their original tail results: `(read-resource)` or `(gm-read-grant)`/`(you-read-grant)`, not normalized t. Independent setup assertions check actual accepted/negative row shapes before any clocks.

The inline some control isolates the predicate/traversal portion: actor/grants/operation lexical setup is included in each timed invocation; graph/session construction and original session resolution are excluded. The prepared predicate control excludes callback construction. It captures the same actor/operation/grants values, but its lexical environment is a reduced diagnostic environment; the full authorization case remains the authoritative original function. Cases are inclusive and not additive self-times. The fresh graph has checkpoint zero and real original grant ordering; no claim that it has the post-move live storage/session-list shape. The two sessions are opened in the original Dungeon order, leaving the GM entry first. The official session-binding case already covers its own fresh-GM configuration and is not duplicated here.

Source provenance: cwr/runtime.rbel.md demo-authorize (original path and predicate), pack.rbel.md required-grants (actual ordering/operations), graph-read-phases diagnostic and official benchmark-graph setup. No arbitrary full-path literal comparison controls were added.

Only after CPU permission, invoke from the trusted checkout:

```sh
direnv exec . python3 /tmp/rbel-dungeon-authorize-probes/run.py \
 --binary /tmp/rbel-len-source-replay/rbel \
 --output /tmp/rbel-dungeon-authorize-probes/results --samples 3
```

The existing harness verifies all complete expectations outside the clock. The runner records actual binary/fixture hashes, environment and all raw stdout/stderr/status, stops on failed expectations, and summarizes per-case medians/min/max. It has only been syntax-parsed, never executed. If setup fails, preserve failure before correcting genuine fixture issues. Setup is new diagnostic code and is not yet behavior-validated. No performance claim exists.

Static source review corrected initial unrun some expectations: PG some returns a list suffix, whereas the captured predicate returns the mem tail `(read-resource)`. No failed runtime was hidden; the fixture has never run. The actual player integration is you-rbel-session, verified at invocation-dungeon-crawler.rbel.md open-dungeon; GM remains gm-person-integration. The caught handler is the canonical diagnostic/benchmark error frame, not a claim that user-facing code uses that literal handler.

## Preserved preflight correction

Initial sample1 failed before any timed output: `unbound symbol: dyn`. Raw results/ and failed-original-closure-mode.rbel.md retain it. benchmark.rs timing=closure dispatches via private evaluator.call, while dyn is public Bel syntax. Corrected only header timing mode to default eval, matching measured public find-predicate/official dynamic cases. Original expressions, operands, dynamic frames, calls and expectations unchanged. All global/graph/row preparation remains outside timing; public expression evaluation itself is included. Final samples use results-public-eval/. No performance claim uses the failed mode.

## Completed baseline (three samples)

All16 expected results passed in each of three corrected public-eval samples. Full authorize GM median2.681265ms range2.676746–2.705854; you2.663581ms range2.653783–2.665013. These two exceed1ms and support considering an official full authorization case; smaller controls all stay below1ms. See results-public-eval/summary.tsv for all controls. No callback-construction bottleneck demonstrated: inline/prepared some ~.62/.64ms GM and .61/.62ms you. Direct accepted predicate ~.370ms; actual mismatches ~.356/.363ms. Different public expressions and compiler routes have different wrapper costs, so these are not additive self-times. No optimization selected.
