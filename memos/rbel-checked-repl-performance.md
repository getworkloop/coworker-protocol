# Checked RBel submissions in 2.28 ms

December 1, 2026

A warm RBel submission containing 256 checked Bel examples took **2.28 ms** in the full benchmark suite, down from **509.38 ms** on the baseline from `main` at `3e44197`. The workload and its expected results stayed the same. The final runtime was measured at `6aeadd6`. [Baseline samples](../areas/performance/projects/rbel-performance/results/repl-latency/main-full.txt) · [Final samples and replay](../areas/performance/projects/rbel-performance/results/repl-latency/runtime/README.md)

| Phase | Baseline median | Final median |
| --- | ---: | ---: |
| Markdown scanning and section grouping | 66.22 ms | 0.703 ms |
| Validation and parsing | 360.29 ms | 0.836 ms |
| Evaluation and expectation checking | 59.46 ms | 0.081 ms |
| Transcript assembly and remaining work | 32.36 ms | 0.649 ms |

The phase medians come from instrumented builds. Transcript time is the remainder after subtracting the other three phases from each sample. Every phase stayed below 1 ms in each of the five final native samples. All 51 native tests passed with compilation enabled and disabled. The checked Wasm submission and the native terminal paste passed. [Baseline phase profile](../areas/performance/projects/rbel-performance/experiment-log.md#checked-repl-latency) · [Final verification](../areas/performance/projects/rbel-performance/results/repl-latency/runtime/README.md)

## How the compiler guards work

The startup build generates native code for a subset of bundled Bel routines. The VM attaches the compiled group only when the live closures have the expected parameters and bodies, have no captured bindings, and use the expected primitive bindings. Compiled string literals reuse the original Bel pairs. At each call, the VM checks the live dependency revisions, argument count, and stack depth before entering compiled code.

The fast path for the timed examples handles a well-formed quotation and an atomic expectation check. When a guard fails or the compiled path declines a form, the VM sends the original call to the live interpreter before the form has run. This preserves live changes such as a replacement quote handler or a rebound equality function, and lets submitted effects run once. Ordinary user data edits can keep compilation active. [Runtime tests](../areas/performance/projects/rbel-performance/results/repl-latency/runtime/tests-compiled.txt) · [Compiler bridge](../coworkers/rbel-bootstrap/aot.rs)

## Review status

The quotation and expectation fast path lives in the REPL runtime, alongside the code that runs examples. The draft keeps the language document `rbel.rbel.md` and Paul Graham's `bel.rbel.md` at the `main` versions. The draft proposes a VM-first policy that permits plain `.bel` implementation changes and asks contributors to avoid `.rbel.md` changes where possible. The REPL and reader changes are in review. The phase results above are from the original measured commit. After the move, the normal launcher measured a five-run median of 2.246 ms (2.191–2.347 ms). [REPL runtime](../areas/rbel/repl.rbel.md) · [RBel performance policy](../areas/rbel/INTENT.protected.rbel.md#constraints)
