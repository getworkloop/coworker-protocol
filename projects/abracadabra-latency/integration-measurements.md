# Audio-free proposal integration measurements

Measured December 7, 2026, against an isolated snapshot of the original
Abracadabra repro, using synthetic transcript text and no audio. Both arms
used the same original Callrec bridge, graph and worker. The baseline used the
snapshot's original RBel runtime and Codex adapter; the optimized arm overlaid
the merged runtime and adapter from `44ae59d` (#111). This is a staged
integration snapshot, not a deployed installation or the newer merged graph.
The current merged graph does not include the snapshot's Callrec bridge.

## Live integration comparison

Three sequential live Codex runs per arm, with warmed standard-mode builds
and Rust 1.95, saved the expected two proposals and transcript quotes in each
run. Times below are medians.

| Measurement | Original | Merged runtime |
| --- | ---: | ---: |
| Worker ready | 1.73 s | 1.73 s |
| First batch to saved | 13.36 s | 6.30 s |
| Second batch to saved | 29.00 s | 3.14 s |
| Second batch outside adapter/model interval | 26.57 s | 0.137 s |
| Second batch adapter/model interval | 2.37 s | 3.01 s |

The second-batch totals were 28.24, 29.00 and 29.26 seconds for the original
runtime and 3.14, 2.50 and 3.22 seconds for the merged runtime. A separate
deterministic fake-server pair produced identical captured requests and
semantically equivalent actions, with second-batch times of 24.97 seconds and
0.188 seconds. The fake server accepted the original graph's categories directly;
no category-translation shim was used.

The adapter/model interval includes local adapter work and is not a pure model
measurement. First-batch and worker-ready intervals are separate and cannot be
summed to obtain a precise end-to-end measurement. Three live runs per arm are
not enough to claim statistical significance. A 100 ms process monitor ran
during this comparison and could have affected timings.

## Start to first saved proposal

A separate instrumented study measured wall time from launching Callrec to the
first saved proposal. A transparent local proxy logged app-server message
methods and IDs; no audio or real meeting content was used. Both build modes
used Rust 1.100 and warmed caches. Live tests alternated in ABBAAB order.

| Measurement | Standard | PGO |
| --- | ---: | ---: |
| First saved, fake server, median of 5 pairs | 2.056 s | 1.636 s |
| Worker ready, fake server, median of 5 pairs | 1.628 s | 1.264 s |
| First saved, live Codex, median of 3 per mode | 7.440 s | 6.987 s |

All five fake-server pairs sent identical captured requests and passed the
expected action checks. All six live runs passed the proposal status and quote
checks. Live first-saved times were 7.435, 12.626 and 7.440 seconds for
standard and 6.792, 7.590 and 6.987 seconds for PGO. Model variation and the
small sample make the live difference uncertain; the controlled pairs show the
local startup savings more clearly. The first cold worker-ready measurement,
including compilation and training, was 38.2 seconds for standard and 67.2
seconds for PGO.

In three additional instrumented standard-mode runs using Rust 1.95, the first
turn from `turn/start` to `turn/completed` took 4.923–5.188 seconds.
The `model/list` request took 1–605 ms. An experiment omitted that request
and let the server choose its model, but failed: the server chose a configured
model the account could not use. The shortcut was rejected.

Measurements use local staging, are machine- and workload-specific, and include
instrumentation overhead. The results do not establish production deployment
latency. Start the worker and warm the PGO build before serving traffic when the
deployment model permits it.
