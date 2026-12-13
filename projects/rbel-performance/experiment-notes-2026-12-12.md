# December 12 experiment notes

These records supplement the [merged experiment log](experiment-log.md). Each section preserves a worker’s observations and plans at the time, including failed trials and earlier versions of proposals. The [afternoon report](after-work-report-2026-12-13-afternoon.md) gives the final status at the pause.

- [rbel-rapid-choices2](#rbel-rapid-choices2)
- [rbel-rapid-choices3](#rbel-rapid-choices3)
- [rbel-rapid-choices4](#rbel-rapid-choices4)
- [rbel-rapid-lastturn](#rbel-rapid-lastturn)
- [rbel-rapid-parents](#rbel-rapid-parents)
- [rbel-rapid-payloadguard](#rbel-rapid-payloadguard)
- [rbel-rapid-payloadnext](#rbel-rapid-payloadnext)
- [rbel-rapid-postpayload](#rbel-rapid-postpayload)
- [rbel-rapid-recheck](#rbel-rapid-recheck)
- [rbel-rapid-rescan](#rbel-rapid-rescan)
- [rbel-rapid-routes](#rbel-rapid-routes)

## rbel-rapid-choices2

Source revision `496ed88d` plus local notes.

### December 12. Combine nested operands and branch evaluation

On the version with scope handoff and the two guard improvements,
branch evaluation cut true by 39.64% and the full response by
16.91%. Nested operands gained 11.85% on one field and 9.81% on
the response separately. The coordinator will compare both
against the same M2 Max base on true and one field. Target 30%
and 20% respectively and expect 20% on the response. Require
four wins above the noise-adjusted 10% discovery floor with five
A/A and five real pairs. Check against the individual branch
trial on the full response as well. Keep guards for both form
registries, stack, compiler, effects, identity and alias updates.

Repeat the integrated test with both primaries from clean
merged main on the M4 Max after scope and guard verification.
Both must clear the 2% or noise-adjusted floor in screening
and fresh confirmation. Preserve both public expansions and
all fallback behavior. The coordinator will carry only the
measured compiler diff onto the reviewed scope changes.

The first scope candidate cce17368 failed its regression checks
and stayed in draft. Rebase the exact branch and operand changes
onto the same scope code with the smaller length filter in
496ed88d. Repeat both primaries from clean main and check the
earlier lookup and traversal signals.

## rbel-rapid-choices3

Source revision `7e3b00c9` plus local notes.

### December 12. Combine nested operands and branch evaluation

On the version with scope handoff and the two guard improvements,
branch evaluation cut true by 39.64% and the full response by
16.91%. Nested operands gained 11.85% on one field and 9.81% on
the response separately. The coordinator will compare both
against the same M2 Max base on true and one field. Target 30%
and 20% respectively and expect 20% on the response. Require
four wins above the noise-adjusted 10% discovery floor with five
A/A and five real pairs. Check against the individual branch
trial on the full response as well. Keep guards for both form
registries, stack, compiler, effects, identity and alias updates.
Use full M4 Max verification from clean main for retained code.

Repeat the integrated test with both primaries from clean
merged main on the M4 Max after scope and guard verification.
Both must clear the 2% or noise-adjusted floor in screening
and fresh confirmation. Preserve both public expansions and
all fallback behavior. The coordinator will carry only the
measured compiler diff onto the reviewed scope changes.

The earlier draft scope checks flagged a prepared lookup. Carry
the branch and operand changes onto 7e3b00c9, including the
smaller scope and captured reads. Repeat both primaries on
clean main. Check all earlier signals in the full suite.

## rbel-rapid-choices4

Source revision `ea0027d6` plus local notes.

### December 12. Combine nested operands and branch evaluation

On the version with scope handoff and the two guard improvements,
branch evaluation cut true by 39.64% and the full response by
16.91%. Nested operands gained 11.85% on one field and 9.81% on
the response separately. The coordinator will compare both
against the same M2 Max base on true and one field. Target 30%
and 20% respectively and expect 20% on the response. Require
four wins above the noise-adjusted 10% discovery floor with five
A/A and five real pairs. Check against the individual branch
trial on the full response as well. Keep guards for both form
registries, stack, compiler, effects, identity and alias updates.
Use full M4 Max verification from clean main for retained code.

Repeat the integrated test with both primaries from clean
merged main on the M4 Max after scope and guard verification.
Both must clear the 2% or noise-adjusted floor in screening
and fresh confirmation. Preserve both public expansions and
all fallback behavior. The coordinator will carry only the
measured compiler diff onto the reviewed scope changes.

The earlier draft scope checks flagged a prepared lookup. Carry
the branch and operand changes onto ea0027d6, including the
smaller scope and captured reads. Repeat both primaries on
clean main. Check all earlier signals in the full suite.

## rbel-rapid-lastturn

Source revision `69f518f3` plus local notes.

### December 12. Let the ordinary loop finish its final iteration

The single-update loop exit can leave 15 of 75 observed
histories different even after delegating writes to the
installed assignment path. On 69f518f3 the Studio took 4.77 ms
to skip ten digits and 14.14 ms to read the whole number.
Try folding the proven prefix of a single-assignment cursor
and returning to the regular macro with its actual environment
and continuation while the last successful step remains.
Prove the exit without waking speculative dispatch, commit
only after all necessary checks and preserve order. If safe
proof is unavailable, keep the original run. Preserve zero
or one iteration, dynamic lock, effects, scope, observer,
location, shared history and late errors.

The traversal worker will start from the corrected procedure
and scan group on 69f518f3. Aim for 10% on the checked response,
50% on ten digits and neutral timing on one field. Require at
least four wins and the higher of 10% and twice variation on
the full response, five controls and five pairs on the Studio.
Measure the digit component separately and compare the full
history controls. Rebase and repeat on the next accepted main.


#### December 12. Probe public exits through the enclosing operator

The first enclosing-procedure patch passed 39 tests and 455
inventory cases in an isolated diagnostic build. The cursor
trial used the same ineffective top-level projection for a
peer edit. It matched the 210 available histories but the
diagnostic lacked 245 older cases. Correct the probe itself
and include the older inventory. Check the additional paths
for final object keys, scalar values, whitespace and cursor
writes after each warmup against a fresh control at 69f518f3.
The coordinator owns these untimed local tests. Keep timings
on the reserved Studio and discard mismatched variants.

## rbel-rapid-parents

Source revision `69f518f3` plus local notes.

### December 12. Compile the enclosing guarded procedure

The 69f518f3 trace contains 61 object keys and 65 value nodes.
Their outer guards and local bindings still run in the evaluator
even when the inner scanner completes in slots. The combined
procedure trial reached 18.12% on the complete checked response
in a standard M4 Max screen before the terminal dispatch fix.
Try entering a structurally recognized outer procedure with
binding and checked arms. End speculation if the selected arm
exposes control or unsupported state. Require a later write
that accounts for earlier skipped dispatch and preserve all
projected writes, histories, source, observation and fallback.

A compiler worker starts at 69f518f3 plus the corrected
twophase7 preview. Target another 15% on the main response
and 10% on one field. Require genuine entry on unrelated
bindings as well as at least one additional scanner parent.
Run the tests on the Studio with five controls and five full
checked pairs, requiring four wins and the greater of 10%
or twice variation. Rebase and repeat on a refreshed main
before separate verification.

## rbel-rapid-payloadguard

Source revision `37ae742a` plus local notes.

### December 12. Verify data, key and suffix traversal together

The coordinator will rebase the seven measured files onto
the reviewed branch and operand compiler. The Studio measured
the three together, against the scan pair and against the suffix
helpers. Each comparison won all five pairs. Recheck the same
complete 1,785-byte response with schema on clean M4 Max main.
Expect 25% on the checked response and a smaller benefit on
a short string. Use one pair per group and the standard runner
thresholds, five controls, five screening pairs, ten confirmation
pairs and the full suite. Include dynamic defaults, table
identity and redefinition with native and Wasm checks.

## rbel-rapid-payloadnext

Source revision `83bc3b64` plus local notes.

### December 12. Verify data, key and suffix traversal together

The coordinator will rebase the seven measured files onto
the reviewed branch and operand compiler. The Studio measured
the three together, against the scan pair and against the suffix
helpers. Each comparison won all five pairs. Recheck the same
complete 1,785-byte response with schema on clean M4 Max main.
Expect 25% on the checked response and a smaller benefit on
a short string. Use one pair per group and the standard runner
thresholds, five controls, five screening pairs, ten confirmation
pairs and the full suite. Include dynamic defaults, table
identity and redefinition with native and Wasm checks.

## rbel-rapid-postpayload

Source revision `1df59692` plus local notes.

### December 12. Prepare the combined application and stack comparison

The earlier data scan preview showed 15.80% on the complete
response for the stack change and 16.68% on the same workload
for the application fold. Their combination improved by 31.15%.
Sharing the dynamic checks preserved arithmetic and improved
the prepared 1,140-character suffix case by 11.54% in a
separate rebuild. That rebuild included other compiler work
since rejected. Reapply the same changes without the predicate
compiler. Keep main's original rules for pending symbols and
locations. Check edits and cache replacement during a callback,
continuation entry, dynamic bindings, dotted lists, aliasing,
changed arithmetic and fallback. See the directbase2, directjoin2
and directproof2 trials on the Studio. Record all earlier misses.

Require a fresh acceptance run on the complete response with
schema using one pair per group, the normal 2% or noise threshold,
and at least four of five and eight of ten wins after reversing
paths. Expect a 25% reduction on the response. Expect a smaller
gain on the one-field case and the shortest failing string.
Run the original comparison suite, cross-platform checks, caller
and regression reviews for the current and frozen references.
Start from the verified new main and measure the rebuilt result
after the merge.

## rbel-rapid-recheck

Source revision `3ec9be3e` plus local notes.

### December 12. Measure local restoration of a privately edited helper

A supplemental countdown check restored the original private helper
and reattached the compiler. At 3ec9be3e with the proposed arithmetic
patch, a later public call was still in evaluation after 131 s.
A sample located the wait inside evaluate_bel. No timing was taken
on this prototype. On the M2 Max, test whether the compiler can
recognize a fully restored local write without enabling stale
cross-evaluator definitions. Require the earlier public shared
predicate fixture to decline, the original private edit and
restoration test to pass, and the same call and identity behavior.
Use a high-effort compiler worker. Preserve all trial assertions.

## rbel-rapid-rescan

Source revision `69f518f3` plus local notes.

#### December 12. Clean main after [#219](https://github.com/getworkloop/coworker-protocol/pull/219)

[Verified comparison and fresh measurements](results/json-local-traversal/README.md)
cover 305 checked samples after rebuilding 69f518f3 on
the reference M4 Max. The root tree matched cd032007. The
full correctness run passed in 87.46 s. The exact
verified suite supplied the comparison for the other workloads.
No project target was lost. All 65 parity cases and CI passed.

The five-sample median of the full 1,785-byte response with schema
went from 170.744 to 141.649 ms, a reduction of 29.095 ms.
The plain response took 141.105 ms and the notification
took 6.238 ms. The original nine target count is 5 of 9.

From 13:46:08 through 20:35:03 Eastern, 6.82 hours elapsed.
The total reduction from 2128b04e is 2326.840 ms, or
341.4 ms saved per elapsed hour. Individual gains do not add
linearly. Only clean main measurements count toward this rate.


First-row lookup added 146 ns to the isolated measurement
against main and 83 ns against #213. Repeating it 8,000
times gained 1.93% and 16.64% respectively. All 13 caller
checks passed on both references. The main refresh had
four initial shifts above 10%. The string checks resolved
in ten pairs. All 44 scaling cases stayed within 3.70%
in the grouped recheck across both placements.

### December 12. Compile an entire local activation

The parser itself cost 150.991 ms on ca404a11. The previous
inner loop fold covers most literal characters, but preparing
the local state still enters the evaluator for each step.
The live counter saw 88 predicate setups and 525 suffix tests.
Earlier short-arm and forward-only programs gained under 1%.
Test an entire closed ordinary activation, including fresh
locals, sequencing, guardable helper calls, bounded repetition
and return, on selected execution paths. Avoid an eager scan
of values an operation never inspects. Use a single proof
for the activation. Respect live edits, syntax and source,
escaping scopes, optional parameters, errors, observation,
identity, cache ordering and ordinary fallback. Check that
an unrelated closure and representative complete procedures
actually run to completion on the new route.

A compiler worker starts from ca404a11. Aim to save 25%
of the checked response and 20% of one field. Keep primary
samples under activate1 on the Studio. Require four of five
wins above the greater of 10% or twice variation after five
control pairs. Measure on refreshed main before acceptance.

### December 12. Compile a read-only predicate over a prefix

On ca404a11, two calls to split on ten digits took 2.025 and
1.956 ms with predicates testing two possible characters and
one character respectively. A similar guarded selection by
keep cost 0.064 ms. Compile a wider class of public predicate
traversals through the existing library and closure machinery.
Avoid hardcoding an input or adding host operations. Check
short circuiting, exact tail identity, optional accumulator,
fresh prefix, effects and late errors, pair aliases, lexical
and dynamic shadowing, observers, continuation capture and
mutations to source and helper cells from another evaluator.

The traversal worker starts at ca404a11. Aim for 10% on the
full checked response and a neutral result on one field.
Check the original split cases separately. Store samples as
traverse1 on the M2 Max. Require four wins and the greater
of 10% and twice variation, five controls then five pairs
on the checked response. Combine subthreshold wins only if
they share an established bottleneck and measure each part.
Verify a survivor separately on current clean main.

### December 12. Check and preserve write order in a cursor loop

A reviewer identified a similar coalesced-write issue in the
existing cursor loop on ca404a11. Check a simple two-iteration
loop against the same loop with an extra conditional forcing
ordinary execution. Warm a shared template at revisions two
and four and compare results and revision counts. Use both
the merged VM and the cd032007 preview. If the discrepancy
reproduces, preserve the required writes without exposing work
before a late failure. Avoid changing any rule about shared
evaluators. Use the same helper for guarded traversals where
that improves the implementation. Also check identity and
writes on single, skipped and late failure paths.

The correctness worker starts at cd032007. Expect the
correctness part alone to have a cost under 5% for the
complete checked response and one field. Record both results
as whileorder on the Studio. Time the part independently
and alongside changes to the same traversal. For any speed
claim require the full response to improve by 10% or twice
variation in at least four of five pairs after five controls.
Use the normal optimized acceptance gates on merged main.

#### December 12. Isolate loop behavior from the traversal change

Run the same cross-evaluator test on ca404a11, cd032007 and
a separate fix. With an unchanged body, one successful loop
iteration should advance a shared expansion by two revisions
and two iterations by four. Use a logically identical loop with
a redundant conditional for a forced ordinary reference call.
Warm the template at both possible revisions and check the actual
result, also checking the existing map probes. Compare the cache
inventories from the existing reattachment investigation.
The coordinator owns these independent Studio controls.

### December 12. Locate the remaining public call overhead

The optional observer replay of ca404a11 took over five
seconds and left 207 incomplete frames. It changes the
eligibility of compiled traversals. The coordinator will use
a separate cd032007 diagnostic build on the Studio to record
the actual execution boundaries without enabling observation.
Count entrances, immediate returns, total time and nested time
from the live stack and saved result spine. Separate unmatched
or crossing frames. Retain counts only for an internally
consistent trace. Check the complete response result and the
single field control. Discard instrumented benchmark timings
for any speed claim. Use the distribution to choose between
removing setup and optimizing the work inside a callback.

#### December 12. Retry whole procedures at the live form handler

The initial trial passed 191 checks but failed two entry checks.
It rejected the private and form even when installed by the
original bootstrap. Recognize only that handler with the
original bindings and no public override. Check all original
failures first and keep their evidence. Using the original
screen plan compare activate2 on ca404a11 and activatec on
cd032007, with a separate standard build of each. Do not
count a gain if the entry tests decline. Record the activation
results separately from the diagnostic build.

### December 12. Recheck the predicate scan with ordered updates

The predicate scan improved the complete response by 10.40%
in five wins on the Studio. The smaller one-field example
changed by less than a tenth of one percent. Follow the
declared traverse1 screen again as traversec using cd032007
and its matching each3 runtime on the M2 Max. Check entry,
tail and accumulator cases, mutations, dynamic shadows and
observers. Aim for 12% on the full response and a neutral
result on one field. Retain the digit diagnostic separately.
Hold acceptance for clean merged main with five measurements
and the same code. Discard old comparisons if the code changes.

#### December 12. Preserve the dynamic binding on assignment

Before rerunning the failed activation checks, independent
review identified a typed callee that can read lock on
the right hand side of a public assignment. Reject the
intermediate patch and give nested traversals the ordinary
binding. Check both typed slots and an indirect user with
no externally visible writes before a decline. Confirm that
the binding ends after the assignment.

Advance to the cd032007 preview with the same conditions,
full primary, five controls and five repeated pairs as before.
The current cursor commits two writes even when the ordinary
call would make four. This is observable on the prior control.
Run the corrected activation on its own and with the ordering
fix on the Studio. Require the original two entry checks and
the new dynamic test before timing. Compare the combination
to each part. The ordering fix by itself changed timing by less than one
percent in the full comparison and corrected both peer cases.
Do not merge a speed change that depends on the coalescing.

#### December 12. Confirm the same trial on merged #219

The M2 Max check on the exact preview won five pairs at
10.27%. The ten-digit case cost 8.137 ms after 14.092 ms.
The branch merged during that probe. Its root tree matches
69f518f3. Keep the first samples and use fresh controls and
pairs against the same runtime built on the same host. Use
the original 10% or twice variation, four of five and the
complete checked primary for this repeat. Use the clean
merged optimized binary for acceptance only.

### December 12. Verify the read-only predicate scan

Clean 69f518f3 measured 141.649 ms on the complete schema
workload with five of the nine original targets met. The
[discovery results](results/json-predicate-scan/discovery/README.md)
include a 10.40% improvement on ca404a11, 10.27% on the
69f518f3 preview runtime and 10.03% on a fresh comparison
after merge. The predicate compiler won all five pairs in
each. The smallest failing object rarely splits its input.
Expect little change there. Keep the separate local procedure
experiment in discovery while checking what edits to shared
syntax can observe after private calls and tentative writes.

Verify the existing traversal compiler with literal predicates
on the reference M4 Max. The primary is codex-thread-start-decode
in benchmarks/thread-start.rbel.md. Expect a 10% gain. Require
at least 2% or twice control variation, whichever is higher,
four of five screening wins and eight of ten fresh confirmation
wins in the reversed comparison. Check the exact draft commit,
native and Wasm behavior, the full suite, the moving and frozen
#213 comparisons, representative callers and repository CI.

## rbel-rapid-routes

Source revision `3168d1da` plus local notes.

### December 12. Count calls reaching both guard walks

Coordinator, M2 Max, diagnostic only, starting at 3168d1da.
Count public calls arriving at compact and character-table
inspections and the quantity of data walked for each distinct
source in a separate untimed build. Repeat on an original small
case and the complete response with schema. Sample after the
arithmetic, scope and iteration changes, without editing the
benchmark or changing a dispatch decision. Discard the timings.
The output will guide the next generic compiler or data trial.
