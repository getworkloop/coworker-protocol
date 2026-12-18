# Closure parameters in JSON decoding

With [matched executable locations](#control-executable-location),
the one-character decode improved 13.87–14.36% and the empty object
with schema improved 12.07–12.10%. Both remain above 1 ms. The
[initial arithmetic slowdown](#regression-checks) also appeared
when comparing two copies of the unchanged baseline.

The [public decoder](../../../../../rbel/stdlib/json/json.rbel.md)
takes two optional parameters. The reader also constructs a 32-row
control table for each string using a recursive traversal with a
typed count. Both paths repeatedly validate closure parameters. The
[VM](../../../../../../coworkers/rbel-bootstrap/aot.rs) can recognize two
simple forms when the bundled evaluator dependencies are current.

- For a leading `(t variable predicate)` followed by ordinary names,
  check the live shape and hand the original values to `applyclo`.
  Bel still runs `pass` and `typecheck`. A queued worker or unsupported
  shape retains the existing path.
- For a suffix of `(o name)` parameters, count the mandatory prefix.
  Bind actual values in order and supply nil for omitted optionals.
  Incorrect arity, explicit defaults, rest parameters and mixed typed
  and optional parameters still use the regular binder.

The checks are bounded and reread mutable pairs on each invocation.
No public Bel definition, input, expectation or timing boundary changed.

## Trial selection

Pin aac8d2337fc80f92571136f325cf1bbbc0ebd794 with Rust 1.100.0
on Apple arm64. All comparisons run one process at a time, alternating
order between baseline and trial. The [experiment log](../../experiment-log.md)
records the hypotheses, thresholds, and power changes affecting the
initial [baseline response](main/thread-start.txt). Compare subsequent
results against the paired AC baseline.

On the M4 Max, pre-expanding private two-operand calls improved
[captured calls](bridge/dispatch.jsonl) by 12.51% but slowed the
[eight-character decode](bridge/discovery.jsonl) by 0.31%. Drop
this change. The control measures a narrower operation than decoding.

Use `no-pgo` builds for separate and combined trials on one M2 Max.
Each uses the same baseline executable with SHA-256
`4eed020baeef7e7b6399c0a64df0d423c6fc0e18bc362559681d1eef4cd83337`.
Report median paired gains and wins on the two public examples from
the [original document](../../../../../rbel/benchmark-json-decode-micro.rbel.md).

| Studio discovery | One-character string | Empty object with schema |
| --- | ---: | ---: |
| [Typed parameter](studio-typed/screen.jsonl) | 11.64%, 5/5 | 0.26%, 5/5 |
| [Trailing optionals](studio-binding/screen.jsonl) | 1.46%, 5/5 | 12.85%, 5/5 |
| [Both changes](studio-combined/screen.jsonl) | 13.10%, 5/5 | 12.71%, 5/5 |

## First reference build

Use fresh default profile-guided builds on the M4 Max. Measure all
nine checked examples in the unmodified micro document in each
process. Use groups of three adjacent pairs, taking the median
percentage gain within each group and then across groups. The
[five A/A groups](parameters/grouped-noise.jsonl) varied by 1.648%
and 1.269% in absolute median. Set the minimum gains at 3.30% for
one character and 2.54% for an empty object with schema. Require four
wins in five screening groups and eight in ten new confirmation
groups on both workloads.

Both cases won all five [screening groups](parameters/screen.jsonl),
with gains of 13.89% and 11.67%. Both won all ten [fresh confirmation
groups](parameters/confirm.jsonl). Median paired savings were 1.224 ms
and 0.171 ms, respectively. Individual pairs improved 30/30 and 29/30
times. The table gives separate medians in milliseconds and grouped
gains. All nine checks improved in ten out of ten groups.

| Input | Main ms | Trial ms | Gain |
| --- | ---: | ---: | ---: |
| Empty object | 0.533 | 0.450 | 16.42% |
| Empty object with schema | 1.495 | 1.320 | 11.46% |
| True | 2.127 | 1.819 | 14.92% |
| True with schema | 2.506 | 2.209 | 12.68% |
| One-character string | 8.933 | 7.680 | 13.55% |
| Eight-character string | 16.163 | 15.032 | 7.52% |
| One field | 13.954 | 12.485 | 10.48% |
| One field with object schema | 14.414 | 13.036 | 9.66% |
| One field with property schema | 15.390 | 13.957 | 9.93% |

To reproduce, build each revision with the default native build
script under `direnv exec .`. Use a fresh output file for each run.
Use main twice for 15 A/A pairs, then run 15 screening and 30
confirmation pairs. Both primary measurements come from the same
document in each process.

```sh
r=projects/rbel-performance/results
python3 "$r/json-regions/pairs.py" "$base" "$trial" 30 \
    areas/rbel/benchmark-json-decode-micro.rbel.md json-decode-string-1 confirm.jsonl
python3 "$r/json-callbacks/group.py" confirm.jsonl json-decode-string-1 3
```

### Larger workloads

Run five separate alternating pairs of each checked document with
the same two native builds. Values are milliseconds. The response
medians differ by 100.25 ms. The median of the five within-pair
savings is 94.19 ms.

| Input | Main median (range) | Trial median (range) | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [Notification](parameters/notification.jsonl) | 94.86 (94.79–96.31) | 92.78 (90.35–95.44) | 2.49% | 4/5 |
| [1,785 bytes with schema](parameters/response.jsonl) | 2,817.39 (2,799.59–2,820.41) | 2,717.14 (2,698.71–2,726.22) | 3.34% | 5/5 |
| [Same input without schema](parameters/plain.jsonl) | 2,804.03 (2,795.91–2,809.13) | 2,705.28 (2,678.78–2,719.97) | 3.53% | 5/5 |

All 44 [scaling cases](parameters/scaling.jsonl) improved in paired
median. Eight fields with property checks went from 101.79 to
91.14 ms. The [control prefix](parameters/prefix.jsonl) improved
16.77%. The [counter probes](parameters/counters.jsonl) show the
time for a full traversal fell by 18.37% while decrement improved
just 0.37%. Adding a negative number slowed 1.40% with 3.73% median
absolute variation. The [captured callback](parameters/callbacks.jsonl)
improved 0.67% and the named control slowed 0.07%.

The [string length probes](strings.rbel.md) separate the fixed work
per string from the extra work per character. For empty strings
the paired saving was 1.175 ms and for 113 characters it was
1.103 ms. The [median time](parameters/lengths.jsonl) for the longer
input was still 124.87 ms. Between 0 and 113 characters the average
extra time per character was 1.05 ms for both builds. A larger gain
requires addressing the repeated work along the character loop.

### Profile of the remaining work

On the M2 Max with the `no-pgo` combined build, sample only the
checked response process for two seconds at a requested 1 ms interval.
Start after the initial correctness evaluation using the midpoint
of the timed call projected from the [control](studio-combined/control.txt).
The [observed run](studio-combined/observed.txt) took 4.111 s versus
3.899 s for the control, 5.46% longer. One comparison includes both
observer cost and run variation. The [timing record](studio-combined/profile.json)
shows the sample window fell inside the measured call.

Of 1,475 main-thread [stack observations](studio-combined/counts.json),
1,474 passed through both measurement and evaluation. One was
unresolved. Count a function only once per stack, including its
callees. Library dispatch appeared on 786 stacks. Within that set,
188 included the proof that a region avoids character lookup and
116 included compact-number scans. These last two sets did not
overlap, accounting together for 20.61% of all observations. The
guard's field reader appeared on 90 stacks across both data and
expression checks. The sample cannot distinguish the two uses or
predict how much time a change would save. The raw trace remains
on the profiling machine with its digest in the count record.

### Correctness

The reference machine passed 63 focused VM and library tests,
four behavior tests with AOT disabled and 29 checked examples.
Eleven [terminal submissions](parameters/repl.txt) matched the
baseline transcript after terminal control sequences were removed.
The native baseline, native trial and Wasm trial agreed on all 65
expressions across [JSON](parameters/json-parity.jsonl),
[arithmetic](parameters/behavior.jsonl) and [dispatch](parameters/dispatch-checks.jsonl).
The [dispatch checks](parameters/parity.py) also assert the expected
values, covering live edits, predicate effects, implicit and explicit
defaults, argument errors, dynamic shadowing and pair identity.
Compiler and comparison unit tests, source fidelity, public bindings,
library behavior and stream checks passed.

| Executable | SHA-256 |
| --- | --- |
| Main native | `e9ae2c9044d11b8fc3870c66242b8e9f76b12fa46a0faf8fc2331266f480ecd2` |
| Trial native | `388435257807551b17dab70a24d39fea361dc4031b958f26d75ce8283c7f5935` |
| Trial Wasm | `9b11ca8e75ecc620ee4012259ae8d8f6f1d2926b8592a689061d7aa4f4641861` |

### Regression checks

The [initial suite](parameters/suite.txt) and [baseline](main/suite.txt)
agreed on all 130 classifications. The correctness median rose from
85.13 to 88.65 s. Reader paste rose from 0.415 to 0.431 ms and
bootstrap closure from 145 to 150 ns. Two rows slowed more than 10%.

- REPL startup rose from 0.768 to 0.962 s. Prime each revision once,
  then use the [unmodified PTY driver](../../../../../../projects/cwp-launch/repro-dungeon-repl.py)
  in [ten alternating pairs](parameters/pty-repeat.jsonl) in the same
  checkout. Switch only the verified VM diff between launches and
  verify the source hash each time. Startup slowed 1.21% from 787.5
  to 793.5 ms. Both moves had identical submissions and output
  with no provider calls. Their medians were 48 and 53 ms on the trial.
- Character deduplication slowed 20.61% but was flat in
  [ten new pairs](parameters/micro-repeat.jsonl). Three other rows
  slowed over 10% in that comparison. Use five [A/A groups](parameters/micro-grouped-noise.jsonl)
  and ten [fresh comparison groups](parameters/micro-grouped-repeat.jsonl),
  each with ten alternating pairs of the entire original micro
  document. The table reports positive numbers for slowdowns.

| Operation | Ten pairs | Grouped A/A absolute variation | Grouped change |
| --- | ---: | ---: | ---: |
| Deduplicate characters | 0.00% | 2.37% | −1.59% |
| Add fractions | +18.11% | 3.22% | +16.98% |
| Compare integers | +10.45% | 2.68% | +4.37% |
| Read decimal | +10.34% | 2.04% | +0.97% |
| Add integers | +7.35% | 0.54% | +8.77% |

**Initial decision to reject.** Fraction addition slowed in all ten groups.
The independent suite build recorded a 4.10% improvement for the
same workload. In ten pairs per `no-pgo` build on the Studio the
changes were −0.20% for [typed](studio-typed/arithmetic.jsonl),
+1.67% for [optional](studio-binding/arithmetic.jsonl) and +0.20%
for [combined](studio-combined/arithmetic.jsonl) validation.
Investigate the disagreement on the reference machine before merging.

### Inlining trial

The original optimized dispatch function grew from 8,412 to 10,372
bytes between adjacent text symbols. Keeping the fallback out of
line reduced that interval to 4,332 bytes. Both JSON cases passed
[screening](outlined/screen.jsonl) and [confirmation](outlined/confirm.jsonl)
with 14.90% and 13.12% confirmation gains. The same focused tests
and [terminal results](outlined/repl.txt) passed, including shutdown
when the driver drained PTY output after EOF. With the previous
path arrangement, [one build](outlined/micro.jsonl) slowed fraction
addition 15.96% and integer addition 10.58%. A [second build](outlined/second-micro.jsonl)
of identical source placed elsewhere slowed them 2.85% and 2.40%.
Discard the inlining change. These comparisons varied both location
and build.

## Control executable location

The original comparison placed main under a 40-character directory
and the candidate under an eight-character directory. The A/A check
used one location twice. A [copy of main](outlined/path-a.jsonl)
with the same SHA-256 at another location slowed fraction addition
by 15.12%, losing all ten pairs. In equal-length locations, [the
first inlining build](outlined/path-b.jsonl) slowed 6.13%, [the
second](outlined/path-c.jsonl) slowed 1.49%, and [the original
combined build](outlined/path-d.jsonl) slowed 0.74%. The mechanism
behind the difference is unknown.

Use the original combined build and main from the executable table
above, without the inlining change. The [comparison script](matched/check.py)
uses the same name, `native`, for both binaries. Repeat independently
with sibling directory names of length 8 and 40, differing by one
letter. Put copies of main in both locations for A/A. Exchange the
locations of baseline and trial between screening and confirmation.
The thresholds are the higher of the original floor and twice the
new median absolute A/A variation, rounded up to 0.01 percentage
point. Require all four rows to pass.

| Directory length | Primary | A/A variation | Floor | Screen | Confirmation | Paired saving |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 8 | One character | 2.44% | 4.88% | 14.00%, 5/5 | 14.36%, 10/10 | 1.266 ms |
| 8 | Empty object with schema | 3.25% | 6.50% | 10.86%, 5/5 | 12.10%, 10/10 | 0.179 ms |
| 40 | One character | 1.00% | 3.30% | 13.27%, 5/5 | 13.87%, 10/10 | 1.215 ms |
| 40 | Empty object with schema | 4.16% | 8.32% | 14.09%, 4/5 | 12.07%, 10/10 | 0.179 ms |

The [short](matched/8/) and [long](matched/40/) comparisons each
include all 15 A/A, 15 screen and 30 confirmation pairs. Both
primaries improved in every individual confirmation pair. On the
short path, separate medians were 8.832 to 7.587 ms and 1.491 to
1.314 ms. On the long path they were 8.835 to 7.592 ms and 1.474
to 1.297 ms.

Use the same two lengths for the full arithmetic document, with
five A/A groups and ten comparison groups of ten pairs per length.
Exchange locations halfway through the comparison. Positive values
mean slower here.

| Operation | Short A/A variation | Short change | Long A/A variation | Long change |
| --- | ---: | ---: | ---: | ---: |
| Add fractions | 1.35% | +1.56% | 0.79% | +2.62% |
| Add integers | 3.35% | +0.02% | 2.69% | +1.81% |
| Compare integers | 2.98% | +2.85% | 3.01% | +2.93% |
| Deduplicate characters | 1.44% | −4.03% | 2.04% | −1.90% |
| Read decimal | 1.16% | +1.09% | 1.76% | +1.01% |

The largest slowdown across the document was 3.70% on last-key
lookup at the short length and 5.76% on the dynamic put comparator
at the long length. The two lengths replicated a small fraction
slowdown. Neither reproduced the original slowdown above 10%.

To replay, pass an existing work directory and a fresh output directory.
Use the repository's `tmp/goal-json` as the working parent to reproduce
the original path lengths. The new directories must be unused.

```sh
python3 projects/rbel-performance/results/json-parallel/matched/check.py \
    "$base" "$trial" "$work" "$out"
```

## Final checks on larger inputs

Repeat the larger documents in five fresh pairs at the short length.
The [notification](matched/notification.jsonl) improved 3.86% in
four wins, from 95.41 to 90.33 ms. All [44 scaling checks](matched/scaling.jsonl)
improved in paired median, including 11.42% at eight fields with
property checks. The [113-character string](matched/lengths.jsonl)
improved 1.46%.

| Response | Main ms (range) | Trial ms (range) | Median paired gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [With schema](matched/response.jsonl) | 2,792.96 (2,780.00–2,795.64) | 2,681.45 (2,658.03–2,705.46) | 4.08% | 5/5 |
| [Without schema](matched/plain.jsonl) | 2,790.97 (2,782.13–2,804.74) | 2,677.06 (2,670.31–2,691.08) | 4.03% | 5/5 |

Retain the original combined change. The reference checks reproduced
both gains at both lengths. The complete response saved 114.11 ms
in paired median, still far from the 1 ms goal. The [full suite](parameters/suite.txt)
kept 107 workloads at target, three within their buffer and 20 outside
their limit including any buffer. No slowdown above 10% repeated with
matched paths.
