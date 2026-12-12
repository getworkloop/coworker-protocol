# JSON control table traversal experiments

**Rejected.** The first traversal changed behavior when programs replaced numeric helpers. The second version fixed those cases but slowed Boolean decoding. The [third trial](local-bindings/README.md) failed on an in-place edit to a function body. No traversal version should ship.

## Initial traversal trial

The [reader](../../../../areas/rbel/stdlib/json/json.rbel.md) copies the first
32 character rows for every string. Walking two lists together avoids
repeated subtraction. The list of ASCII control names supplies the count.
The entries still come from the current character table. Rebinding `first`
or `map` selects the previous expression. The implementation stays in Bel.
The compiler fingerprint changes because the JSON source is bundled in
the startup image.

## Paired results

Apple arm64, Rust 1.100.0, optimized native PGO binaries, baseline
`9e40623fa64a72d990ce1eb71cbbf8c885b9bd88`. Each process checks the
complete expected value before timing in the same evaluator. The table
shows medians in milliseconds. Gain is the median of the within-pair
percentages. All listed workloads improved in every pair.

| Workload | Pairs | Baseline ms | Candidate ms | Gain |
| --- | ---: | ---: | ---: | ---: |
| One-character string | 10 | 16.790 | 3.593 | 78.38% |
| Eight-character string | 10 | 24.724 | 11.654 | 53.05% |
| One Boolean field | 10 | 22.991 | 9.486 | 59.27% |
| Eight Boolean fields | 5 | 167.810 | 60.218 | 64.12% |
| Full response with schema | 5 | 3,648.216 | 2,440.982 | 33.24% |
| Full response without schema | 5 | 3,626.979 | 2,405.466 | 33.94% |

The one-character decode was the primary metric. [Baseline noise](noise.jsonl)
was 3.27% median absolute difference. A [compiler experiment](typed-screen.jsonl)
failed the 10% threshold with one win. The Bel traversal cleared it with
5/5 [screening](control-screen.jsonl) and 10/10 [confirmation](control-confirm.jsonl)
wins. See the [44 additional probes](scaling-pairs.jsonl), [schema pairs](response-pairs.jsonl)
and [plain pairs](plain-pairs.jsonl). The full response remains well above
the first 100 ms milestone.

The [sanitized input](../../benchmarks/codex-thread-start-sanitized.json)
came from the [Hello Assistant handoff](../../hello-assistant-decode-handoff.md).
A separate Python JSON parse reproduced the entire expected Bel value.
Object members retain source order, arrays become lists, false and null
become nil, true becomes t and the three timestamp values use compact
integer literals. The adapter schema checks the outer object. Loading
the adapter and reading the file are outside the timed interval.

## Verification

The [candidate suite](controls-suite.txt) and [original suite](../9e40623-suite.txt)
contain the same 130 IDs. No case crossed from meeting to missing its target.
All five optimized correctness runs passed, with median time up 2.51%
from 86.99 s to 89.17 s. The reader paste improved from 0.436 to 0.403 ms,
and bootstrap closure calls stayed at 150 ns. The small notification fell
from 136.116 to 69.398 ms.

The one-byte read was 12.36% slower in the separate runs. [Ten fresh
pairs](read-check.jsonl) showed a 3.53% slowdown. The new single-call
empty-array probe was 19.36% slower in five pairs. Repeating it with
[20 checked invocations per process](repeat-array.py) gave 2.19% median
absolute variation in five baseline pairs and a 2.64% slowdown in
[ten new pairs](array-check.jsonl).

Six compiler tests, [16 JSON checks](../json-decode-2026-12-10/correctness.rbel.md),
[two rebinding checks](../json-binding-fix-2026-12-10/regression.rbel.md)
and two new prefix examples passed. [Twelve output comparisons](parity.jsonl)
matched across the original native binary, the candidate and Wasm.

## Reproduction

Run from the candidate repository root in the development shell. Use
separate source trees because the small suite explicitly loads the JSON
library. Make the same project benchmark documents available in both
trees. Build each native binary in its own checkout with the default
`coworkers/rbel-bootstrap/build.sh` profile. Use a new output file per run.

```sh
d=projects/rbel-performance/results/json-regions
python3 "$d/pairs.py" "$BASE" "$CANDIDATE" 10 \
  areas/rbel/benchmark-json-decode-micro.rbel.md json-decode-string-1 \
  "$OUT/confirmation.jsonl" --baseline-root "$BASE_ROOT"
python3 "$d/pairs.py" "$BASE" "$CANDIDATE" 5 \
  projects/rbel-performance/benchmarks/thread-start.rbel.md codex-thread-start-decode \
  "$OUT/response.jsonl" --baseline-root "$BASE_ROOT"
python3 "$d/repeat-array.py" "$BASE" "$CANDIDATE" "$OUT/array.jsonl"
python3 "$d/parity.py" "$BASE" "$CANDIDATE" "$WASM"
```
