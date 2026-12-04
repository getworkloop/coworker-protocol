# Sampled private VM dispatch costs

Build an optimized observer from merged `2eaf829` through `direnv exec .`. Run one fresh control and one instrumented execution of the original Dungeon workflow. Both completed with zero provider calls and matched the clean control's exact submitted source and rendered output after removing the two anchored diagnostic records. Both binaries and the workflow are pinned by hash. [Run metadata](pair-offset0/metadata.json) · [Clean control transcript](pair-offset0/control/observations.json) · [Raw diagnostic transcript](pair-offset0/diagnostic/observations.json.gz)

The observer samples every 32nd admission after the AOT call check, with separate populations for generic and prepared closures. The bell and exit phases use offsets 0 and 16. It times parameter binding, routing, optional template execution, and construction of the next step as distinct intervals. Unsampled admissions update scalar counts. Sampled identities are resolved after the clocks stop. The generic body executes after the sampled times. [Observer patch](dispatch-sample.patch) · [Coverage and projections](analysis-offset0-validated/summary.json)

| Observed population or projected gross interval | Examine bell | Leave crypt |
| --- | ---: | ---: |
| Generic closure admissions | 313,552 | 360,307 |
| Generic admissions selected | 9,799 | 11,260 |
| Parameter binding with local bindings, ms | 21.28 | 24.04 |
| Routing with local bindings, ms | 7.03 | 8.54 |
| Next-step construction with local bindings, ms | 13.66 | 15.69 |
| Control submit through prompt, ms | 249 | 275 |
| Diagnostic VM observer window before report serialization, ms | 263.39 | 294.03 |
| Diagnostic submit through prompt, ms | 1,079 | 1,370 |

The gross interval estimates multiply the sampled mean by each route's observed population. The median empty timer envelope rounded to zero at the clock's resolution. Many samples fell on steps of about 42 ns. Instrumenting the VM changes timing, and the diagnostic prompt also includes serialization and terminal transfer of megabytes of records. Systematic samples can align with repeated call patterns. Use these estimates to choose controlled component measurements. [Sample counts and medians by closure](analysis-offset0-validated/sampled-groups.tsv)

The earlier count-only profile on the same revision found 30,127 and 40,346 generic `some` admissions, 29,212 and 36,199 `reduce` admissions, and 11,684 and 16,440 `map` admissions. The sampled routes also show a large anonymous closure group. First identify the callbacks and argument shapes at those calls, then measure prepared wrappers and their callbacks through the same route. The checked-in VM already supports a suspended callback in `repl-fold`. Reusing that shape could avoid repeated dispatch for eligible loops if the measurements support it. Earlier experiments that enlarged inline scopes or predecoded small parameter lists fell short of the retention gate. [Earlier counts](prior-counts.json) · [Next experiment design](next-experiment-design.md)

The first offline validator put intervals with matching start times in stable input order. It rejected a zero-duration routing observation that shared the next interval's start. Sorting by start and end places that observation first. The corrected validator passed on the same saved trace. [Original failure](analysis-offset0.log) · [Original interval example](analysis-initial-failure-example.json) · [Corrected analyzer](analyze.py)

## Callback and input shapes

A separate exact replay counted the callbacks and input spines at the three private VM entries. `some` received `no` in 19,597 bell and 27,841 exit calls, with one-cell and empty spines. `reduce` received `join` in 29,212 and 36,175 calls. The one-cell and two-cell `reduce` entry counts match the 13,940 and 17,372 `cons` entries, consistent with `cons` forwarding its argument list to the original recursive fold. These counts include nested calls. The trace assigns no whole-move time to their sum. `map` most often received `car` or `cdr`. [Exact shape distributions and component samples](list-components/probe-notes.md)

Three clean baseline samples measured prepared `reduce` with `join` at 0.981 µs for two cells and 1.437 µs for three. The direct callback measured 0.090 µs. `some` with `no` over two present items measured 1.308 µs, and `map` with `car` over two pairs measured 5.554 µs. The independent count tests verified callback order and exact returned tail identity. The repeated calls warrant tracking the private path in the 1 ms suite. The first compiler trial is bounded right fold with the actual `join` primitive. [Component cases and expected results](list-components/private-list-components.rbel.md) · [Compiler trial design](list-components/reduce-compilation-design.md)
