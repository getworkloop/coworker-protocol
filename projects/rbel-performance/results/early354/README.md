
## December 16 — Count exhausted scans before ordinary evaluation

Local b8d86814 builds on 91d5e4fd. When a linear search uses all 512 cells and another row remains, record the work before returning to ordinary evaluation. Keep the two-search threshold and the 512-row prefix. The diagnostic used the same 4f850eb3 integration and probe as the previous partial index experiment.

Over durable Echo turns 47–60, exhausted linear scans fell from 182 to 50 (26 to 4 at turn 60). All 1,582 indexed searches completed within budget. Unlike the previous trace, the 28,628 linear visits already include exhausted scans. Indexed cells rose from 1,400 to 6,950 as probes began searching the live tail. Across both paths the counted cells fell from 122,626 to 35,578. These counts omit construction and ordinary evaluation. No latency claim. Another build ran during diagnostics.

All 60 replies and restart checks passed. Both modes passed 208 focused tests and the version, identity, mutation, order and grant examples. The grant example did not exercise an active index. Next measure the clean PGO integration bb71595a with diagnostics off. Check further tail growth and index invalidation on grant changes before considering a merge.

[Policy observations](trace.csv) and [indexed cells and exhaustion](indexed.csv) use the [previous protocol](../partial354/README.md) with exhausted scans now recorded. Exclude step 0 and both restart queries from turn totals.
