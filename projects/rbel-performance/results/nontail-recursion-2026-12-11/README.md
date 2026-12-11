# Non-tail self recursion in pure execution regions

An effect-free public function with a self call inside another expression can
run through the same guarded compiled region already used for tail recursion.
Live binding and syntax guards still determine whether the region is admitted.
The change does not yet admit the typed `first` function used by JSON strings.

On an Apple M2 Max Mac Studio, native PGO builds used baseline commit
`5dfda0f1b84aa7c7ddd633bf019e1099764ad60f`; the candidate changed the region
compiler and refreshed its source digest. The checked eight-item copy benchmark
prepares its input before timing. Five serial alternating screening pairs all
favored the candidate. The baseline A/A median absolute paired variation was
5.24%, which set the advance threshold. Ten fresh alternating confirmation
pairs all favored the candidate, with a median paired improvement of 86.85%
(range 86.07–88.93%). [Screen](non-tail-screen.jsonl),
[confirmation](non-tail-confirm.jsonl), and [benchmark](json-nontail-benchmark.rbel.md).

Two native suites passed 459 tests each. A focused compiler check confirmed
admission and preserved recursive results, rebinding, and errors. Differential
checks also covered 256 items, branching recursion, shared element identity,
dynamic bindings, and invalid input. An initial full-suite run launched from the
wrong directory had two fixture-path failures; both passed from the repository
directory. A third corrected run was stopped under heavy load after two successful
runs. [Behavior checks](non-tail-check.log).

Five alternating pairs across 126 benchmark cases, including the new list-copy
case, completed with
expected results. No median paired slowdown exceeded 10%, and no previously
passing microsecond case crossed its 1 ms target. The largest observed median
slowdown was 6.25%; some cases are sensitive to timer resolution. See the
[compressed raw results](non-tail-broad.jsonl.gz) and [runner](non_tail_broad.py).
The full schema-backed JSON response had a 0.40% median paired slowdown over
five pairs, with a 6.380 s baseline median and 6.406 s candidate median; every
sample checked the complete result. [Samples](non-tail-complex-guard.jsonl).

A freshly built Wasm CLI, the native baseline, and the native candidate agreed
on five recursion, dynamic binding, error, and JSON cases. The first Wasm build
used the PGO shell, which lacks the Wasm target; the successful build used the
default development shell. [Parity results](non-tail-parity.json).
