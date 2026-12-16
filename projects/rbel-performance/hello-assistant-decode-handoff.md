# Unblock Hello Assistant JSON decoding

Hello Assistant's Codex receive path uses `std/json/decode`, but a live
two-message exchange spent more than a minute at full CPU and was stopped.
The small wire-format check passes. The same exchange completed using the
deprecated decoder; this is evidence of a performance problem, not a measured
baseline for a particular JSON message.

Make the real exchange usable with `std/json/decode`. Capture a sanitized,
representative Codex app-server `thread/start` response as a reusable fixture;
document its exact byte size and expected complete decoded value. On this Mac,
measure decoding in an already initialized RBel process, excluding fixture
construction and initialization. Success is a median under 100 ms over five
runs, plus a successful real two-message Hello Assistant exchange. Record the
baseline and candidate measurements and their build identities. Preserve JSON
and Bel behavior, and follow [RBel's performance constraints](../../areas/rbel/INTENT.protected.rbel.md)
and the [performance project intent](INTENT.md). Prefer VM improvements; do not
replace the requested standard decoder with the deprecated bridge. Further
optimization can follow after the representative case and live exchange pass.

Relevant work: [Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md),
[Codex adapter](../../areas/cwr/adapters/codex-app-server.rbel.md),
[wire check](../../areas/cwr/adapters/codex-wire-check.rbel.md), and the existing
small synthetic [JSON benchmark](../../../coworker-protocol--json-decode-benchmark/areas/rbel/benchmark-json-decode.rbel.md)
in another checkout. The latter is a small notification, not evidence that a
full `thread/start` response is fast. The checkout contains unrelated uncommitted
work; preserve it. Use an isolated checkout if needed.

## Current handoff

Work is assigned in the visible Workspace 12-10-26 conversation
`cwp://local.randalls-macbook-pro/runtimes/2f27471b0c12f0bb63745be03b1a2a4d81b8a0a60bb1f79ead4106d8fe8c5616/conversations/82f88e0c11374c279237f9f4fcd057c7`.
The earlier invocation outside the visible workspace was stopped before this
one started. The isolated checkout
`coworker-protocol--hello-json-decode`, branch `work/hello-json-decode`, contains
`areas/rbel/benchmark-fixtures/codex-thread-start-sanitized.json` (1,784 JSON
bytes plus newline) and `areas/rbel/benchmark-codex-decode.rbel.md`. The first
correctness check was stopped while still running, so the expected value is
unverified and no baseline timing or fix has been recorded. Another RBel build
was running concurrently.
