# Compiling live Bel function bodies

The performance checkout emits Wasm for the expression shapes it finds in executable source. Ordinary bodies can call a user function or a callback with up to two fixed arguments directly when that computation only reads Bel values. A compiled call reads the current binding, closure environment and operands. Identical instruction shapes share code and keep their own values.

When a body edit needs a new supported shape, the running Wasm program emits replacement instructions. The portable runner links them to the original instance's functions and heap. A shape already available runs immediately. The evaluator keeps handling effects, complex arguments, control capture, scheduling and code outside the current seven-operation lowering. A standalone module has no Wasm imports. With no host linker it uses the evaluator for missing shapes.

## Whole expressions

Four fresh initialized VMs per build ran on the same Apple M4 Max with Node v26.12.0, a 4,194,304-pair heap and seed zero. Each timed call included any compilation it triggered. The table gives median milliseconds and the observed range. Each VM ran character lookup followed by ten digits. Each trial checked the character, every digit, and the next coin. Seed 99 passed the same checks.

| Expression | Previous ms | Compiled ms | Speedup | Allocated pairs per call |
| --- | ---: | ---: | ---: | ---: |
| `(nchar 65)` | 417.6 (414.5–437.4) | 242.6 (236.9–253.8) | 1.72× | 2,837,402 → 1,823,321 |
| `(nof 10 (rand 10))` | 2,807.6 (2,783.7–2,820.4) | 2,075.2 (2,042.2–2,105.3) | 1.35× | 17,837,675 → 13,319,933 |

Character lookup completed 27,755 guest closure calls directly and linked 5 new bodies. The ten-digit expression completed 99,243 directly and linked 2. A separate run timed the host's module construction, instantiation and table update at 0.151 ms and 0.127 ms respectively. The direct-call counter includes successful read-only calls inside a larger expression that later falls back. Source inspection in the guest and later engine optimization fall outside the host measurement.

## Editing a running function

The edit replaces `(join x y)` with `(id (cdr (car x)) y)` through an alias. Across five fresh processes the first call after the edit linked one replacement and took 0.124 ms at the median. The following 200 calls averaged 0.053 ms per call at the median and linked zero replacements.

A second test started with a fresh VM and edited the selected function while evaluating its second argument. That same call returned the edited result, and the argument recorded one execution. The callback probe returned the expected tail through two direct calls. The same edit and operand check passed in a standalone instance with the linker disabled.

## Other workloads and compatibility

| Workload | Previous ms per call | Compiled ms per call | Trials per build |
| --- | ---: | ---: | ---: |
| `rev-direct` | 0.57 | 0.56 | 5 |
| `rev-pg-evaluator` | 2,228.12 | 1,619.83 | 3 |
| `file-load` | 86,952.92 | 65,272.28 | 1 |

The guide passed 217 assertions and displayed 13 observations. The optimization suite including the guide passed 253 assertions and displayed 13 observations. The published corpus matched 344 of 350 transcripts, with the same six documented differences. The portable runner passed 59 module groups and 36 CLI groups. All 144 resource-limit comparisons matched, including the 126 expected failures. The native macOS command also passed the 14 operand, mutation and continuation checks.

## Reproduce

Run these commands from `packages/rbel` with the checkout's portable compiler and WABT installed.

```sh
python3 literate/bootstrap-wasm.py
node bench/live-bodies.mjs
node bench/evaluator-cases.mjs
node bench/evaluator-cases.mjs target/bench/evaluator-cases/cases.wasm 0 --time-link
node bench/run.mjs
```

For the comparison, emit and assemble `bench/evaluator-cases.rbel` on each build. Pass its Wasm file as the first argument to `node bench/evaluator-cases.mjs`. Alternate builds in the order A B B A B A A B and use the first sample for each expression. The separate file-load check has one trial per build. The compiler and its successor produced identical Wasm. [Raw measurements and build hashes](live-bodies-measurements.json)
