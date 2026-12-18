# What does a longer history cost?

Start with Echo’s empty poll. At 256 completed responses it took **172 ms**
to establish that no work remained. Replaying the session reads took
109 ms. Searching the records alone took 33 ms. A faster record search
could help, but it leaves much of the cost of rechecking each response.

## Echo

[The worker](../../../../../../projects/rbel-log/runner.rbel.md) calls
[`cwr/next--response`](../../../../../cwr/runtime.rbel.md)
again after replying. The [fixture](echo.rbel.md) uses Echo’s pack and
session setup with two synthetic versions per response. The poll scans
oldest first. Each historical pending row that matches the worker triggers
a read of its current state, which is already completed.

Median milliseconds per call across five processes, by response count.

| Operation | 4 | 16 | 64 | 256 |
| --- | ---: | ---: | ---: | ---: |
| Empty poll after completions | 2.78 | 9.34 | 39.25 | 172.02 |
| Empty poll with another integration on older rows | 1.40 | 4.49 | 18.36 | 73.45 |
| Replay session reads | | | 23.45 | 108.68 |
| Replay record searches | | | 5.89 | 33.39 |

The second poll keeps the history length and fails the integration check
just before the read. The replays use the same ordered references as the
first poll. They overlap with one another and include their own loops and
checks, so their timings cannot be added or subtracted as exact costs.

For N responses the latest versions sit at positions 1, 3, …, 2N−1.
A linear lookup from the head for each pending row examines N² records,
or 65,536 at N = 256. This is a prediction from the fixture layout.
Elapsed poll time grew 4.4× when N grew from 64 to 256.

## Text Adventuring

The [Dungeon Crawler fixture](dungeon.rbel.md) adds versions of the GM
inbox to the prepared graph. Each pair uses the same session and grant.
Both reads check the checkpoint, version and inbox contents.

| Median ms per read | 4 updates | 16 | 64 | 256 |
| --- | ---: | ---: | ---: | ---: |
| Latest | 0.241 | 0.238 | 0.262 | 0.310 |
| Checkpoint zero | 0.249 | 0.235 | 0.265 | 0.759 |

At 256 updates, the original read costs 2.45× the latest read. Keep
this as a correctness and latency check for any shared lookup strategy.
A cache keyed only by resource reference would return the wrong version.

## Next experiment

Profile the repeated session reads within one poll. Separate session
resolution, grant checks and version searches before choosing what to
reuse. Keep the caller unchanged. Test [completion order](test-echo.rbel.md)
and [grant enforcement](test-dungeon.rbel.md) after a successful read.

Use `echo-stale-256` as the primary measure. Aim for at least 10% lower
median time (about 155 ms on this machine) including planning overhead.
Use a fresh paired baseline, check smaller histories and GM reads for
regressions, and follow the [Echo acceptance plan](../../echo-performance.md)
before claiming a whole-turn gain.

## Reproduce

From the repository root in the PGO development shell, run the behavior
checks and collect five samples per workload. Each process checks its
expected answers before timing. The native driver reports seconds per call.
Echo averages three calls per sample and Dungeon Crawler averages twenty.
Setup, process startup and graph construction are outside the timers.

```sh
set -e
unset RBEL_PLANNER_STATS RBEL_TRACE RBEL_AOT_DISABLE RBEL_FUNCTION_PROFILE RBEL_OBSERVE_DIR
export RBEL_BUILD_MODE=pgo
p=areas/performance/projects/rbel-performance/benchmarks/history
coworkers/bin/rbel test --dir "$p"
for round in 1 2 3 4 5; do
  for name in echo dungeon; do
    coworkers/bin/rbel --benchmark "$p/$name.rbel.md"
  done
done
```

[Raw samples in seconds](samples.csv) were collected on an Apple M4 Max
running macOS 27.2.1 with rustc 1.100.0 at fixture revision `6c7a7003`
on top of `8c33b682`. These are local component measurements. They exclude
SQLite, message submission, the worker handler and game turns. Each Echo
case has its own session, so small differences in session lookup depth can
also affect the timings.
