# Unicode-range integer interchange baseline

The `integer-roundtrip-unicode-*` cases in `benchmark-0-micro.rbel.md` time
the public `rbel/integer/from-text` and `rbel/integer/to-text` functions
together. Each expected decimal string is checked by the benchmark runner.
They do not measure character construction, arithmetic, comparisons, or
ordinary numeric printing.

On 2026-12-10, ten fresh-process samples of the full 0-micro document ran
serially on the same optimized native binary built from main commit
`b7825d6b9cdc58863536425165ba0a31514398e7` (before PR #161). The five
alternating A/A pairs and all other cases are in `main-b7825d6.json`; these
are baseline observations, not an optimization comparison.

| Case | Decimal input | Median (ms) |
| --- | ---: | ---: |
| zero | 0 | 0.697 |
| ASCII | 65 | 0.878 |
| before surrogate | 55295 | 0.586 |
| high surrogate | 55296 | 0.581 |
| low surrogate | 57343 | 0.601 |
| after surrogate | 57344 | 0.580 |
| supplementary | 128512 | 0.587 |
| maximum code point | 1114111 | 0.580 |
| beyond code-point range | 1114112 | 0.580 |

The runner targets a median below 1 ms. Equality, ordering, addition,
subtraction, and normal print/read round trips on compact integers remain
future acceptance cases: the current implementation does not support them.
