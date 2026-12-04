# Ordinary `or` transformer tail transfer

This change lowers the existing private `or` transformer after the compiler verifies its source, lexical capture, ordinary macro descriptor, and live private `if` and `quote` dependencies. The generated multi-operand arm selects the live `bootstrap-or-form` closure before evaluating its two operands and passes the finished arguments to the existing VM call step. The original VM handles alternate bindings, modified source, unsealed image restores, large argument counts, and the depth cutoff.

The first version omitted the quote proof. A sealed alternate startup image made the original VM return `(changed right)` while that version used `or` as the expansion head. The corrected implementation checks the private quote descriptor, resolved registry target, parameter list, executable source, and captures during attachment. Regression tests cover both descriptor and registry edits, canonical source with a capture, and an alternate image where `and` refers to the native same-arity `or` transformer.

## Measurements

Build from `bdd13943a89b8cedc8827e31aa8de9b819b07de2` and from that source plus this change, using `coworkers/rbel-bootstrap/build.sh`. The executable SHA-256 values and patch fingerprint are in [builds.json](builds.json).

Run `python3 screen.py prepared-measurements 5 /path/to/baseline /path/to/candidate` from this directory. The callable and arguments are prepared before timing. The two-operand primary measured 1,485 → 865 ns. The three-operand control measured 1,555 → 914 ns. The existing builder control measured 728 → 748 ns. [Prepared measurements](prepared.json)

The one excluded prime and five warm paired PTY replays compare original inputs and rendered output to the archived provider-free transcript. Time each submission through the next prompt. The corrected candidate was faster in every paired observation on both moves. [Raw warm observations and transcripts](replays.json)

| Phase | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Examine bell | 144 ms | 141 ms | 4 ms |
| Leave crypt | 157 ms | 154 ms | 2 ms |
| Initial prompt | 18 ms | 17 ms | 1 ms |
| Prepared adventure load | 12.887 s | 12.452 s | 0.435 s |

The earlier count-only replay is pinned to `286f256`. It matched the same inputs and output and counted 5,032 and 5,546 actual multi-operand tail calls and 44,268 and 49,671 fewer VM transitions. The arity-weighted estimate of 3.031 and 3.332 ms is a component projection on that earlier runtime. [Observer counts](earlier-counts.json) · [Arity-weighted estimate](earlier-projection.json)


The native suite passed all 241 tests. The 14 focused ordinary-`or` and short-circuit Wasm tests passed with AOT enabled and disabled. The five paired wider workload sweeps passed 830 expectations and added no target misses. The eight-pair append flag cleared on repeat, from 908 to 919 ns with the original batch and from 983 to 958 ns with 50,000 calls. [Append recheck](append-recheck.json) · [Correctness summary](correctness.txt) · [Wider sample data](workloads.json)

Replay metadata named `head` and `dirty` describes the fixture worktree. The runtime for every sample is pinned by its executable hash and clean build inputs in [builds.json](builds.json).
