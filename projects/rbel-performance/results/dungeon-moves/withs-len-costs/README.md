# Eight-symbol len and sequential withs baseline

Five serial native samples using the existing unmodified /tmp/rbel-main-9cc3884/rbel binary; runtime revision 9cc3884. No rebuild, profiler, production source edit, benchmark tier change, or experiment-log edit. Each process runs the same eight cases. CPU slot was released immediately after sample 5; packaging and analysis were offline.

## Workloads and timing

The list is prepared once and contains eight message-reference-like symbols. The timed form calls real public len on that prepared list, plain and under the exact dynamic wrapper `(dyn lock t (dyn err (fn (message) 'caught) ...))`. It preserves the existing PG len definition `(if (no xs) 0 (inc:len:cdr xs))`; no host implementation or count shortcut is substituted. The canonical Bel number representation checks that the returned length is exactly eight.

The withs cases use three dependent sequential bindings in a normally loaded public function. Their controls use the equivalent three nested lets, also in a normally loaded public function, with the same parameters and return value. The pure versions return (gm gm gm) and run plain and under the same lock/error bindings. The effectful versions run under lock/error bindings and perform the prepared mutation/read workload used by private-macro-screen/components.rbel.md: call the real loaded writer to store gm, read the actual destination, call the writer to store ready, then return (observed current). The expected result (gm ready) verifies the first write happened before the intervening read and the second write happened before the final read. Each operation begins by replacing the destination, so repeated batches do not depend on its previous value. Both paired versions add the same loaded-function boundary around the sequence.

The existing timing=eval benchmark harness checks each full expected value once outside the timed region, then batches evaluate_bel calls. len uses 10 calls per sample; the other cases use 100. These elapsed times include normal public expression evaluation, macro dispatch/expansion, argument evaluation and dynamic wrapper costs. They are not timings solely of macro expansion or solely of the loaded function body. No case weakens behavior or returns a hardcoded count/result. All eight expectations passed in all five measured processes.

## Results

Milliseconds per operation, median and range of five samples:

|Case|Median ms|Range ms|
|---|---:|---:|
|len eight symbols plain|58.401725|56.336100–63.779208|
|len eight symbols dynamic|59.087858|57.511871–61.294362|
|Pure loaded withs|17.873995|17.758400–18.034589|
|Pure loaded nested let|0.001862|0.001852–0.002157|
|Pure loaded withs dynamic|18.616505|18.261386–20.058715|
|Pure loaded nested let dynamic|0.344385|0.340029–0.350955|
|Loaded two writes withs dynamic|20.536558|20.054590–20.945765|
|Loaded two writes nested let dynamic|3.623223|3.540165–3.681088|

The withs/nested-let differential isolates a substantial cost associated with the real withs call shape, but this screen does not prove which expansion or dispatch operation owns it. The len fixture exposes a separate large standalone cost. Its context differs from the graph's end-to-end exit call: it cannot be numerically subtracted from the lifetime profile or used to predict a complete-move improvement. The protected Bel sources remain untouched.

1ms-candidates.rbel.md proposes three representative workloads for review: len-eight-symbols-dynamic, pure-loaded-withs-dynamic, and loaded-two-writes-withs-dynamic. It retains the exact measured definitions, forms, call batching and expectations. This is a candidate fixture only; official benchmark documents and tiers are unchanged. The paired controls remain in components.rbel.md.

## Reproduction and raw evidence

Run measurements only when the serial CPU slot is available:

```sh
sh projects/rbel-performance/results/dungeon-moves/withs-len-costs/run.sh /absolute/path/to/rbel /tmp/withs-len-rerun
```

run.sh writes five samples to the supplied output directory and stops on any failure. The original measurement used the binary path stated above and the fixture at /tmp/withs-len-costs/components.rbel.md. sample-1.txt through sample-5.txt retain all raw measured outputs. summarize.py reads the five packaged samples and produces the committed summary.tsv; it never invokes a benchmark:

```sh
python3 projects/rbel-performance/results/dungeon-moves/withs-len-costs/summarize.py
```

Two unsuccessful preflights occurred before the five measured samples. The benchmark's Rust example reader does not parse numeric shorthand, as the existing arithmetic benchmark explicitly documents. Bare expected `8` was interpreted as a symbol; an attempted ordinary equality check also left its bare expression token `8` as a symbol. Their complete errors are preserved in preflight-numeric-expectation.txt and preflight-numeric-expression.txt. The final fixture restores the original unwrapped len expression and checks its full canonical numeric representation, matching the existing benchmark's documented convention. Neither preflight yielded timing samples.

Source evidence: areas/rbel/bel.rbel.md:4950 defines len, :5235 defines recursive withs expansion into let followed by withs. Existing sequential writer controls are in projects/rbel-performance/results/dungeon-moves/private-macro-screen/components.rbel.md. No language definition was modified.
