# Second #225 verification on clean #224

The [M4 Max report](report.md) for `1095e678` failed under material-v1.
Keep this failure separate from later acceptance. The three-pair groups
passed a 3.01% A/A floor. The full decode improved 9.79% in all five
screening groups and 10.11% in all [ten swapped groups](primary/confirm.jsonl),
saving 4.593 ms per operation. Plain and notification improved 4.93% and
4.06%. All nine small inputs improved.

Correctness took 89.18 seconds against 95.55 on #224. Three CI checks
passed. First-row lookup repeated at +21.69% or +167 ns against #213.
All 65 cases at [two path lengths](micro-locations) against both references
cleared both thresholds in combination. The 32-item traversal improved
89.69% and 89.87% against #224. At length 8, integer comparison added
166.5 ns against #224. Eight-cell append and predicate search added 250.5 ns
and 229.5 ns against #213. Check the 8,000-call replays again before certification.

## Terminal investigation

The [suite](suite.txt) measured 999 ms (796–1,028) for terminal startup
against 804 ms in both references, a 24.25% increase. The native cold
startup case improved from 14.589 ms to 12.883 ms. The terminal phase
includes Nix and the launcher through the first real PTY prompt.

Use the original provider-free Dungeon driver and its prebuilt option.
Prime both matched locations once per reference. Keep five alternating A/A
pairs, five screening pairs and ten fresh pairs with swapped locations.
Check the [whole transcript](terminal/transcript.json). The records include
hashes of the original driver output and distinguish launcher messages
preceding the REPL. Keep every full elapsed time. Against #224 two copies
of the same baseline reported Nix downloads in one control pair and took
977 and 1,547 ms.

The ten swapped pairs yielded these medians. Positive changes mean slower.
The median paired change can differ from the difference of the two medians.

| Reference | Phase | Reference ms | Candidate ms | Paired change ms | Change |
| --- | --- | ---: | ---: | ---: | ---: |
| #224 | `startup` | 774.5 | 774.5 | +8.5 | +1.12% |
| #224 | `load_prepared_adventure` | 953.5 | 844 | -104 | -11.28% |
| #224 | `examine_bell` | 19 | 19 | -0.5 | -2.50% |
| #224 | `leave_crypt` | 21 | 20 | -1 | -4.76% |
| #213 | `startup` | 757 | 771 | +4 | +0.53% |
| #213 | `load_prepared_adventure` | 1544.5 | 850 | -694.5 | -45.05% |
| #213 | `examine_bell` | 42 | 19 | -22.5 | -53.66% |
| #213 | `leave_crypt` | 46.5 | 20 | -26.5 | -56.98% |

The original slowdown did not repeat. All 84 driver runs completed with
zero provider calls. The submitted text and REPL output matched exactly.
Retain the rejected run and require a new complete verification.

## Preserve live VM source

While investigating disjunction we found an older problem. A peer write
could leave a compiled VM program active after its source changed. The
[diagnostic](aliases/trial.txt) on 1095e678 shows the difference between
the owner and peer. The disjunction experiment was absent in this run.

Run the new Rust tests matching `vm_source_alias_` with just the test
additions in base.rs against [#224](aliases/main.txt). The original missed
all five cases. The [first fix](aliases/first-repair.txt) rechecked the
decoded fields after a possible edit. It still gave the old value when
the left operand wrote through a fresh but equal spine belonging to the
nested right call. The outer call has already read its operand slots.
The nested call reads its slots later.

Require every decoded link to retain its compiled syntax mark during
revalidation. Otherwise evaluate the current program in the VM. The
[revised check](aliases/second-repair.txt) passed all 22 targeted tests.
The five alias controls [also passed](aliases/without-aot.txt) under
`RBEL_AOT_DISABLE=1`. The checks include restored images and an actual
interpreter control using the same form and lexical environment.
[Input digests](aliases/inputs.json) identify the local probes.
