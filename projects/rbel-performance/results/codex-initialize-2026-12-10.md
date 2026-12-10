# Codex initialization JSON

Two focused warm benchmarks use the current Codex app-server initialization
request and a synthetic response with the same fields and value lengths as a
live response. The live response was 191 bytes including its newline; the
fictional fixture is 190 bytes before its newline. No real response contents
are stored. Each benchmark verifies its full output before timing.

On December 10, 2026, using the optimized RBel launcher at PR #174 commit
`b3f6bcb9151b499083d5b02cbe2989c34f2b15a9`, five samples on a shared machine
gave:

| Case | Median | Range |
| --- | ---: | ---: |
| `codex-initialize-encode` | 19.981 ms | 17.991–21.694 ms |
| `codex-initialize-decode` | 748.089 ms | 710.893–772.950 ms |

Samples in seconds, in run order:

```text
encode 0.019980917 0.018768625 0.020887291 0.017991375 0.021694083
decode 0.772949750 0.761326792 0.718438500 0.710892667 0.748089333
```

Reproduce each sample with:

```sh
direnv exec . ./coworkers/bin/rbel --benchmark areas/rbel/benchmark-codex-initialize-encode.rbel.md
direnv exec . ./coworkers/bin/rbel --benchmark areas/rbel/benchmark-codex-initialize-decode.rbel.md
```

These isolated timings do not explain the slower live adapter trace, which
included the surrounding send and receive paths and used a real response.
The live trace observed a roughly 30-second send and was stopped after more
than three minutes decoding. Compare identical inputs and runtime contexts
before attributing that gap to a particular function or revision.
