# Workflow key order and YAML encoding

The [workflow round-trip test](../../../../../experiments/rbel-yaml/check.py)
passes the workflow through `rbel/json` before calling `std/yaml/encode`.
The decoded objects have sorted keys. Encoding the sorted value is slow
even when the input is a quoted RBel literal.

## Reproduce

From the repository root in the development shell, build the no-PGO CLI
and run the three cases. Allow several minutes for each slow case.

```sh
mkdir -p tmp
sh coworkers/rbel-bootstrap/build.sh tmp/rbel --no-pgo
uv run areas/performance/projects/rbel-performance/benchmarks/workflow_yaml.py tmp/rbel
```

| Case | Input to the YAML writer |
| --- | --- |
| `source` | Quoted RBel value in the original workflow order |
| `sorted` | The same value with object keys sorted recursively and arrays unchanged |
| `bridge` | The original JSON decoded in RBel, as in the round-trip test |

Use `--case source --case sorted` to vary only key order. Use `--case bridge`
to reproduce the JSON path. The runner parses each result after timing and
checks values, types and key order. It also compares the complete output
bytes from `sorted` and `bridge` when both run.

For a profiler, emit standalone documents once and run each directly.

```sh
uv run areas/performance/projects/rbel-performance/benchmarks/workflow_yaml.py tmp/rbel --emit tmp/workflow
tmp/rbel tmp/workflow/sorted.rbel.md > /dev/null
```

The runner starts a fresh process per case. It times input construction
between the `begin` and `ready` messages, then YAML encoding between
`ready` and `encoded`. Total wall time includes startup, document parsing
and writing stdout. The phase timers include the cost of the messages.
The workflow is data throughout. Its commands never run.

## Reference input

The default input is the checked-in RBel workflow. For comparisons across
commits, keep the same input with `--workflow PATH`. The baseline below
uses the 5,639-byte workflow from [PR #318](https://github.com/getworkloop/coworker-protocol/pull/318)
with SHA-256 `999f1f814368f84b8aa480998a1bcf88240166dd534276a4da8a9a1c6123ba97`.

```sh
git show 98c2f2e3:.github/workflows/rbel-tests.yml > tmp/workflow-baseline.yml
uv run areas/performance/projects/rbel-performance/benchmarks/workflow_yaml.py tmp/rbel --workflow tmp/workflow-baseline.yml
```

On an Apple M4 Max with the no-PGO CLI built by `coworkers/cwr/build.sh`
at `94b5ce11`, the source literal took 0.77 seconds end to end. The
sorted literal took 327.14 seconds. The bridge took 329.68 seconds,
including 0.042 seconds to construct the input and 329.56 seconds to
encode it. These are individual observations from overlapping processes,
not thresholds. The two slow cases produced identical 5,603-byte YAML.
Every job tested individually took less than a second in either top-level
key order. Profile the complete document first.
