# Live Codex initialization on merged main

On merged main `d9940f9a`, the newer `codex-app-server` implementation loaded by
`codex-model.rbel.md` uses `std/json/encode` and `std/json/decode`. The older
`codex.rbel.md` adapter still uses the deprecated host-bridge helpers. A live
initialization-only run launched local `codex-cli 0.174.0`, completed the
handshake and stopped the child. No prompt or model turn was sent. The traces
record operation names and timings, not message or response contents.

Three alternating pairs on the same optimized native executable compare a
runtime trace with the same untraced initialization (`rbel-codex-d994-pairs.json`).
Traced process wall times were 1.191, 1.141 and 1.145 s; untraced times were
1.167, 1.162 and 1.124 s. These few samples suggest no large trace overhead but
are insufficient for a precise overhead estimate. Other builds were active.

The recorded evaluation lasted 0.984–1.026 s across the three trace runs.
Waiting for the subprocess response accounted for 143–150 ms. The interval
from read completion to the next host JSON encoder call was 805–846 ms. This
interval includes `std/json/decode`, response checks and preparation for the
next message. The runtime trace does not separate those operations, so it does
not prove which function accounts for the interval. Request preparation after
subprocess start and before the first host encoder call took about 24–26 ms. These are elapsed wall intervals,
not additive CPU costs across nested spans. Raw traces are in this directory.

A separate selected-function profile on the preceding main revision `a5b81303`
(`rbel-codex-handshake-functions.tsv`) completed but reported `inconsistent=true`, pending frames and crossings. Its
function durations are not reliable and must not be used for attribution. The
next useful diagnostic is a valid function profile or a controlled replay with
independently timed decode and validation, checked against the same response
shape. The result does not identify the cause of the previously reported
30-second send or multi-minute decode.

To repeat a traced handshake, set a fresh trace filename in `trace.rbel.md`,
then run:

```sh
direnv exec . ./coworkers/bin/rbel projects/rbel-performance/results/codex-handshake-2026-12-10/trace.rbel.md
```

The earlier `a5b81303` samples and their paired trace files are retained for
comparison; that revision predates the refreshed JSON startup-image certificate.
