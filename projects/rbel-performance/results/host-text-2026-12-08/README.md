# Text delivery from a Rust host

The native Rust host delivered an 8,187-byte synthetic review document to a warm RBel evaluator in **0.111 ms** as one value and **0.376 ms** as 32 chunks. The first chunk reached the RBel receiver in **5.21 µs**. Each figure is the median of five samples. [Raw samples](rust-native.tsv)

| Measurement | Median | Range |
| --- | ---: | ---: |
| Whole document | 0.111 ms | 0.109–0.119 ms |
| First streamed chunk | 5.21 µs | 4.83–5.50 µs |
| Stream through final document | 0.376 ms | 0.371–0.393 ms |

## Reproduce

From the repository root, build an optimized executable and run the [benchmark document](../../../../areas/rbel/benchmark-host-text.rbel.md). It loads the [UTF-8 review fixture](../../../../areas/rbel/benchmark-fixtures/host-text-review.md) before timing.

```sh
rbel_build=$(mktemp -d)
direnv exec . ./coworkers/rbel-bootstrap/build.sh "$rbel_build/rbel"
"$rbel_build/rbel" --benchmark areas/rbel/benchmark-host-text.rbel.md
```

The baseline ran on arm64 macOS with Rust 1.100.0, using `b0f125762b8d30f901a59d131955ffa6c24dc81a` plus the rebased benchmark. The fixture SHA-256 is `70bd67ae5bb45f99e3aa50c9e4eec59d827c0e5709f87c3951b42093c0443d5b`.

## Timing for the Python follow-up

- Use the same bytes, one warm evaluator, one discarded warm-up in each mode, and five pairs in alternating order. For the stream, take at most 256 UTF-8 bytes at a time, shortening a chunk if the cut would split a code point. Make all chunks available before starting the timer.
- Start timing before converting the in-memory text to an RBel value or calling the bridge. The Rust receiver is a prepared Bel identity closure `(fn (text) text)` invoked through the VM's direct call path. Record the first chunk when the receiver returns it. Record total time when the receiver returns the final complete value. In the Rust stream path, the host flattens the returned chunk lists once, builds one RBel text value, and calls the same receiver with it.
- Check the returned first chunk and full document after timing, including Unicode, newlines, and the unterminated last line. Keep fixture loading, startup, and exact-output checks outside the measured interval. Record the actual Python runtime and report bridge overhead separately from reviewer logic and provider requests.

This measures in-process Rust text conversion, calls into the VM, and host reassembly. The Python and Wasm boundary, live producer cadence, and Luna/Jev processing are pending measurements.

An earlier version of this benchmark added a CLI flag in `cli.rbel.md`. That file is covered by the printer image's source checks. The change disabled the guarded serializer added by PR #111, and the three-message [proposal serialization case](../../../../areas/rbel/benchmark-text.rbel.md) fell back to the Bel printer and took 20.308 s. The benchmark now uses the existing `--benchmark` route and leaves the certified inputs intact. The case produced the same expected output in 14.025 ms on unmodified `51b4d6c` and 13.720 ms with the corrected benchmark. The rerun on `b0f1257` with the rebased benchmark returned the same expected output in 15.525 ms. Each printer figure is one timed evaluation.
