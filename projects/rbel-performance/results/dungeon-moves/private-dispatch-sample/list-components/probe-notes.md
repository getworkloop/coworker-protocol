# Private list components, independent merged 2eaf829

CPU released after the one diagnostic pair and three corrected baseline samples. No production source, benchmark suite, worktree or branch was changed. This is diagnostic evidence, not an optimization.

## Coverage and exact replay

observer.patch adds a read-only observer at canonical private Closure Step::Call entry, before AOT selection. It records some/reduce/map only. Named callback identities use the immutable phase-start root snapshot; anonymous callbacks are bounded structural fingerprints (not unique closure identities). Primitive indices2/3/4 are Join/Car/Cdr. Input spine inspection is bounded2048 with actual repeated-cell detection. Thus proper/dotted/cyclic/bounded labels are observations, not evaluator acceptance rules.

All selected Step::Call entries are counted, without systematic sampling. Ordinary compiled direct helper calls bypass run_machine and are absent. Counts describe this merged baseline's dispatch coverage; they cannot reconstruct whole-move helper invocation counts or CPU time. The extra all-entry identity lookup, shape walks and serialization perturb timings. Control/diagnostic elapsed times, seconds:

| Phase | Control | Diagnostic |
| --- | ---: | ---: |
| Startup | .018 | .171 |
| Load | 18.851 | 19.062 |
| Bell | .248 | .285 |
| Exit | .277 | .321 |

Both workflows completed with zero providers. pair-parity.json independently checks identical original submissions and exact rendered output after removing only anchored known marker lines. All raw reports and full transcripts remain under pair/. observer-source-proof.json contains source and binary hashes. First build.log failed only because diagnostic callback fingerprinting accessed private body; build-retry.log builds the corrected scratch visibility declaration. observer.patch includes that declaration.

## Observed mix

| Private helper/callback | Bell entries | Exit entries |
| --- | ---: | ---: |
| some, all callbacks | 30127 | 40346 |
| some no | 19597 | 27841 |
| some atom | 9399 | 11617 |
| reduce, all callbacks | 29212 | 36199 |
| reduce join | 29212 | 36175 |
| map, all callbacks | 11684 | 16440 |
| map car | 5062 | 7187 |
| map cdr | 4695 | 6725 |

Some input lengths0/1/2 account for29260/39642 entries; all other observed inputs also have proper finite spines. Reduce join shape counts:

| Length | Bell | Exit |
| --- | ---: | ---: |
| 1 | 13940 | 17372 |
| 2 | 13940 | 17372 |
| 3 | 1322 | 1423 |
| 4 | 10 | 8 |

The matching length1/2 counts are consistent with original cons `(reduce join args)` and its recursive base call. They are not independent summed costs. No parent/child ownership tracing was added, so this is not proof every such call originates in cons. Full callback×shape distributions, including anonymous fingerprints, are in shapes.json and summary.json.

The original equality body directly uses some atom; those9399/11617 entries are a substantial baseline mix that may change under pending binary equality PR71. Map car/cdr and reduce join also serve evaluator/expander/list construction; the observer does not attribute them wholly to equality. This experiment does not incorporate PR71 or other unmerged candidates.

## Clean baseline components

The baseline binary is /tmp/rbel-len-source-replay/rbel, SHA cee925b837e678f55a7cc543ee8ba5fde23ae02cd6ff659756b8164ee521e0c3. The exact scratch document is source/areas/rbel/private-list-components.rbel.md, with input SHA in component-input-proof.json. All three serial sweeps run under trusted checkout direnv; component-stages.json preserves commands and statuses. Prepared original callback/argument cells and caller closures are created outside the existing closure timer. Results are checked outside the timed loop. Values below are microseconds per wrapper/callback operation, median [min,max] across three samples:

| Original operation and exact prepared input | Asserted result | µs median [range] |
| --- | --- | ---: |
| some atom `((a) (b))` | nil | 1.329 [1.315,1.373] |
| some atom `((a) b)` | (b) | 1.066 [1.058,1.143] |
| some no `((a) (b))` | nil | 1.308 [1.303,1.348] |
| atom `(a)` | nil | .076 [.075,.079] |
| no `(a)` | nil | .061 [.060,.064] |
| reduce join `(a b)` | (a . b) | .981 [.971,.983] |
| reduce join `(a b c)` | (a b . c) | 1.437 [1.431,1.440] |
| join a b | (a . b) | .090 [.089,.091] |
| map car `((a) (b))` | (a b) | 5.554 [5.539,5.637] |
| car `(a)` | a | .061 [.061,.062] |

Separate effectful proof wrappers record callback inputs. Some atom on `((a) b)` records exactly two calls, reverse event list `(b (a))`, and `(id result (cdr xs))` is t, proving exact returned tail identity. Reduce join on `(a b c)` records exactly two calls in right-fold order (b then a), reverse event list `(a b)`, and result `(a b . c)`. Their one-call timings are fixture checks, not performance claims. All12 expectations passed in each of three corrected sweeps. First attempt used nonexistent private `do`; baseline failed unbound symbol before count proof. Original fixture, stdout/stderr and stage status remain under fixture-failure-private-do/. Corrected sequencing uses private let, with identical callback effects and expected results.

These recursive wrapper timings must not be multiplied by recursive entry counts: that would count nested work repeatedly. Callback-only results help distinguish callback cost from traversal/call overhead, but subtracting them does not isolate an exclusive VM interval.

## Tier and public route limitations

Every measured clean private component is far below1ms. These fixtures are ready for reproducible component comparison, but do not justify new official1ms cases. Closure timing intentionally invokes original private helpers. The real observed graph/session some callbacks establish private traversal during the ordinary Dungeon lock/error context, but do not prove a newly written public some expression with these different callbacks selects an identical admission route. No official public case was added. Before promotion, instrument or assert the exact public entry's actual fast-library admission under standard lock/err; fallback parity alone is insufficient. Public fallback, compiled direct helpers and callback construction are separate capabilities.
