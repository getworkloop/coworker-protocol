
## December 16 — A bounded prefix restores probes but misses early searches

Local candidate 91d5e4fd on 37d22e28 indexes at most 512 rows and passes matching rows in order followed by the live unindexed tail to the existing evaluator. The instrumented run used the same integration tree 4f850eb3 as the previous diagnostic, with the candidate applied. No PGO or timing conclusions.

Across durable Echo turns 47–60, 28 builds served 1,400 indexed probes, matching the 1,024-row diagnostic. Each probe checked one row. Completed unindexed scans recorded 28,042 visits. Another 182 unindexed searches exhausted the 512-cell budget, adding 93,184 visits before fallback. These visits were absent from the older completed-scan metric. Exhaustions grew from zero at turn 47 to 26 at turn 60. On turn 60 the first 13 deep scans on a new root exhausted the budget before two completed scans triggered promotion.

All 60 replies and restart passed. Both modes passed 208 focused tests each and agreed on version bounds, misses, identity and mutation up to 1,025 filler rows. Echo ordering and Dungeon Crawler grant denial passed in both modes, though those two fixtures built no index. History diagnostics produced 7 builds and 3,887 probes for Echo and 4 builds and 57 probes for Dungeon Crawler.

Next test counting exhausted nonempty scans toward promotion before falling back. Verify early deep lookups, cycles, grant changes with active indexes and short-search overhead. The prefix also adds a bounded cycle check on long inputs. Keep both drafts pending performance acceptance.

[Policy observations](trace.csv) and [indexed scans and budget exhaustions](indexed.csv) follow the [prior diagnostic](../durable-diag-354/README.md). Rows 61 and 62 in indexed.csv are restart queries. Count exhausted searches before returning to ordinary evaluation and completed indexed cells separately from linear scans.
