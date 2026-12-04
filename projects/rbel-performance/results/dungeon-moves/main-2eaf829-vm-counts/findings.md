## VM dispatch and macro counts on merged main

An instrumented native build from `2eaf829` counted VM events during each of the two original move submissions. Both moves completed with exact submitted source and rendered output parity against the clean control after removing the two anchored report lines. Named closure identities were snapshotted at Enter. Per-identity terminal route counts sum to the counted entries. This diagnostic adds no clocks to dispatch and measures frequency. Generated direct helper calls can bypass the counted entry points.

| Event | Bell | Exit |
|---|---:|---:|
| Private VM dispatch iterations | 3,141,397 | 3,579,227 |
| Private closure entries | 643,966 | 741,887 |
| Generated AOT accepted | 313,486 | 361,386 |
| Generic closure body fallback | 313,552 | 360,307 |
| `Value::pair_at` calls | 978,104 | 1,067,772 |
| Generic `host-expand-pattern-fn` entries | 40,140 | 42,721 |
| AOT `bootstrap-expand-fn` entries | 40,050 | 42,637 |
| Region template reuse / cold or invalidated | 218 / 47 | 249 / 47 |
| Canonical bridge rows examined | 924 | 924 |

The unchanged pattern-aware `fn` transformer calls the AOT parameter classifier and delegates simple parameter lists to the existing AOT `bootstrap-expand-fn`. The nearly equal counts suggest profiling the generic wrapper and its simple path next. The counters observed 12 canonical bridge initializations in each move. Reuse and dispatch counts help choose what to time. They do not assign a share of the existing guard lifetime profile to bridge construction.
