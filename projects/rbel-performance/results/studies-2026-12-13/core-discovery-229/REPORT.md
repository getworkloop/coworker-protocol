# Constructor and rest recovery on #229

**Preserve the exact core arm for later verification. Keep #227 withheld.** The smaller arm saved **3.193604 ms (9.6824%)** on the complete schema-checked call against freshly built main. The 5- and 25-character concatenation repeats changed by less than 1% against main at both original path lengths. No repeat for core against either reference crossed the material rule in the 65-case document. There is a consistent 5.53–6.32% cumulative concatenation cost against frozen #213. The fresh joined control reproduced the direction of the historic failure but fell short of its magnitude. The source of that difference remains uncertain. This is a reason for a future independent verification run, with all earlier gates intact.

## Whole public decode

Five grouped A/A comparisons had 1.8366% median absolute variation, setting a 3.68% improvement floor. The unchanged 1,785-byte response includes the final LF. Both the checked schema and plain result, and the one-field result, matched in two additional calls apiece on [main](decode/main-output/checks.json), [repair](decode/fixed-output/checks.json) and [core](decode/core-output/checks.json). Schema uses the complete checked benchmark once per warmed process. One field uses its existing ten calls per operation sample. Plain was measured on clean main and checked for equality across the three arms.

| Main → core on schema | Screen | Fresh swapped repeat |
|---|---:|---:|
| Groups of three pairs won | 5/5 | 10/10 |
| Median paired saving | 3.772334 ms | 3.193604 ms |
| Median paired improvement | 10.9032% | 9.6824% |
| Main median | 33.400000 ms | 33.393062 ms |
| Core median | 29.841042 ms | 29.947646 ms |
| Main range | 32.471417–35.112000 ms | 32.296583–34.519792 ms |
| Core range | 28.892709–32.642375 ms | 28.475833–32.018792 ms |

Every swapped pair favored core, including all 15 AB and 15 BA. The paired main arm was about 3.6% above the five-run refresh median. Use the paired changes for attribution. Subtracting separately measured medians would overstate the paired saving. This remains well above the 10 ms and 1 ms goals.

### Attribution and one field

[Raw pairs](decode) and [replay](decode/replay/focus.tsv) cover 280 alternating pairs and 2,800 readings. Each row below is its own contrast with positive changes denoting slower. The historical 7.57% used repair as the baseline. It is separate from all these measurements.

| Comparison | A/A variation | Screen change | Swapped change | Paired time added | Wins on repeat |
|---|---:|---:|---:|---:|---:|
| Schema, main → fixed | 3.04% | −0.19% | −0.60% | −0.196 ms | 6/10 |
| Schema, fixed → core | 1.28% | −12.35% | −11.60% | −3.855 ms | 10/10 |
| One field, main → core | 2.05% | −13.17% | −13.07% | −202.53 µs | 10/10 |
| One field, main → fixed | 5.23% | +1.01% | +1.67% | +26.19 µs | 2/10 |
| One field, fixed → core | 1.87% | −15.13% | −14.19% | −220.08 µs | 10/10 |

Main → core schema savings were 9.64% AB and 9.72% BA. The separate fixed → core comparison saved 10.97% AB and 12.09% BA. All readings were retained, including one 76.231 ms fixed call in group 6. A [sensitivity check](decode/sensitivity.txt) leaving out that entire group still gives 11.56%. Dropping any single primary group gives 9.64–9.72%. Repair alone is within noise. Attribution favors the constructor/rest subset as a bundle, including its quote changes. Individual component contributions are unresolved. The subset demonstrates carrying fresh rest arguments directly into constructors while preserving live tails, owner checks and the alias and publication cases in the focused tests. The direct full and one-field gains justify preserving the arm for later verification.

## Concatenation comparisons

[Replay](concat/replay) validated all 400 alternating pairs, 65 siblings per process and 52,000 checked workload readings. [Raw records](concat) contain the order, seconds, per-pair changes, exact input hashes and every stage. [Summaries](concat/replay/focus.tsv) include A/A variation, arm ranges and AB versus BA order. The numbers below are percent change and microseconds added in the swapped repeat. All signs are candidate minus reference.

| Reference → candidate | 117 bytes, 5 | 117 bytes, 25 | 149 bytes, 5 | 149 bytes, 25 |
|---|---:|---:|---:|---:|
| Main → fixed | +0.24%, +0.0210 | −2.45%, −0.8540 | −1.27%, −0.1255 | −0.97%, −0.3340 |
| Fixed → core | +2.63%, +0.2505 | −0.49%, −0.1665 | +2.15%, +0.2085 | +1.86%, +0.6455 |
| Main → core | −0.65%, −0.0625 | −0.34%, −0.1245 | +0.42%, +0.0410 | +0.78%, +0.2710 |
| Frozen → core | +6.32%, +0.5835 | +5.94%, +1.9380 | +5.64%, +0.5205 | +5.53%, +1.8125 |
| Core → joined | +9.62%, +0.9375 | +7.39%, +2.5420 | +6.03%, +0.5835 | +7.07%, +2.4790 |
| Main → joined | +6.45%, +0.6245 | +8.72%, +2.9790 | +6.47%, +0.6250 | +8.35%, +2.8955 |

Direct main → core screens showed +0.88% / +2.30% at 117 and +2.22% / +1.23% at 149. Slower groups on repeat were 3/10 and 5/10, then 6/10 and 7/10. Absolute A/A variation was 3.10% / 6.97% and 3.01% / 0.84%. There is no repeat material loss in either placement. Small effects remain unresolved. The single fixed → core 25-character screen of +11.03% at 149 fell to +1.86% on repeat.

The cumulative cost versus #213 is consistent. Core loses 10/10 and 9/10 groups at both lengths, and the raw AB and BA medians are positive throughout, even where one A/A cohort is noisy. Both absolute deltas reach 500 ns. Neither crosses 10%. This is cumulative drift across releases and cannot be assigned to the subset alone.

Adding the joined-only patches to core cost time in 9/10 and 7/10, then 9/10 and 9/10 groups. The fresh joined build lost to main in 10/10 and 7/10 at both locations. It reproduces the direction of the draft loss, with smaller medians than the historical material failures. The 117-byte main → joined A/A variation reached 21.74% and 8.81%, versus 0.90% and 1.12% at 149. At 149 the 25-character raw order split was −0.78% AB and +11.38% BA. The joined-only bundle is implicated. The evidence cannot identify a particular change or clear the original regression. Fresh PGO and historical binary hashes differ.

### Caller and sibling evidence

No main → core or frozen → core repeat across this entire document crossed 10% or lost a target. [Four previous signals](concat/replay/prior.tsv) are retained below as paired percent changes in 117 / 149 order. The linked data include absolute times and order.

| Case | Main → core | Frozen → core |
|---|---:|---:|
| Prefix append 512 | +4.09 / +4.47 | +3.86 / +3.27 |
| Public two-list map | −1.12 / +1.66 | +7.11 / +7.60 |
| Bracket shorthand | −2.38 / +0.25 | −11.91 / −7.15 |
| Multiline Dungeon narration | +2.38 / +1.49 | −9.12 / −8.14 |

[All flags](concat/replay/flagged.tsv) include two material secondary control readings at 117 bytes. Fixed versus main added 7.271 µs (+12.99%) on fraction addition. Joined versus core added 170.854 µs (+11.08%) on captured-list push. Neither crossed both thresholds at 149 or on a core comparison against main or frozen. Preserve these for any later precheck. The independent application caller battery, one-byte read and genuine candidate Dungeon runs remain outstanding.

## Clean reference

On December 13 I verified live main at `b6f76fd2c2b6ac91516026a56b79107ad4d33901` (#229). The fresh runner (local only, `core-discovery-229/clean-main/projects/rbel-performance/experiment.py`) used native PGO on AC power on the M4 Max with the pinned toolchain. All runs used the host lock. Preparation completed before measurement. There was no Studio activity. The [preflight](m4-preflight.txt), [refresh](refresh.log), [audit](audit.log), [suite](m4-main/suite.txt), [baseline](m4-main/baseline.json), [complete value checks](main-outputs/checks.json) and [additional transcript replay](main-pty.json) are retained. The refresh command used `refresh --jobs 2 --out` with the new `m4-main` directory. No previous suite was reused.

| Clean main | Median | Range over five |
|---|---:|---:|
| Schema, 1,785 bytes through final LF | 32.244291 ms | 31.742041–35.139375 ms |
| Plain, same bytes | 32.030875 ms | 31.903208–33.011417 ms |
| One field | 1.554004 ms | 1.483963–1.621504 ms |
| Dungeon examine_bell | 20 ms | 19–22 ms |
| Dungeon leave_crypt | 21 ms | 21–23 ms |

All 305 focused observations were replayed. Each complete decode equaled the expected value twice in additional calls. Correctness passed once in 90.64 s. The five-run suite met 115/130 strict targets. Both Dungeon moves require **under** 20 ms. The two misses persist from historical #228, and both were met on #226. No target was newly lost against frozen #213 or #228. The additional real PTY replay matched all four submissions and displayed responses with zero provider calls, at 20 and 21 ms for the two moves. Its 10 s EOF cleanup timeout occurred after timing. Raw comparisons against [#213](main-vs-213.json), [#226](main-vs-226.json) and [#228](main-vs-228.json) retain the unpaired relative flags separately. They do not establish regressions or close any prior check.

## Identity and boundaries

Reconstruction (local only, `core-discovery-229/reconstruct.py`) checked 40 patch digests from [the saved plan](copies/plan.json) at `6916a219`. #226 and #229 have the same runtime tree, `5734425753307917cade84d2f8687b710020bd8b`. Each isolated copy matched its [archived runtime](copies/builds.tsv) exactly. Combined also matched the runtime of the draft directly. [Source trees](sources.json) and [fresh builds](builds.json) identify each input. Timings used fresh optimized builds for main, repair, core and joined, and a verified copy of the frozen #213 native executable. Historical arm binaries were checked for provenance only.

| Arm | Contents in the saved plan | Patches | Runtime tree |
|---|---|---:|---|
| fixed | Finite guard repair | 3 | `02ab282ce842f1f354baa64a159411a36546f12d` |
| core | Repair plus exact constructor/rest subset, including the plan's quote reuse changes | 11 | `fcd48b497bd21fdb6b75ff51c3a7513ab6223f3f` |
| joined | Complete draft runtime | 39 | `6cf9c40fff1921d53bd43765cd21635bc40ca896` |

## What ran inside concatenation

The public benchmark (local only, `core-discovery-229/clean-main/areas/rbel/benchmark-0-micro.rbel.md`) checks the expression before timing one warmed call. Five or 25 prefix characters pass through two traversals, including one terminating call per traversal. No other application caller of the benchmark helper was found. I measured the whole expression directly. The other 0-micro cases are independent callers or regression controls. I did not extrapolate a primitive loss.

All five arms gave exactly `"abcde tail"` and `"abcdefghijklmnopqrstuvwxy tail"` twice, also in the separate named-call observer. Compiler-disabled checks passed on the verbatim two-function setup. One focused Rust test passed on fixed, all 18 on core, and all 17 compiler tests passed for each. [Logs and raw calls](checks-1) retain all outputs and entries. Two instrumented standard executions (local only, `core-discovery-229/counts`) of the full document per arm produced identical counts and exact warm results. A preparation attempt failed before any measurement because #213 used an older function name. The corrected instruments account for it. Every elapsed-time comparison used separate uninstrumented PGO executables.

| Per 5 / 25 call | #229, fixed and core | Joined | Frozen #213 |
|---|---:|---:|---:|
| Named concatenations | 1 / 1 | 1 / 1 | 1 / 1 |
| Named reverse calls | 12 / 52 | 12 / 52 | 12 / 52 |
| Pair allocations, all characters | 10 / 50 | 10 / 50 | 10 / 50 |
| Live pair borrows | 349 / 1,389 | 278 / 1,078 | 301 / 1,181 |
| Restored pair borrows | 210 / 1,050 | 210 / 1,050 | 210 / 1,050 |
| Machine steps | 198 / 878 | 198 / 878 | 198 / 878 |
| Machine call steps | 46 / 206 | 46 / 206 | 46 / 206 |
| Primitive joins | 10 / 50 | 10 / 50 | 10 / 50 |

The named observer can change dispatch. It establishes semantic counts only. The [independent census](concat/replay/counts.tsv) counts calls to `Pair::borrow` and `Value::pair_at`. They do not cover arbitrary memory traffic. In core the instrumented constructor entry, rest fold and quote reuse sites had zero hits here. Joined reduced borrow counts without reducing machine steps. These facts cannot attribute time to guards, code layout or a particular added helper.

## Paired design

The [plan](design.json) was recorded before comparisons. The driver (local only, `core-discovery-229/compare.py`) uses #229's checked document runner, input and copy digests, alternating AB then BA fresh processes, and its grouped paired statistics. Each contrast has 5 A/A groups, 5 screen groups and 10 fresh groups after exchanging sibling slots. Main versus core and frozen versus core have three pairs per group. Secondary concatenation contrasts have one. Only executable location varies between 117-byte and 149-byte paths. The order of contrasts changes between lengths as specified in the plan. Both arms always have equal path length and identical executable names within a pair. The group change is the median paired B−A per operation and the median of paired percentages. A positive change means slower. Reported arm medians can differ from the paired change. A/A variation is the median absolute grouped percentage change.

A repeat above 10% and at least 0.500 µs on the same pairs blocks. All siblings are included. A newly missed target, caller harm, or failed correctness or parity check remains blocking. The schema primary requires the greater of 2% and twice the A/A variation rounded upward to 0.01%, with 4/5 screen and 8/10 swapped wins. Ten percent on full decode is a discovery guide. A credible smaller result needs a specific enabling case. These are discovery observations with no acceptance credit.

## What is still open

Keep the exact [core patch order](sources.json), [copies](copies) and checked trees intact. No patch was added to the runtime branches. A later verification must start fresh on the live merged revision. Preserve the separate finite guard correctness concern and the exact reachability, peer edit, alias, current registry, write, error, continuation and dynamic behavior checks.

Before any acceptance, rerun all prior failures and caller prechecks at matched placements against current and frozen references, including the one-byte read, previously flagged siblings, the full caller battery and both real Dungeon operations strictly below 20 ms. Preserve full native/Wasm parity including the full response, compiler-disabled checks, adversarial live edits, suite and correctness duration including standalone investigation when required, certification, CI, independent review and clean merged verification. The historical #227 duration and target failures are open. No candidate suite, approval, PR, goal or merge was attempted.

## Release

The [postflight](postflight.log) revalidated original patch and binary digests, the draft tree and frozen files. Both comparison series and their replays completed. The [live main check](post-main.txt) still showed #229. No timing slots remain and the host lock was released. **M4 Max and main released.** The M2 Max Studio was unused for this work. No running jobs remain from this experiment.
