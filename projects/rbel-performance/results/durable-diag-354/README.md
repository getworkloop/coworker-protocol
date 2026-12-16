
## December 16 — Why durable Echo loses indexed lookups

The 512-row index construction limit in #354 explains the drop in indexed lookups. Two diagnostic sessions on 37d22e28 plus 2dee2a41 matched through turn 45. At turn 46 only one of two builds succeeded with the original limit. Across turns 47–60 all 28 attempts failed. Raising just the construction limit to 1,024 restored all 28 builds and 1,400 probes over those turns. Recorded linear scan visits fell from 333,312 to 28,042. Both sessions passed all 60 replies and restart checks.

Even the original rule served 478 probes from 31 builds during turns 1–20. The earlier neutral timing result therefore warrants investigation of construction cost and remaining work. Both limits yielded the same history benchmark counts, with 7 builds and 3,887 probes in Echo and 4 builds and 57 probes in Dungeon Crawler.

No timing claim. The higher cap can move the failure later and the 512-cell scan limit still applies. Keep the change diagnostic only. Next count fallback after scan exhaustion and evaluate a bounded partial index that resumes scanning the uncovered tail while preserving order, identity, version checks and mutation invalidation. Repeat short-search, grant and recovery checks before timing. Standard PGO launcher acceptance remains open.
## Reproduction

Use the same integration tree as [the Studio screen](../studio-planner-354/README.md). Apply the diagnostic changes in an isolated worktree. Count nonempty row selections, changes of root pointer and mutation revision before resetting the policy, completed linear scans and their recorded lengths, and each index construction outcome. Emit the existing cumulative planner report after each host input line. Take differences within each process for row probes. The second diagnostic changes only the loop limit in row_index.rs build from 512 to 1024. The linear search budget remains 512 in both.

Build each host with the pinned .#pgo shell and projects/rbel-log/build.sh using --no-pgo. Set RBEL_BUILD_MODE=planner and RBEL_PLANNER_STATS=1. Run each history benchmark with the host's --benchmark option, then use benchmarks/echo-probe/conversation.py with --host pointing to that host, --turns 60 and a fresh output directory. Do not use instrumented latencies for acceptance.

Step 0 queries coworkers. Steps 1 through 60 are consecutive Echo requests. The last two steps verify state and history in a fresh process. Visits count cells in scans recorded by the policy. They omit interrupted scans, index construction and work performed by ordinary evaluation. Root and revision changes can coincide. Build attempts count the repeated-search rule only.

[Original limit](512.csv) and [raised limit](1024.csv)
