# Evaluator reentry on the retained #229 Studio traces

**Stop before implementation.** The same bootstrap parameter binder runs in both places, but most gaps do not contain a new machine entry. The directly relevant execution boundaries occupy **1.369 ms** across the schema call. Even including mixed cleanup and control work, the generous envelope reaches **2.580 ms** against a paired clean median of **43.673 ms**. The 10% screen is **4.367 ms** on that clock.

All evidence is offline. The only source revision used is `b6f76fd2c2b6ac91516026a56b79107ad4d33901`. The standard Studio executable was `3a2ce6ac94d556429a289a827a9477403f4b796b692017a9f462a641c1615e85`. I verified the original archive (local only, `consumer-229/evidence.tar.gz`) and 385 saved files against its contents. The [input record](inputs.json) includes source digests. The [saved result checks](proof.tsv) cover the complete 1,785-byte schema and plain values, one field and notification for clean and observed binaries. No fresh run, live ref, host reservation or source change.

## Reconciliation

On the sparse clock, the strategy estimate uses the gap from one outermost kept span’s close to the next outermost open, retaining a gap if it contains at least one `.boot-fallback`. The [previous partition](../numeric-230/audit/schema/regions.tsv) instead classified adjacent anchors, including operation start. I reused the [original interval labels](../numeric-230/audit/schema/windows.tsv) without selecting new traversal, number or consumer windows. All medians below come from 15 per-trace unions. A batch of ten one-field calls is divided once. Units are ms per call.

| Sparse observation | Schema | Plain | One field | Notification |
|---|---:|---:|---:|---:|
| Between outer spans | 7.4389 | 7.3227 | 0.7321 | 0.9369 |
| Within one operation | 7.4389 | 7.3227 | 0.6617 | 0.9369 |
| All adjacent gaps with marker, including operation entry | 7.5226 | 7.4040 | 0.7389 | 1.0240 |
| Residual fallback under the prior partition | 5.0568 | 4.9743 | 0.6993 | 0.9877 |
| Residual grouped execution | 10.5756 | 10.5468 | 0 | 0.4504 |

- Schema has **1,104** between-span gaps (7.2244–7.5778 ms) and 5,722 markers. Initial entry from `.start` to `leaf` contributes one more gap and marker, median 0.0840 ms. Its registered label alternates between `bel` and `bootstrap-evaluator`. The resulting 1,105 gaps partition into 705 residual, 285 in conversions, 18 scanner/transition and 97 in other selected predicate paths. Their medians are 5.0568, 1.6821, 0.2872 and 0.4803 ms. The union is computed before medians.
- In one field, the strategy’s 919 batch gaps include nine transitions across operation boundaries, 0.0698 ms per call. Removing them leaves 910 gaps. The adjacent-anchor method includes all ten starts and separates the preceding return and inter-call time. All other cases have one call per observation.
- **1,032 of the 1,104 schema gaps contain no nested run** (5.3410 ms). In the remaining 72 (2.1015 ms), each new machine originates inside `eval_step`. There are 43 unregistered entries associated with pattern expansion, five `rbel/expand-set` entries and 24 already compiled `list` calls. The 48 fallback entries and 736 later bootstrap calls in these machines account for 784 markers. The other 4,938 are on the original machine, including 1,024 immediately following a completed plan. Context time includes the actual work. It is never charged to the marker.

## What the records identify

Source locations below are in `coworkers/rbel-bootstrap` at the pinned revision. The recording diff (local only, `consumer-229/diagnostic.patch`) defines the event boundaries.

`activation.rs` 500–518 and 770–784 direct protected `in` and `rev` calls through `Code::Bridge`. `call_group.rs` 298–319 handles prefix helpers. `library.rs` 1138–1153 also enters `Evaluator::call` with a default caller scope. The compiled primitive path at `aot.rs` 6418–6428 can invoke `applyprim`. `activation.rs` 611–621 handles actual assignment and revision checks. These paths share a machine boundary while retaining different work.

In `base.rs` 2675–2722 the atomic shortcut may finish before a new machine. Otherwise `run_step` saves source and private scan state, clones the incoming scope, creates a machine, runs it and restores state. In `run_machine` 2744–2755 and 2801–3001, many `Step::Call` operations can follow on the same machine. A `boot` span represents one closure dispatch. Its end can precede the evaluation of the body.

The fallback marker follows the futures, special cases, accumulator and plan paths. It means control reached the general closure path. The marker precedes the captured lexical clone and `bind_parameters` (2654–2673). Zero arguments with nil parameters bypass binding. Other calls must enforce arity, shadowing and rest-list construction. Program validation, possible template execution and scope installation follow. `Scope` already has two inline cells (eval.rs 168–204). A unique machine scope can already be reused. The 503 additional binds under `handoff.rs` 655–666 install real branch parameters observable by later expansion. They are classified separately.

**Schema event inventory.** Of 35,120 bootstrap closure dispatches, 20,729 delivered a plan, 221 took another early route and **14,170** reached fallback. Of those, 13,713 bound arguments and 457 bypassed the binder. The disjoint origins are one operation root, 3,164 first closures in nested machines, 1,213 immediately following a plan on the same machine and 9,792 other steps. The last category contains 5,447 after evaluation, 4,333 after resume and 12 after other closure dispatch. Adjacency to a completed plan is a generous classification. It does not prove a direct source-level call.

Of the 14,170 fallbacks, 13,746 show only the two future probes before the marker. A further 149 entered literal dispatch and location checking (98 closures, 51 primitives), 87 showed a location probe, 116 showed resume events, and the remaining 72 showed prefix, source adapter, setup or apply probes. For example, two-argument `get` under library execution delivered a plan 140 times and reached fallback 302 times. The generated rule in `compile_bel.py` 1077–1095 and 2108 admits arity two but tests the actual key, comparison and table. The data cannot assign an individual miss to the key shape, absence of a plan, owner/dependency mismatch, depth or a dynamic decline. `aot.rs` 74–80 and `base.rs` 2930–2954 distinguish those gates. A FastLibrary nil result, an unsuccessful group and this marker are separate events.

**Grouped execution.** Of 3,767 nested machines, 1,662 were under a group. Their first closures split into 1,570 fallback, 91 plan completions and one other early return. The group's 4,279 fallback markers include 575 under deeper prepare or public-code spans. The exclusive group has 3,704, of which 231 belong to the previous scanner region. The residual 10.576 ms therefore contains **3,473 markers**, with 1,271 new entries, 151 adjacent plan transfers and 2,051 other steps.

While a grouped string procedure was active, the trace contains 1,159 nested entries. The inventory includes 525 unidentified unary entries directly from execute, 91 each for `rev`, `applyprim`, a committed assignment helper, preparation, public code and a nested compiled `list`, plus 88 supplied-predicate entries. Preserve useful character handling, callbacks, pending writes and original values. Even an envelope including all string-context entries and direct post-marker transfers is **0.447 ms** on the detailed clock. This is already included in the full-call calculation.

## Timing and costs

The analysis (local only, `reentry-229/paths.py`) matches ordered events by operation, machine opening and actual return, active execute, closure registration within each process, arity and recorded frame count. The latter is distinct from evaluator depth. All detailed tag streams, counters and arities align across five initial and ten swapped observations. There are [567 changing schema labels](aliases.tsv), all excluded from the named subset. Unregistered targets remain unknown. Repeated target and arity never establish repeated operand or lexical identity.

The detailed clock owns the following sums. Each selected interval has a unique owner. The machine edges cover `run` to `vm`, first dispatch and the final child’s close through `vm` and `run` return. Direct setup consists of marker to binder plus the binder itself for the first fallback in a new machine or a fallback immediately after plan delivery. The marker-to-binder interval includes the lexical clone and undifferentiated checks. Nested body execution, other child calls and pre-marker helper checks are excluded. The independent recheck (local only, `reentry-229/recheck.py`) reconstructs the same unions from the recorded returns.

| Schema scope | Median ms | Treatment |
|---|---:|---|
| All nested machine edges | 0.727 | Includes restoration and already successful paths |
| Direct setup | 0.612 | 0.142 before binding and 0.470 in binder |
| Adjacent plan transfer interval | 0.030 | Includes any required transfer |
| Disjoint union above | **1.369** | 1.338–1.399 |
| Direct envelope with cleanup and mixed post-binding work | **2.580** | 2.528–2.641, paired median 5.93% |
| Extending that envelope to all later nested fallback setups | **3.762** | 3.671–3.845, paired median 8.62% |

The last two rows overstate the opportunity by including checks, template handling, real binding, recycling and other necessary work. The direct envelope is 2.556 ms in the first placement and 2.596 ms swapped, 2.577 ms AB and 2.592 ms BA. Broadest observed paired fraction is 8.81%. A separate alternative counting even the clone/bind intervals for all bootstrap fallbacks across the call plus nested edges and immediate plan links is 2.385 ms. These are overlapping sensitivity tests.

The detailed direct envelope attributes **0.689 ms** to residual fallback and **0.744 ms** to residual grouped work. The independent slot clock sees **0.128 ms** and **0.106 ms** respectively in their direct binder frames. Across the whole call it measures 0.417 ms for direct binders, 1.015 ms for all fallback binders and 1.112 ms for all bootstrap binders including handoffs. These are corroborating measurements of overlapping work. No elapsed times are added across clocks.

### Single mechanism tested on paper

A guarded borrowed parameter frame would defer constructing an owned scope until escape, reentry or a side exit. The best identified opportunities are registered calls from execute, binding selection and library code into `cons`, `get`, `in`, `rev`, `len` and `rbel/whole-drop`. Of 1,485 prospective calls, 1,335 fell through and bound, 512 grouped and 823 elsewhere. Of these, 1,320 repeat a registered target and shape in their operation. The binder allocated 2,807 pairs at 844 entries, leaving 491 without observed binder allocation. No pair or lexical binding is proved redundant. The 491 alone have a generous 0.207 ms envelope. All identified machine edges plus first setup cost **0.459 ms** (0.451–0.468). Even including mixed retirement gives only 0.570 ms.

For sensitivity, assume 90% admission at the fallback sites, half of entry and setup removed, and materialization on 10% of admitted entries. Same-trace proxies charge one short branch check per prospective call and per accepted return, one extra dispatch per miss, an exit per hit and actual mean setup for materialization. Schema admission costs 0.082 ms, rechecks 0.066, misses 0.007, materialization 0.014 and exits 0.031. Median gross 0.207 ms and cost 0.199 ms give **0.006 ms net** per trace (−0.003 to +0.012). This is indistinguishable from noise. Rates are assumptions. More expensive dependency checks and invalidations could make the result worse. Even a free 50% removal without misses or added costs would save only 0.230 ms.

| Case | Paired detailed clean ms | Named setup and edges ms | Direct envelope ms | Broad envelope ms | Independent slot direct binds ms | Modeled net ms |
|---|---:|---:|---:|---:|---:|---:|
| Schema | 43.673 | 0.459 | 2.580 | 3.762 | 0.417 | +0.006 |
| Plain | 43.453 | 0.458 | 2.583 | 3.746 | 0.415 | +0.005 |
| One field | 2.208 | 0.013 | 0.119 | 0.152 | 0.021 | −0.001 |
| Notification | 3.368 | 0.027 | 0.190 | 0.241 | 0.032 | −0.001 |

Schema paired clean medians are 43.4615 ms for sparse, 43.6728 ms for detailed and 43.9048 ms for slots. Their observer overhead medians were 2.91%, 38.03% and 4.42%. Clean schema A/A was 0.348%. Detailed overhead ranged from 35.32% to 40.66%. The bounds apply to the selected observed intervals only. Uniform scaling to the clean duration gives 1.869 ms for the direct envelope, but distortion need not be uniform. The clocks cannot establish a positive net speedup. All ranges are observed extrema.

**Only missing observation for finer attribution.** A low-overhead per-entry record with the actual plan outcome, paired scope ownership and escape information, and exclusive timestamps for clone, parameter installation, return and necessary materialization. The current records cannot split those costs further.

Preserve live bindings and identity, lexical capture, rest cells, source and expansion history, callback order, writes, errors, continuations and native/Wasm parity. No reordering or replay on fallback. No gate changes. Both hosts and main remain released. All previous holds and the fraction-addition review remain in force.

[Cross-case table](comparison.tsv) · [Schema entry inventory](results/schema/entries.tsv) · [Fallback signals](results/schema/signals.tsv) · [Gap reconciliation](results/schema/sparse-summary.tsv) · [Detailed clock](results/schema/detailed-summary.tsv) · [Slot clock](results/schema/slot-summary.tsv) · [Cost model](results/schema/model-summary.tsv) · [Plain](results/plain) · [One field](results/micro) · [Notification](results/notification)
