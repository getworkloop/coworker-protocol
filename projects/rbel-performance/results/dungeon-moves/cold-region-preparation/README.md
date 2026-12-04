# Public region preparation during Dungeon moves

A separate diagnostic build from merged `2eaf829` timed coarse stages of region preparation during the original two move submissions. The replay completed with zero provider calls. Submitted source and rendered output in all four phases matched the clean control after removing the two diagnostic reports. The offline sweep verified interval ancestry and accounted for each nanosecond once at the deepest measured stage.

| Stage | Bell attributed time | Exit attributed time |
|---|---:|---:|
| Cold dependency discovery | 7.557 ms | 8.738 ms |
| Cold Bel lowering | 8.101 ms | 8.849 ms |
| Descriptor, captures and key | 0.531 ms | 0.682 ms |
| Cache lookup and validation | 0.336 ms | 0.445 ms |
| Canonical bridge filtering | 0.287 ms | 0.397 ms |
| Factory arguments and call | 0.081 ms | 0.142 ms |
| Entire measured region union | 17.083 ms | 19.487 ms |

Each move reached 47 cold template paths. Dependency discovery declined on 26 and accounted for 5.035 ms during bell and 5.972 ms during exit. Of 21 attempts that reached Bel lowering, 19 declined and accounted for 7.772 and 8.447 ms. The two successful lowerings accounted for 0.329 and 0.402 ms. Canonical bridge filtering ran 12 times per move and examined 924 rows. Source and dependency work therefore take priority over bridge filtering in the next diagnostic.

The stages measure instrumented wall intervals. Nested inclusive spans overlap, and final prompt drawing and report serialization occur outside the accounted phase. The largest individual cold stage took under 1 ms in each move. A whole preparation reached 1.093 ms once in the exit trace, which calls for a matched component measurement before assigning a benchmark. [Stage summaries](analysis/summary.tsv) · [Raw PTY capture](run/diagnostic.json.gz)

The raw capture contains each stage's start, end, parent and preparation identity. Decompress it and use `analyze.py` to regenerate the raw event tables and exclusive interval segments. The instrumentation patch and pinned clean control are included.

## Cold-stage decomposition

A second matched trace split the internal cold stages on the same merged runtime. It passed the exact workflow and interval checks. Whole-globe binding collection accounted for 2.459 ms on bell and 2.477 ms on exit. Dependency traversal accounted for 5.052 and 5.072 ms. All 26 dependency declines per move exhausted the 2,048-node budget. The work on those declines accounted for 3.600 and 3.636 ms.

The Bel lowerer itself accounted for 6.961 ms on bell and 6.926 ms on exit. Nineteen calls per move returned `nil`, accounting for 6.734 and 6.700 ms. All 21 calls per move returned successfully at the Rust result boundary. In particular, the `public-plan-lookup-budget` error path registered zero events. Building the bridge rows for the lowerer accounted for about 0.7 ms per move and factory construction about 0.03 ms. Inspect the lowerer's repeated lookups before changing guard policy. [Detailed timings](cold-split/analysis/summary.tsv) · [Outcomes and counts](cold-split/analysis/outcomes.json) · [Raw PTY capture](cold-split/run/diagnostic.json.gz)

## Bounded lookup counts

A count-only addition to the exact matched cold replay recorded `public-plan-cell` calls inside the 21 Bel lowerer attempts per move. In each move 424 calls used the exact current globe and the shared 512-cell fuel object. They all hit. Those calls inspected 135,714 list cells during bell and 136,108 during exit, with the deepest hit at position 467 and 468 respectively. Another 78 lookups per move read other lists and inspected 7,982 cells. The original submissions and rendered output matched with zero provider calls.

The canonical globe accounts for about 94% of counted lookup traversal. This supports testing reuse of the VM's existing binding index with the same first-cell identity and depth bound. The counts establish work volume. Measure a frozen indexed candidate before attributing any portion of the lowerer's wall time to the traversals. [Lookup distributions](lookup-counts/analysis/lookup-summary.tsv) · [Raw PTY capture](lookup-counts/run/diagnostic.json.gz)
