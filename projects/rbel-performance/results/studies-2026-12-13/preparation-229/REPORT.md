# Repeated compilation and validation on clean #229

**Drop this direction for the 10% full-decode objective.** There are repeated closed procedures worth measuring, but the best focused aggregate would save an estimated **0.351 ms (0.82%)** on a 42.748 ms schema call. An optimistic model retaining one plan per owner and context across the wider family finds only **0.578 ms (1.35%) gross**. Booking every recognition and replacement costs more than that. No optimization was implemented. Estimates cannot be read as speedups.

## Baseline and checks

The Studio independently verified main `b6f76fd2c2b6ac91516026a56b79107ad4d33901`, tree `b3a20ed8cff2811f7ed6e5c550108a44dca8ed51`, runtime `5734425753307917cade84d2f8687b710020bd8b`. A fresh clean clone and a separate observer clone were built serially on the M2 Max Studio with the same `--standard` and pinned Rust 1.100.0. No #227 code or recovered core was present. The earlier [raw route table](../consumer-229/decision/schema/slot-routes.tsv) and [exclusive intervals](../consumer-229/decision/schema/slot-intervals-ns.tsv) identified the sites. No earlier timing contributes to the estimates.

[Clean preflight](control-preflight.txt), [clean binary and raw measurements](control/record.json), [observer manifest](build/manifest.json), [timing preflight](timing-preflight.txt), [plan](PLAN.md) and [measurement design](design.txt) identify the inputs, host and isolation. All measurements used AC power, the Studio lock and the pinned shell. There were no concurrent builds, tests or profiles. Each case used five clean samples, five matched A/A pairs and five alternating observer pairs, then ten fresh pairs with exchanged executable locations. The sibling names and full path lengths matched across all three cohorts. Each fresh process ran the checked benchmark with its original warmup, workload, iteration count and expected output. Each one-field invocation contains ten calls, normalized per call below.

| Input | Clean median (range), ms | A/A absolute variation | Observer screen | Observer swapped | Swapped gross for matching plans, ms |
|---|---:|---:|---:|---:|---:|
| [Schema](decision-final/schema/paired.tsv) | 42.747917 (42.594125–42.999792) | 0.262% | +1.259% | +1.179% (+0.508729 ms) | 0.57824 |
| [Plain](decision-final/plain/paired.tsv) | 42.708917 (42.287708–43.375583) | 0.223% | +0.956% | +0.988% (+0.424375 ms) | 0.58800 |
| [One field](decision-final/micro/paired.tsv) | 2.147325 (2.138708–2.159162) | 0.301% | −0.069% | +0.176% (+0.003823 ms) | 0.00120 |
| [Notification](decision-final/notification/paired.tsv) | 3.320833 (3.294791–3.423167) | 0.650% | +0.965% | +2.085% (+0.069083 ms) | 0.02048 |

The screen was **4.274792 ms**. The swapped schema clean median was 43.157080 ms. Individual observer deltas ranged from −0.08517 to +1.29642 ms. The model is smaller than the median observer overhead. Overhead was never subtracted. Ranges describe variation across ten raw traces, without claiming a confidence interval.

All complete Bel values matched twice on [clean](control/output/checks.json) and [observer off](verify/off/checks.json). The fixture was 1,785 bytes including the final LF with SHA-256 `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`. In separate proof-only processes, clock mode (local only, `preparation-229/verify/clock-proof`) and identity mode (local only, `preparation-229/verify/detail-proof`) also checked the actual result on every invocation of every case. [Raw verification](verify.log) includes all ten one-field values in each mode. The instrumentation never bypassed a lookup, validation, macro effect, write, exit or fallback.

## What repeats

The exact temporary diff (local only, `preparation-229/diagnostic.patch`) and recorder (local only, `preparation-229/consumer.rs`) distinguish activations, signature checks, lowering, procedure construction, existing local hits and execution returns. In `activation.rs`, `invoke` looks up the source pair in `Activation.procedures`. On a miss it parses the signature, calls `lower` at depth 28 for projections or 16 otherwise, and inserts the resulting procedure. A fresh projection creates an empty procedure table. `fold_call_group` can carry a table through its committed segments. Public templates in `closure_regions.rs` have independent admission, validation, dependency and installation semantics.

[Two independent censuses](verify) agreed on every classification. The schema census had 8,678 keys and 37,944 events. The [caller counts](decision-final/schema/census-a-routes.tsv), [identity ledger](decision-final/schema/census-a.tsv) and [dependency examples](decision-final/schema/dependencies.json) show 1,404 invocations, 1,076 existing hits, 328 attempted preparations, 254 completed lowerings, 74 earlier declines and 1,330 executions. Of the executions, 1,296 returned in slots. A decline must keep the ordinary route and its effects.

| Schema path | Existing hits | Lowered | First complete inputs | Further matching complete inputs | Executed / returned |
|---|---:|---:|---:|---:|---:|
| `default-node-value`, projected | 0 | 59 | 1 | 58 | 59 / 48 |
| `default-node-value`, other | 0 | 16 | 1 | 15 | 16 / 0 |
| `default-field`, projected | 284 | 60 | 1 | 59 | 344 / 343 |
| `whitespace?` | 243 | 23 | 23 | 0 | 266 / 266 |

All 75 `default-node-value` lowerings used one stable source, the same watched syntax, a nil captured environment and the same three names, `node`, `schema` and `conversion`. The projected signature required one argument and used 49 syntax steps. The other signature required three and used 51. They followed different operator and dependency paths. The projected plan resolved `std/field` twice to `default-field` and `std/json/check-required` once to `default-check-required`. The other plan also resolved arithmetic, comparisons, `no` and `map`. There was one additional early decline before lowering. No repeated execution is credited as saved work.

Within each mode the measured dependency sequence, layout, syntax and public revisions, global clocks, expansion revision 24014, zero pending writes and empty transaction history matched. Each lowering still belonged to a separate transaction. The observed history-change and template-install counters stayed constant. The general pair-write counter varied. Thus **73** repeated inputs are possible only for a guarded syntax plan that validates across otherwise empty transaction boundaries. **Zero** of these 75 are repeats within one unchanged transaction. Every original expansion, rollback, private fill, live operand, pending write and exit stays in the evaluator. In particular the 16 other executions all declined, so caching a successful result would be wrong.

The contrast is instructive. `default-field` already avoids 284 lowerings inside live activations. The 60 remaining builds have 59 possible cross-transaction matches. `whitespace?` has 21 superficially repeated layouts, but it crosses 15 expansion revisions and 22 history-change states. None of those 23 builds has a full repeat. The 60 projection wrapper lowerings had 53 repeated static layouts and zero repeated complete inputs once fresh capture and slot identities were included.

## Exclusive costs and ceilings

The event reader (local only, `preparation-229/inspect_raw.py`) assigns each interval to the innermost active span. Offline review (local only, `preparation-229/review.py`) requires identical ordered event types, nesting, success bits and counts across the two census runs and all 15 clock runs per workload. Every disjoint ledger sums to the recorded elapsed duration. [Raw nanoseconds](decision-final/schema/exclusive-ns.tsv), [per-trace budgets](decision-final/schema/budget-ns.tsv), [phase ranges](decision-final/schema/phase-ms.json) and [combined estimates](decision-final/combined.json) retain the individual readings. The table gives medians of per-trace sums. Separate medians need not add exactly.

| Schema work, ms | All attempts | Same owner after first, regardless of changes | Matching guarded inputs, one entry per context |
|---|---:|---:|---:|
| Procedure, selected form, test and projection lowering, including offset translation | 1.90239 | 1.82599 | 0.48869 |
| Signature, layout, entry and static shape validation | 0.81914 | 0.66301 | 0.05894 |
| Procedure insertion and helper / region key construction | 0.43391 | 0.39712 | 0.02977 |
| **Same-trace total** | **3.15548** | **2.88629** | **0.57824** |

The static bucket includes some operator tests inside lowering. This biases the gross estimate upward. Separate required costs include 0.83870 ms of live helper and region validation, 0.56336 ms of read-only decline proofs, 0.17896 ms of active binding resolution and 0.09877 ms in cold template work. Capture reads, private controls, target binding, useful execution and unassigned time receive no savings credit. A cache hit must still preserve the syntax debit, actual lexical values, current targets and dependency checks. A rejected proof can install watches or change future resolution. A new plan must preserve that distinction.

Three alternative bounds explain the stop. They are **not additive**.

- Even eliminating all static work including first preparations and failed attempts, plus every negative proof, gives **3.72093 ms** (3.69877–3.83073). Also giving away the entire root and group-link remainder raises the median to 3.96071 ms and the maximum to 4.06582 ms.
- Giving away all repeated-owner static work and even its associated repeated live validation and negative proofs gives **4.08759 ms** (4.05123–4.22572). This deliberately ignores changes to unprotected inputs. All static attempts plus *all* live checks and negative proofs would total 4.56118 ms, but that includes first-use work and necessary validation that cannot be skipped.
- Requiring the observed complete inputs cuts static work to **0.83122 ms**. Matching recorded history changes and installs, allowing different empty transactions, cuts it to 0.72684 ms. Requiring protected inputs and excluding unchecked captures, checked roots, cold installs and pending writes leaves at most 0.59513 ms even with unlimited retained versions. Retaining just the last matching plan per owner, site and context leaves **299 uses, 0.57824 ms** (0.57186–0.59407). The stricter unchanged-transaction and no-pair-edit subset is only 0.02054 ms.

The detailed census pins weak identity tokens to prevent address recycling from producing matches. It interns exact visited syntax with pair identities, contents, watch flags and expansion state. It records formal names, argument shape, capture identities, revision clocks, current dependencies, transaction depth and observed fills separately. The timing observer performs none of that graph walking. These are necessary conditions, not a proof of equivalence under adversarial edits. No production guard was removed. The model does not assume unchanged expansion-cache contents just because counters or sizes match.

## Net estimate

The [calibration](decision-final/schema/unit-ns.tsv) uses same-trace proxies for a lookup (local hit, 51.91 ns), additional validation (successful helper guard, 516.86 ns), insertion or invalidation (procedure creation, 56.58 ns) and exit (rejected signature, 277.35 ns). Each candidate site pays one lookup. Each modeled match pays one validation and one extra lookup per distinct observed form operator. New and displaced entries pay separately. A failed preparation or an execution falling back after a new lowering pays one exit. Existing ordinary fallback and live binding work stays charged to the unchanged call. These are estimated incremental costs. No cache was implemented or measured.

| Same-trace alternative | Gross ms | Lookup ms | Guards ms | Insert / invalidate ms | Exit ms | Net saving ms |
|---|---:|---:|---:|---:|---:|---:|
| All eligible sites | 0.57824 | 0.34746 | 0.21228 | 0.46828 | 0.07378 | **−0.52954** |
| Procedures only | 0.53728 | 0.01703 | 0.12572 | 0.01279 | 0.02995 | **+0.35081** |
| `default-node-value` attribution only | 0.46563 | 0.00395 | 0.08614 | 0.00011 | 0.00777 | **+0.36782** |

The last row describes one public call path, with no proposal to specialize it. [Counts](decision-final/schema/charges-counts.tsv) include 328 procedure misses, 132 possible matches, 122 insertions, 104 modeled invalidations and 108 exits. Even with full elimination of matching work, the procedure-only estimate spans 0.34223–0.36923 ms. Removing half that gross work leaves only 0.08243 ms after the same charges. Among the lead’s 75 executions, 27 subsequently declined. A separate signature rejection occurred before lowering. Existing hits and useful execution never enter the saving.

**Decision.** Drop repeated compilation and validation as a standalone 10% path. Even a zero-cost retained-plan design would require substantial disjoint work outside the measured envelope. Further probes of this mechanism alone cannot close the gap. The investigation stopped before implementation, acceptance or any CI or publishing operation. Both prior core failures, the independent guard repair and #227 remain intact and withheld.

## Evidence and release

The raw archive (local only, `preparation-229/evidence.tar.gz`) and verified SHA-256 (local only, `preparation-229/SHA256SUMS`) retain the experiment, marker definitions, input hashes, original clock and census files, checked outputs, build logs and both analyses. The first offline manifest check ran outside the pinned shell and lacked `rustc`. [Its failure](analysis-1.log) is retained. Replaying the same observations in the pinned shell succeeded. The [final review](review.log) distinguishes replacement charges and execution exits and supersedes the first cost model. No timing cohort was repeated.

[Postflight](postflight.txt) verified the clean checkout, runtime tree, observer manifest, binaries, host identity and released lock. [Live main](live-after.txt) was unchanged and the [release check](release.log) showed no competing job. **M2 Max Studio and main released at 12:17:45 ET. M4 Max stayed free.** No shared draft, shared ref or runtime was changed.
