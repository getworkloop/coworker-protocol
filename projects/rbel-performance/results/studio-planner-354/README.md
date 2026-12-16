## December 16 — Durable Echo with both reviewed fixes

On Randall’s M2 Max Studio, enabling planning on the standard PGO host (#339 at 2dee2a41 plus #354 at 37d22e28) won **one of five** alternating pairs. Median paired time increased 0.70% (7.49 ms across 20 turns). Calibration showed 0.62% median absolute variation across five identical pairs. The result missed the 2% screening floor and four-win criterion. No confirmation run or reliable regression claim.

| Median | PGO | PGO with planner |
|---|---:|---:|
| Total request time | 1075.34 ms | 1082.83 ms |
| Turn 1 | 33.65 ms | 33.77 ms |
| Turn 10 | 52.20 ms | 52.83 ms |
| Turn 20 | 75.42 ms | 75.70 ms |
| Turn 20 RSS | 37792 KiB | 37904 KiB |

Both arms first exceeded the 35 ms median budget on turn 3. All 400 replies and 20 restart checks passed including calibration. This exploratory comparison leaves the 256-response empty poll and 1,000-turn target unverified on this build.

Keep both drafts open. Next, measure index builds and reuse on durable sessions separately from timing. Compare the original planner with #354 on short searches, echo-stale-256 and Dungeon Crawler gm-original-256. Complete launcher acceptance separately on the reference machine.
### Reproducing the Studio comparison

The question was whether enabling planning reduces total warm request time over the first 20 durable Echo turns by at least 2% beyond normal variation. This measures all enabled planner rules together. It does not isolate the repeated-search rule or compare PGO with an untrained build.

Use the tree produced by `git merge-tree --write-tree 37d22e288b2c0857587e75ae29f4cde795815c9d 2dee2a41c361540d229756d27e1ecab4b33804c4`. Verify tree `d48656620b0dae619ea490513a7cd46e39b188f1`. In the pinned `.#pgo` shell, set `RBEL_BUILD_MODE=pgo` and run `projects/rbel-log/build.sh "$PWD/../rbel-log" --pgo` once. Use the nine standard training profiles without Echo. Keep diagnostics off.

For every session run `RBEL_BUILD_MODE=$mode python3 projects/rbel-performance/benchmarks/echo-probe/conversation.py --host "$PWD/../rbel-log" --turns 20 --out "$fresh_directory"`. Each session starts a new database, warms up with a directory query and checks replies and persisted state after restart. The primary metric sums ask_ms within a session, excluding startup and restart.

In [the raw samples](turns.csv), even pairs run A then B and odd pairs reverse that order. For five calibration pairs both arms use pgo. Set the floor to the larger of 2% and twice the median absolute paired percentage difference. For five screening pairs, A uses pgo and B uses combined. Calculate each gain as 100 × (1 − B/A). Require four wins and the median gain to meet the floor to advance to ten fresh pairs. The Studio is exploratory. Reference-machine acceptance and independent workload checks remain separate.
