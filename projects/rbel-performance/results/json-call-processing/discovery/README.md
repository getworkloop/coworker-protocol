# Follow the remaining VM calls

The [instrumented replay](entry-counts.json) on the M2 Max with
the two data and key changes counted 3,137 declined closure
entries, 2,867 admitted ones and 25,777 VM handoffs. Counters
and time attribution came from two separate instrumented runs.
Running time in the file is inclusive and expressed in nanoseconds.
A later [15-call CPU profile](combined-profile.json) also includes
the Bel suffix helpers. The counts give presence at least once in
each main thread sample. Both are diagnostic.

Each row measures one change against the corresponding pinned
base. The first trials include the data scan and bounded keys.
The stack, disjunction, classification and rebased fold trials
also include the Bel suffix helpers. All builds use the same
pinned settings on the same Studio. Control and primary columns
use five pairs each. Require four wins at 10% or twice A/A
variation, whichever is greater. Secondary comparisons use three
pairs and the same original checked response. Times in the linked
records are in seconds. See the [prepared number and unread
tails](../../json-pending/numeric-suffix.rbel.md) for number-1140.

| Trial | Primary | Floor | Paired gain and wins | Secondary full response |
| --- | --- | ---: | ---: | ---: |
| Nested application fold | number-1140 | [10.00%](fold-control.jsonl) | [50.58% in 5/5](fold-trial.jsonl) | [15.68% in 3/3](fold-response.jsonl) |
| Check both wrapper bodies | number-1140 | [10.00%](wrapper-control.jsonl) | [50.41% in 5/5](wrapper-trial.jsonl) | [16.13% in 3/3](wrapper-response.jsonl) |
| Single assignment expansion | codex-thread-start-decode | [10.00%](set-control.jsonl) | [1.26% in 4/5](set-trial.jsonl) | — |
| Check every helper and wrapper | number-1140 | [10.00%](covered-control.jsonl) | [46.13% in 5/5](covered-trial.jsonl) | [18.37% in 3/3](covered-response.jsonl) |
| Closed wrappers with optional parameters | json-decode-notification | [10.00%](short-control.jsonl) | [3.74% in 5/5](short-trial.jsonl) | [4.49% in 3/3](short-response.jsonl) |
| Shared stack inspection | codex-thread-start-decode | [10.00%](frames-control.jsonl) | [15.80% in 5/5](frames-trial.jsonl) | — |
| All checks after the suffix helpers | number-1140 | [10.00%](rebase-control.jsonl) | [45.28% in 5/5](rebase-trial.jsonl) | [16.68% in 3/3](rebase-response.jsonl) |
| Short-circuit disjunction | json-decode-notification | [10.00%](either-control.jsonl) | [-0.31% in 1/5](either-trial.jsonl) | [1.55% in 3/3](either-response.jsonl) |
| Classify ordinary calls | json-decode-notification | [10.00%](classify-control.jsonl) | [7.43% in 5/5](classify-trial.jsonl) | [5.29% in 3/3](classify-response.jsonl) |
| Shared stack and checked fold | codex-thread-start-decode | [10.00%](combined-control.jsonl) | [31.15% in 5/5](combined-trial.jsonl) | — |

## Discovery decisions

A single assignment expansion passed 128 focused tests but gained
only 1.26% on the full response. Both control arms moved from
about 317 to 620 ms during calibration. The measured pairs then
remained near 620 ms. Treat the effect as inconclusive. The
[small inputs](set-micro.jsonl) and [notification](set-notification.jsonl)
also missed 10%. Leave this version out.

The first short-function build failed three new positive assertions.
A second version isolated a decline on an empty table. The wrapper
binder had taken priority over an installed binary operation with
a rest parameter. Resolving the registered callable first let all
153 focused tests pass. The resulting trial won every pair on its
primary but gained 3.74%. The response gained 4.49%. Omit it.

The first two fold versions gained more than 50% on the number
reader. Static review found a potential difference if another
evaluator changed previously cached syntax. Requiring matching
wrapper caches alone could also omit a cache fill a subsequent
call might observe. A further review found a way to warm both
wrappers without warming the application helper, so the third
version was superseded before timing. The fourth version checks
those helper sites as well. It passed 157 focused tests, including
changes through a second evaluator. The independent reviewer
confirmed that the previously identified cases were covered.


The short-circuit disjunction lost 0.31% on the notification.
An earlier assertion had expected the enclosing source even
for a call with its own reader-provided source. The new check
uses the original Bel source-call and checks both paths. All
113 selected tests then passed. The classification change passed
112 checks and saved 7.43% on the notification. Drop both.

## Combining stack reads with the checked fold

The shared stack change saved 15.80% in five pairs on the
full response. Compare the [small inputs](frames-micro.jsonl)
and [notification](frames-notification.jsonl) separately. The
fold gained 45.28% on number-1140 when rebuilt on this same
base. It saved 16.68% on the complete response in three pairs.

With both changes in place, 118 focused tests passed. The
full response went from 274.425 to 188.166 ms. The median
paired gain was 31.15%. In five direct comparisons per arm the
combination [beat the stack change alone](combined-vs-frames.jsonl)
by 20.81% and [beat the fold alone](combined-vs-fold.jsonl)
by 17.61%. It won all ten of those pairs. Keep both. Check
the [small inputs](combined-micro.jsonl) and the [mixed
notification](combined-notification.jsonl) when verifying on
clean main. These are discovery results on the Studio.

## Other call changes and the revised stack comparison

The first three trials below used the earlier combined traversal
base. Keep their measurements separate. The second group starts
with the combined fold and stack change. A [fresh CPU sample](remaining-profile.json)
of a 24-call replay covered 1,481 main thread samples. The
[entry counts](remaining-calls.json) still show 25,777 transfers.
The separate inclusive timings include nested work.

| Trial | Primary | Floor | Paired gain and wins | Full response |
| --- | --- | ---: | ---: | ---: |
| Early return before a loop | json-decode-notification | [10.00%](early-control.jsonl) | [0.48% in 4/5](early-trial.jsonl) | [0.15% in 2/3](early-response.jsonl) |
| Operator handoff | codex-thread-start-decode | [10.00%](operator-control.jsonl) | [2.09% in 5/5](operator-trial.jsonl) | — |
| Public primitive result transfer | codex-thread-start-decode | [10.00%](transfer-control.jsonl) | [11.71% in 5/5](transfer-trial.jsonl) | — |
| Separate pair data from metadata | codex-thread-start-decode | [10.00%](cells-control.jsonl) | [3.12% in 5/5](cells-trial.jsonl) | — |
| Library return path | codex-thread-start-decode | [10.00%](library-control.jsonl) | [1.06% in 5/5](library-trial.jsonl) | — |
| Bounded list reads | codex-thread-start-decode | [10.00%](bounded-control.jsonl) | [1.41% in 4/5](bounded-trial.jsonl) | — |
| Preserve cold dispatch | codex-thread-start-decode | [10.00%](guarded-control.jsonl) | [6.83% in 5/5](guarded-trial.jsonl) | — |
| Share an application proof within one run | number-1140 | [10.00%](shared-control.jsonl) | [11.51% in 5/5](shared-trial.jsonl) | [3.46% in 3/3](shared-response.jsonl) |
| Fold and stack on the newer baseline | codex-thread-start-decode | [10.00%](rebase-combined-control.jsonl) | [30.45% in 5/5](rebase-combined-trial.jsonl) | — |
| Include the guarded proof | codex-thread-start-decode | [10.00%](combined-proof-control.jsonl) | [32.52% in 5/5](combined-proof-trial.jsonl) | — |
| Proof against the same code without reuse | number-1140 | [10.00%](proof-only-control.jsonl) | [11.54% in 5/5](proof-only-trial.jsonl) | — |

Drop the early return, operator, cell, library return and bounded
list changes. The original result transfer reached 11.71%, but
review found that it skipped a cold conditional and could fill
an unrelated lookup cache. Reject that variant. After guarding
both cases it saved 6.83% on the later base, below the threshold.

Avoiding two length traversals would change which operations run.
Instead, the proof experiment shares only the validation work of
the same compiled operation before each iteration. No argument,
arithmetic, result or user value is reused. Reentry that replaces
a macro expansion revokes the proof. A regression test exercises
this path with a real callback.

The last three rows use a fresh preview based on 37ae742a with
the traversal changes. The staged trees for the traversal
base, combined fold and stack, and addition of proof reuse have
prefixes 56a9c45e, c8454279 and 640d56bc. They passed 72, 86 and
89 selected tests respectively. Compared with the base, the third
tree took 191.940 ms instead of 284.847 ms. When changing only
proof reuse, number-1140 gained 11.54% and the [complete checked
response](proof-direct.jsonl) gained 3.15% in five wins. Retain
the proof with the fold and require a fresh reference run.

## Remove the abandoned branch experiment

The first three trials in the table below still include the
earlier preview on both sides. Keep the continuation and
predicate trials for further testing and drop the additional
binding plan. Later rows exclude the branch change. These are
new builds against the runtime from 07ff4846 plus the traversal
change at 1df59692. See the [tree and binary identities](standalone-builds.json).

| Trial | Primary | Control threshold | Paired gain | Separate response |
| --- | --- | ---: | ---: | ---: |
| First continuation loop | codex-thread-start-decode | [10.00%](early-chain-control.jsonl) | [13.23% in 5/5](early-chain-trial.jsonl) | — |
| First borrowed predicate version | codex-thread-start-decode | [10.00%](early-borrow-control.jsonl) | [12.81% in 5/5](early-borrow-trial.jsonl) | — |
| Additional binding plan | codex-thread-start-decode | [10.00%](early-binding-control.jsonl) | [3.99% in 5/5](early-binding-trial.jsonl) | — |
| Fold and stack on the standalone traversal | codex-thread-start-decode | [10.00%](standalone-control.jsonl) | [22.19% in 5/5](standalone-trial.jsonl) | — |
| Fold, stack and within-call proof | codex-thread-start-decode | [10.00%](standalone-proof-control.jsonl) | [23.09% in 5/5](standalone-proof-trial.jsonl) | — |
| Retain shared primitive and template lookups | codex-thread-start-decode | [10.00%](shared-targets-control.jsonl) | [0.60% in 3/5](shared-targets-trial.jsonl) | — |
| Continuation chain alone | codex-thread-start-decode | [10.00%](chain-control.jsonl) | [14.66% in 5/5](chain-trial.jsonl) | — |
| Guarded borrowed predicates alone | codex-thread-start-decode | [10.00%](borrow-control.jsonl) | [15.87% in 5/5](borrow-trial.jsonl) | — |
| Chain with borrowed predicates | codex-thread-start-decode | [10.00%](chain-borrow-control.jsonl) | [17.12% in 5/5](chain-borrow-trial.jsonl) | — |
| Proof versus fold only on number-1140 | number-1140 | [10.00%](standalone-numeric-control.jsonl) | [10.06% in 5/5](standalone-numeric-trial.jsonl) | — |

The stack and application changes gained 22.19% against the
standalone traversal build. The additional proof improved
number-1140 by 10.06% in five wins. Its [incremental gain on
the complete response](standalone-direct.jsonl) was 0.97%.
These are separate comparisons. The proof is local to an
execution of the previously guarded fold.

The additional guard for private call targets protects
observable cache state after shared edits. Its own before
and after comparison was noisy. Keep it with the fold on
correctness grounds. The two arms ranged from about 290 ms
to over 560 ms in this comparison. Compare the complete new
stack to the bounded base before selecting anything.

The [separate 32-call profile](standalone-profile.json) covered
1,474 main-thread samples. Dispatch of an applied literal was
on the stack in 300 and evaluation in 208. The two paths may
overlap. Main-thread samples spent directly in dropping Value
totaled 215. The observer increased wall time from 11.792 to
11.798 s. All timing decisions use the uninstrumented binaries.

The last three full response screens share an identical base
binary. The combined change gained [2.74% over the chain](chain-to-both.jsonl)
and [2.13% over the predicate change](borrow-to-both.jsonl)
in five wins each. These two optimizations overlap. Prefer the
simpler version when the extra frames contribute little.
The additional checks include [one field, booleans and short
strings](borrow-micro.jsonl) and [the notification](borrow-notification.jsonl).

## Application changes on the bounded traversal base

Compare each variant directly against the fe7fd51e runtime
on the Studio. The table reports candidate medians in ms and
paired gains. Each comparison uses its own five A/A and five
A/B pairs. A separate test build for each variant retained
the same 245 expansion histories as the 07ff4846 control.
The probe checks 49 expressions from five different initial
states. All three explicit cache mutation examples agreed.
The native builds used for these numbers contain no probes.

| Change | Control threshold | Full ms | Full gain | One field | Notification |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fold with guarded lookup targets | [10.00%](corrected-fold-control.jsonl) | 288.907 | [24.01% (5/5)](corrected-fold-trial.jsonl) | [3.87%](corrected-fold-micro.jsonl) | [4.19%](corrected-fold-notification.jsonl) |
| Also borrow predicates | [10.00%](corrected-borrow-control.jsonl) | 246.485 | [35.05% (5/5)](corrected-borrow-trial.jsonl) | [18.05%](corrected-borrow-micro.jsonl) | [17.50%](corrected-borrow-notification.jsonl) |
| Also chain continuations | [10.00%](corrected-both-control.jsonl) | 240.710 | [36.57% (5/5)](corrected-both-trial.jsonl) | [20.64%](corrected-both-micro.jsonl) | [18.56%](corrected-both-notification.jsonl) |

On top of application folding and shared stack tests, borrowing
predicates saved [14.85% in 5/5](corrected-add-borrow.jsonl). Adding both
changes saved [16.64% in 5/5](corrected-add-both.jsonl).

## Resolve a shared macro edit before acceptance

Independent review found a behavior difference outside the
245 inventories. A second evaluator attached a different
compiled plan to a shared transformer. When the first evaluator
later called that transformer it took the interpreted path and
cached a conditional. The original fold could omit that fill.
After a shared edit it reported an unexpected callable error.
Drop the earlier fold version. The replacement requires live
plans for the affected helpers and expires the proof on plan
reattachment. It agrees with the baseline, including the
subsequent edit. Both new trials match all 245 inventories.

A separate probe edits the private literal predicate body from
the same evaluator and from a second evaluator. In the latter
case the first evaluator still used its earlier compiled
predicate. This behavior also occurred on the bounded traversal
baseline. Keep this as an open, pre-existing issue. The
performance change preserves both outcomes. [Test identities
and observations](shared-edits.json).

| Change | Control threshold | Full ms | Full gain | One field | Notification |
| --- | ---: | ---: | ---: | ---: | ---: |
| Borrow predicates alone | [10.00%](separate-control.jsonl) | 340.840 | [10.35% (5/5)](separate-trial.jsonl) | [13.70%](separate-micro.jsonl) | [12.08%](separate-notification.jsonl) |
| Borrow, stack, guarded fold and reattachment checks | [10.00%](reattached-control.jsonl) | 262.601 | [32.83% (5/5)](reattached-trial.jsonl) | [18.00%](reattached-micro.jsonl) | [17.44%](reattached-notification.jsonl) |

Compared directly against the standalone predicate change, the
guarded combination gained [26.93% in 5/5](reattached-direct.jsonl).
These runs use the same original schema-checked response and a
common M2 Max baseline build. Retain the earlier continuation
experiment as a separate patch. Only a fresh M4 Max comparison
against merged main decides acceptance.

## Recheck on merged main

The [M4 Max profile](main-profile.json) uses 24 calls of the
same schema-checked input and result. Sampling at a requested
1 ms interval covered a 2.13 s window inside the checked calls.
The sample contained 1,390 main-thread observations, including
343 directly in the step loop and 117 in live stack lookup.
The unobserved and observed calls averaged 244.973 and 258.804 ms,
respectively. Use these only for prioritizing work.
