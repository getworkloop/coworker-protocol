# Encode the stack linker’s multiline Python step

Reproduce the roughly 90-second configuration generation case from
[PR #310](https://github.com/getworkloop/coworker-protocol/pull/310).
This probe makes one call to `std/yaml/encode` per process. It bypasses
the workaround that emits the long block directly.

From the repository root, build once in the development shell and run

```sh
mkdir -p tmp
sh coworkers/rbel-bootstrap/build.sh tmp/rbel --no-pgo
python3 areas/performance/projects/rbel-performance/benchmarks/yaml_link.py tmp/rbel
```

Pass `--repeat 3` to the Python runner for three pairs and their medians.
For a profiler, run the slow case directly with
`tmp/rbel areas/performance/projects/rbel-performance/benchmarks/yaml-link.rbel.md > /dev/null`.
Append `--short` before the redirect for the control.

## Local baseline

On an Apple M4 Max running macOS 27.2.1 with the no-PGO CLI from
`924a81d5`, one verified pair measured 1.525 s for the 5-byte control and
83.141 s for the 1,530-byte script. A separate invocation of the full
case took 82.53 s. The two full runs overlapped.
Use these as reproduction numbers, not a pass/fail threshold.

## What the timer includes

Each wall-clock sample includes CLI startup, reading the fixture,
constructing the nested value, encoding YAML and capturing stdout. The
runner checks every output byte after stopping the timer. Compare the two
samples on the same build. The difference includes the larger output and
does not isolate a particular function inside the encoder.

The [1,530-byte fixture](link-stack.py.txt) is the original Python body
from [link-stack.yml at 924a81d5](https://github.com/getworkloop/coworker-protocol/blob/924a81d540438d7f3acb80ed8338b8746db0d843/.github/workflows/link-stack.yml)
with YAML indentation removed. No Python from the workflow executes, and
the benchmark needs no GitHub access.

## Workload

Read the script as data. Preserve the workflow nesting so the YAML writer
indents each nonempty script line by ten spaces. The control reads the same
file and substitutes a one-line script with a final newline.

```rbel code=encode
(set bench/source (std/io/read-text "areas/performance/projects/rbel-performance/benchmarks/link-stack.py.txt"))
(set bench/script
  (if (not rbel/args) bench/source
      (= rbel/args '("--short")) (append "pass" (list \lf))
      (err "Expected no arguments or --short")))
(set bench/step (list 'object (list "run" bench/script)))
(set bench/job (list 'object (list "steps" (list 'array bench/step))))
(set bench/workflow (list 'object (list "jobs" (list 'object (list "link" bench/job)))))
(set bench/written (rbel/write-text (std/yaml/encode bench/workflow) rbel/stdout))
```
