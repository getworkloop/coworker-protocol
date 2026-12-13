# Attribution of the blocked core prechecks on M4 Max

**Retire the #227/core recovery attempt.** Clean main shows a smaller cumulative cost, especially on map. The original two material crossings did not recur on clean main. The same-tree builds do not establish a stable effect of the core bundle over #229. I would not advance a constructor and quote subset from this evidence. Keep #227 and core 0d910f6a withheld. The historical prechecks stand.

One different sibling does have repeatable material flags. Fraction addition slows down on the clean #230 executable at 149 bytes against both #213 and #229. This signal matters for interpreting binary and placement sensitivity and stays open separately.

## Clean #230 reference

Merged main `b14a23608bce4d9eccb792e9cd27119f84e3c12c` used its own canonical `projects/rbel-performance/experiment.py refresh` in an isolated main clone. Runner SHA-256 `59b3708ad782c5f2fff59b4add59939a6a1486f03d3d01a10781a91488d880aa`. The clean checkout, local tracking reference and remote SHA agreed. The full native PGO build and tests were fresh. There was no reuse of a previous suite. The same M4 Max reference ID, flake lock, Rust 1.100.0, AC power and exclusive measurement lock applied. No competing build or profile was detected. Normal desktop background activity and variable sample times remain possible sources of noise.

The canonical refresh validated all 305 focused observations, five per case. The 1,785-byte input includes the final LF. The original public decode and plain call produced the same complete ordered expected value, including compact timestamps, twice each outside timing. Notification and one field passed twice as well. These extra checks used M exclusively.

| Public call | Median ms | Five-sample range ms |
|---|---:|---:|
| thread/start with response schema | 31.463916 | 31.016542–31.961125 |
| thread/start plain | 31.875084 | 30.798708–33.212041 |
| Empty object with schema | 0.508546 | 0.480675–0.540825 |
| True | 0.375329 | 0.341912–0.393721 |
| True with Boolean schema | 0.598379 | 0.559313–0.642167 |
| String, one character | 0.401358 | 0.391004–0.435642 |
| String, eight characters | 0.398754 | 0.395158–0.424900 |
| One Boolean field | 1.505279 | 1.467938–1.688375 |
| One field with object schema | 1.708900 | 1.678354–1.812567 |
| One field with property schema | 2.296104 | 2.153046–2.557179 |
| Notification | 2.297167 | 2.234541–2.532583 |

Five of the original nine pass. This follows the December 13 table, which includes notification. The extra plain empty-object control measured 0.125621 ms (0.119019–0.138528).

Full correctness passed in 91.39 s, up 0.75 s from #229. The five-sample suite met **116 of 130 strict targets**, losing none against frozen #213 or clean #229. `examine_bell` reached 19 ms (19–20). `leave_crypt` remains open at 21 ms (20–22). Both medians must be below 20 ms. Startup took 0.829 s (0.824–0.832) and load 0.786 s (0.783–0.799). A separate untallied run of the original driver confirmed all four submitted forms and visible responses with no provider calls. The driver reported that PTY EOF did not terminate the process within ten seconds and terminated it after measurement, as in the #229 transcript.

Suite relative changes above 10% were separate from target losses. First public get by identity rose by 418 ns against #213 and 168 ns against #229. Last public get by identity rose by 83 ns and the prepared scope-overflow miss by 4 ns against #229. See [clean relative flags](history/refresh-flags.tsv). These are individual suite median contrasts. They do not substitute for paired repeats.

## Inputs and design

| Label | Executable | Identity |
|---|---|---|
| F | Frozen #213 | `31fdaf4391196f55c854ac314e8bf0b8275a8462` |
| H | Historical #229 | `b6f76fd2c2b6ac91516026a56b79107ad4d33901` |
| M | Refreshed #230 | `b14a23608bce4d9eccb792e9cd27119f84e3c12c` |
| D | Archived discovery build | Staged on #229, same tree as V, native hash begins `afd77bc20ae5` |
| V | Archived independent verification build | `0d910f6afa33165160ae4a871ea24192225e3012`, native hash begins `2bbcb7a647e7` |

H and M share runtime tree `5734425753307917cade84d2f8687b710020bd8b` with #226. D and V share full tree `6d2826e1bb01b3af59ff08964ce0608f202d3a07`, runtime `fcd48b497bd21fdb6b75ff51c3a7513ab6223f3f` and all eleven ordered patch hashes. The independent native hashes differ. D is the staged build, with V recorded as its equivalent source commit. The finite guard repair remains separate at `96ec9564a431fd153e5fbaf829699188a554503e`. All timing used the same tracked document, public definitions, 65 case IDs, benchmark driver and pinned environment. No candidate was built, run on primary decode or submitted for verification.

The predeclared matrix used one operation per timed focus case per fresh process after the checked expectation. Calibration used separate identical copies per binary and length. Each initial comparison has the ordinary five-pair screen and five predeclared extra pairs for order balance. Each repeat has ten new pairs with exchanged slots. Absolute paths have 117 or 149 bytes on **both** sides. The repeat sequence reverses the initial block sequence. All pairs alternate AB and BA, five of each in a full block. All 340 pairs comprise 680 document processes and 44,200 readings. The direct historical core-versus-frozen failures stay intact. There was no new F versus D or V test.

All changes below are right minus left. Percent and time columns use separate medians of the within-pair differences, calculated before rounding. The paired ns delta may differ from the difference of the displayed arm medians. Variation means median absolute A/A percentage. All above-10% repeats are flagged and all above-10% repeats with at least 500 ns added remain material under material-v1. Calibration cannot waive them. Identical-copy findings tell us about uncertainty in the test. They do not measure source changes.

## What follows the runtime, build or placement

- **Five-character concatenation.** The blocked V versus F result was +15.83%, +1,458.5 ns at 117 bytes. Fresh F to M was +2.28%, +209.5 ns there and +8.59%, +770.5 ns at 149. The larger effect changed lengths. H to D and H to V were +0.88% to +2.82% in the four repeats. H to M at 149 was −4.35%, while V was about 2% faster than D at either placement. The independent contrasts do not give a stable decomposition. The small positive core deltas lie inside the observed noise and build variation.
- **25-character concatenation.** F to M added 937 and 1,541 ns, or 2.84% and 4.72%. Absolute time matters even below the relative cutoff. H to D changed sign across lengths (+2.35% and −3.46%). H to V also changed sign (−0.67% and +0.67%). The D to V comparison was within 0.8% at each length.
- **Map over two lists.** The blocked V versus F repeat was +10.50%, +854.5 ns at 149 bytes. F to M was +8.03% at 117 and +6.23% at 149, adding 645.5 and 500.5 ns. At 149 bytes F to H crossed 10% on the first five pairs only (+11.45%, +959 ns), then measured +6.25% for all ten initial pairs and +5.76% on the fresh repeat. H to V at 149 split by order (−4.47% AB, +5.80% BA), while H to D was slightly faster. The D to V and H to M repeat signs both changed with placement.
- **Historical interval.** Older stored repeats against the same frozen F already show map +3.25% to +6.27% and concatenation +4.10% to +7.57% on the runtime merged in #224. Map was +7.20% to +7.67% by #226. The first interval supported by these archived comparisons for the smaller cumulative drift is #213 through #224. No single merge is identified. The archived directory settings 8 and 40 are kept as recorded. Their timing observations are never paired with this run. The runtime identities, document hash and frozen native hash were checked before using this history.

The two actual blocked prechecks against frozen are preserved along with the other placements. Identical-copy median absolute variation spanned 1.05–8.28% on five-character concatenation, 0.78–9.44% on 25 characters and 1.47–10.16% on two-list map. No focal clean F to M repeat reached 10%, even if any single pair is omitted. Neither order nor a single component is established as the cause. The bundled changes include the repair, constructors, generic rest and quotation retention.

## Repeat tables

Each row has ten fresh repeat pairs after ten initial pairs. The first five are a subset of the initial ten. Arm medians are µs per operation. Added time is ns per operation. The last column counts slower pairs out of ten. Both AB and BA have five pairs each.

### Five-character concatenation

| A→B | Bytes | A/A A,B % | First 5 % | Initial % | Repeat % | A µs | B µs | Added ns | AB % | BA % | Slower |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| F→M | 117 | 7.07, 4.36 | 6.45 | 7.37 | 2.28 | 9.2915 | 9.6250 | 209.5 | 0.46 | 4.10 | 6 |
| F→M | 149 | 1.83, 3.96 | 5.45 | 5.68 | 8.59 | 9.1250 | 9.7085 | 770.5 | 9.62 | 7.55 | 9 |
| F→H | 117 | 7.07, 1.05 | 5.80 | 5.65 | 1.58 | 9.2290 | 9.4580 | 146.0 | 1.81 | 0.44 | 7 |
| F→H | 149 | 1.83, 3.40 | -10.59 | 1.83 | 6.17 | 9.2710 | 9.6875 | 583.0 | 5.90 | 6.27 | 10 |
| H→M | 117 | 1.05, 4.36 | -2.56 | 1.55 | 0.66 | 9.6460 | 9.6665 | 62.5 | 2.18 | -0.86 | 5 |
| H→M | 149 | 3.40, 3.96 | 0.01 | 0.44 | -4.35 | 9.9170 | 9.5210 | -437.5 | -6.37 | -3.75 | 2 |
| H→D | 117 | 1.05, 8.28 | 4.33 | 3.48 | 0.88 | 9.5830 | 9.6455 | 83.5 | -0.43 | 1.27 | 6 |
| H→D | 149 | 3.40, 3.51 | 1.29 | 1.32 | 1.10 | 9.7295 | 9.7290 | 104.0 | 0.42 | 2.96 | 6 |
| H→V | 117 | 1.05, 5.91 | -1.28 | -0.43 | 2.82 | 9.5415 | 9.8120 | 270.5 | 2.54 | 3.09 | 7 |
| H→V | 149 | 3.40, 2.83 | 1.75 | 0.64 | 2.17 | 9.6245 | 9.7085 | 208.5 | 0.00 | 3.10 | 7 |
| D→V | 117 | 8.28, 5.91 | 1.28 | 2.19 | -1.92 | 9.7085 | 9.6035 | -187.5 | -6.79 | -0.87 | 1 |
| D→V | 149 | 3.51, 2.83 | -0.43 | -1.07 | -2.09 | 9.8120 | 9.5830 | -208.0 | -1.66 | -2.54 | 2 |

### 25-character concatenation

| A→B | Bytes | A/A A,B % | First 5 % | Initial % | Repeat % | A µs | B µs | Added ns | AB % | BA % | Slower |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| F→M | 117 | 4.00, 2.66 | -4.91 | 4.58 | 2.84 | 32.9790 | 33.8335 | 937.0 | 2.76 | 4.43 | 9 |
| F→M | 149 | 1.27, 9.44 | 4.42 | 3.35 | 4.72 | 32.7080 | 34.1040 | 1541.0 | 5.10 | 4.35 | 10 |
| F→H | 117 | 4.00, 0.78 | 5.73 | 3.66 | 3.10 | 33.3755 | 34.0625 | 1020.5 | 2.89 | 3.31 | 8 |
| F→H | 149 | 1.27, 3.88 | 5.10 | 3.94 | 6.55 | 32.9170 | 34.9170 | 2146.0 | 6.51 | 11.31 | 10 |
| H→M | 117 | 0.78, 2.66 | -4.55 | 1.21 | 1.52 | 34.1670 | 34.6460 | 521.0 | 2.43 | 0.61 | 7 |
| H→M | 149 | 3.88, 9.44 | 1.26 | -0.00 | -0.73 | 34.6255 | 34.3120 | -251.0 | -0.37 | -1.08 | 4 |
| H→D | 117 | 0.78, 3.40 | 0.00 | 0.97 | 2.35 | 34.5840 | 35.0625 | 812.0 | -0.24 | 3.34 | 7 |
| H→D | 149 | 3.88, 0.91 | 1.22 | 1.09 | -3.46 | 35.6250 | 34.6045 | -1229.5 | 0.85 | -10.43 | 3 |
| H→V | 117 | 0.78, 3.15 | -0.12 | 1.34 | -0.67 | 34.3540 | 34.2495 | -229.0 | -0.37 | -0.97 | 4 |
| H→V | 149 | 3.88, 3.67 | -0.24 | -0.12 | 0.67 | 34.3955 | 34.7295 | 229.5 | 0.00 | 1.84 | 6 |
| D→V | 117 | 3.40, 3.15 | -1.91 | -0.89 | 0.06 | 34.6670 | 34.7290 | 21.0 | -1.68 | 0.12 | 5 |
| D→V | 149 | 0.91, 3.67 | 0.12 | -0.42 | -0.79 | 34.8125 | 35.2710 | -271.0 | -2.29 | 3.17 | 4 |

### Two-list map

| A→B | Bytes | A/A A,B % | First 5 % | Initial % | Repeat % | A µs | B µs | Added ns | AB % | BA % | Slower |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| F→M | 117 | 6.39, 1.47 | 5.13 | 5.99 | 8.03 | 8.2915 | 8.7920 | 645.5 | 7.21 | 10.00 | 9 |
| F→M | 149 | 3.97, 2.68 | 7.23 | 4.20 | 6.23 | 8.3125 | 8.8540 | 500.5 | 5.97 | 14.30 | 7 |
| F→H | 117 | 6.39, 3.80 | 4.01 | 7.83 | 7.38 | 8.4170 | 9.0205 | 624.5 | 8.82 | -2.01 | 7 |
| F→H | 149 | 3.97, 1.91 | 11.45 | 6.25 | 5.76 | 8.3960 | 8.8340 | 479.5 | 4.98 | 6.54 | 8 |
| H→M | 117 | 3.80, 1.47 | 0.01 | 0.72 | 1.89 | 8.8755 | 9.0205 | 166.0 | 4.26 | -1.41 | 6 |
| H→M | 149 | 1.91, 2.68 | 0.00 | -1.87 | -2.07 | 9.0215 | 8.7500 | -187.0 | -1.41 | -3.73 | 2 |
| H→D | 117 | 3.80, 8.95 | 3.78 | 2.82 | -2.52 | 9.1670 | 8.9790 | -230.0 | -1.37 | -3.66 | 1 |
| H→D | 149 | 1.91, 6.47 | -5.41 | -0.93 | -0.70 | 9.0210 | 9.0210 | -62.5 | -0.47 | -0.92 | 3 |
| H→V | 117 | 3.80, 10.16 | 0.46 | -0.45 | -1.87 | 9.0210 | 8.8955 | -167.5 | -1.88 | -1.86 | 3 |
| H→V | 149 | 1.91, 5.45 | -0.91 | -0.22 | 2.85 | 8.9375 | 9.1455 | 251.0 | -4.47 | 5.80 | 6 |
| D→V | 117 | 8.95, 10.16 | 3.33 | 2.82 | 1.65 | 9.3960 | 9.0000 | 146.0 | -2.30 | 2.37 | 6 |
| D→V | 149 | 6.47, 5.45 | 0.48 | 1.41 | -0.92 | 9.0625 | 9.0205 | -83.5 | -1.39 | -0.46 | 3 |

## Siblings and caller evidence

Across 780 repeat cells, five exceeded 10%. The two material findings both concern **bel-add-fractions**. All four initial and repeat comparisons of M against F and H at 149 bytes had 10/10 slower pairs.

| Reference to M | Bytes | Initial % | Repeat % | A µs | M µs | Added ns | AB % | BA % | Slower |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| F | 117 | −0.47 | +0.85 | 56.4790 | 57.1040 | 479.5 | −5.20 | +0.96 | 6/10 |
| F | 149 | +29.12 | +29.38 | 56.5420 | 73.1460 | 16,521 | +26.43 | +30.08 | 10/10 |
| H | 117 | +0.26 | +8.17 | 56.5625 | 59.9585 | 4,582.5 | +4.28 | +13.41 | 8/10 |
| H | 149 | +26.61 | +33.21 | 56.3965 | 73.5835 | 18,812.5 | +34.75 | +31.51 | 10/10 |

M's identical copies at 149 bytes also ran at 73.1665 and 72.5835 µs, versus 57.3540 and 57.3545 µs at 117. The check follows this executable and placement even without any core code. H to M has identical runtime source and different binaries. The data cannot distinguish layout from other build or execution differences. The clean suite measured 56.875 µs and met its absolute target. Both paired flags are retained.

The other three repeats above 10% were F to H append-eight at 117 (+12.00%, +167 ns), F to H integer sort at 149 (+16.41%, +353.5 ns) and D to V public get-last by identity at 149 (+11.32%, +104 ns). No within-pair median crossed from under 1 ms to at least 1 ms on the full initial or repeat blocks. The H to V 117-byte first five on integer-roundtrip-999 did cross (900.875 to 1,029.209 µs). The full predeclared initial ten measured 918.188 to 903.709 µs, then the repeat 861.396 to 886.792 µs. Keep the first-five flag. No historical candidate receives any acceptance credit.

The archived caller checks on V are separate from this matrix. In the repeats relative to F, two-list map added 318.5 ns per operation over 1,000 calls (+4.30%), public eight-item map added 1,278.5 ns over 1,000 calls (+8.21%), and 25-character concatenation added 1,363 ns over 128 calls (+4.11%). Against H these moved −0.06%, +1.31% and +1.08%. The prepared scope miss versus H and populated-scope caller versus F added 16 and 120 µs per 8,000 operations respectively. These batch flags remain unresolved. The older separate counters saw one concatenation and 12 or 52 reverse calls, with zero recorded constructor hits, rest hits or quote reuses for the core concatenation cases. Those counts cannot exclude code layout or the cost of entering a failed check. Five-character production frequency and an independent application caller remain unknown.

## Disposition

The attribution is unstable. **Retire this recovery attempt.** No separate constructor and quote experiment is justified by this matrix. Preserve #227, core 0d910f6a, the two historical blocks and the new sibling flags unchanged. No new runtime code, candidate primary, caller battery, acceptance, certification, CI or PR action was undertaken. The merged caller-precheck helper was unnecessary because there was no new candidate. All live Bel, native/Wasm, strict targets, caller review and verification requirements remain in force. M4 and main are released. The Studio was unused.

## Evidence

- [Fixed plan](PLAN.md), [identity and build hashes](identity.json), [ordered design](design.json), [host check](refresh-host.txt), [matrix log](matrix.log) and [release](release.log).
- [Fresh baseline](m4-main/baseline.json), [raw suite](m4-main/suite.log), [strict targets](strict-suite.tsv), [original nine](history/original-nine.tsv), [focused samples](warm.tsv), [equality checks](exact/checks.json) and [driver transcript](checked-pty.json).
- [All raw blocks](pairs), [raw record hashes](capture.json), [all ungrouped pairs](analysis/pairs.tsv), [all stages](analysis/summary.tsv), [repeats](analysis/repeats.tsv), [all flags](analysis/flagged.tsv), [focal cases](analysis/comparison.tsv), [calibration](floors.json) and [offline replay](replay.log).
- [Original prechecks](../verify-229/repeats.tsv), [all prior callers](../verify-229/callers.tsv), [saved counts](history/prior-concat-counts.tsv), [older runtime comparisons](history/historical-repeats.tsv) and [their input hashes](history/historical-inputs.json).
