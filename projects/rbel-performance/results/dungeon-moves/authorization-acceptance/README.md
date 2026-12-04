# Original Dungeon authorization acceptance

The 1 ms graph benchmark runs the original `cwr/demo-authorize` path for the GM's `read-resource` grant. It uses the standard lock and returning error handler, batches 20 calls, and verifies the actor and original graph identity with `(gm t)`.

The benchmark extends PR #69 at `5c647854`, whose runtime matches merged main `2eaf829`.

All setup runs before the first case. The official case reuses `bench-gm` so the older cases retain their session lookup positions. The diagnostic opened the player session before the GM session. Both fixtures find the GM in the first row. The six preceding cases are byte-identical to the earlier PR head.

## Diagnostic evidence and fixture discovery

Three corrected samples passed all 16 diagnostic expectations each. Full GM authorization measured 2.681265 ms (2.676746–2.705854). Player authorization measured 2.663581 ms (2.653783–2.665013). The GM acceptance case represents this miss in the suite. [Diagnostic samples](results-public-eval/summary.tsv)

The grant scan, predicate and its individual checks all came in under 1 ms. The inline and prepared `some` controls measured 0.622 and 0.637 ms for GM, and 0.607 and 0.619 ms for the player. These inclusive timings overlap the full authorization case and use different public evaluation paths.

The private `timing=closure` attempt failed before collecting measurements with `unbound symbol: dyn`. The correction uses public evaluation with the original fixture expressions, dynamic bindings, call counts and expectations. [Fixture history](diagnostic-history.md)

## Full-document verification

Five serial runs of the complete graph document passed all 35 expectations on the unchanged main-equivalent binary. The GM acceptance median was 2.712623 ms, with a range of 2.666863–2.959062 ms. It exceeds the 1 ms target and 1 ms buffer. [Full graph samples](graph-five/summary.tsv)

To reproduce, run from the repository root with an already-built main-equivalent native binary.

```sh
direnv exec . python3 projects/rbel-performance/results/dungeon-moves/authorization-acceptance/verify-graph.py \
  --binary /tmp/rbel-len-source-replay/rbel \
  --source-root . \
  --output /tmp/rbel-authorize-graph-replay
```
