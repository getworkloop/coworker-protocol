# RBel memory measurements

This is an observation-first set of memory guardrails for the native RBel runtime. It does not add a garbage collector or change runtime behavior. Use it alongside latency and correctness checks, with the same machine, toolchain, build flags, inputs, and quiet conditions. Do not run it concurrently with CPU timing or other memory experiments: the memory runner's lock only excludes other instances of itself.

## What is measured

- `session.py` starts a fresh long-lived RBel process and sends batches through the same worker. It samples that process's current RSS at input boundaries and its OS-reported peak RSS at exit. `bounded` discards fresh lists; `retained` intentionally holds lists and clears them after the last measurement; `acyclic` creates disposable pairs; `cycle` creates self-referential pairs. Retained history is an intentional positive-growth control. The cycle case is a characterization, not a claim that real workloads leak or that RSS alone proves objects were freed.
- `proposal.py` drives the actual merged Abracadabra graph/worker through repeated synthetic messages and a local fake Codex app-server. It verifies each turn contains the newest and first message and returns the expected synthetic proposal. This measures **current RSS of the RBel worker only**, not the fake Codex child, Callrec, transcription, viewer, or total process tree. Graph history intentionally grows, and there is no live model or audio. Longer histories can be slow. The source graph, worker, fake-server, and ordered per-turn prompt hashes are retained; comparisons reject changed request histories.
- `document.py` runs an existing `--benchmark` document with exact expectation checks and records the child process's peak RSS. With a special instrumented build, it also captures allocation or reallocation calls, cumulative requested bytes and net live requested bytes for each timed batch. Cumulative bytes are not peak or retained memory. Each interval covers all calls in its fence; divide by `calls=` for per-operation figures. Probe builds perturb behavior; use ordinary release builds for timing and peak-RSS comparisons.
- `cycle-test.py` appends two tests to a **disposable archive** of a committed revision. They use the actual RBel `Pair` and `Rc` implementation to characterize release of an acyclic pair and retention of a self-cycle until the cycle is broken. A future collector could legitimately change that behavior; this is not a general-purpose leak test or an unconditional CI gate.

RSS is affected by allocator caches, page sizes, and the OS. A drop in live allocated bytes need not return RSS to the OS, and rising RSS need not mean unreachable garbage. `ps` is used for live process RSS; some sandboxes deny it. The peak comes from `wait4`: macOS returns bytes, Linux returns KiB. Other operating systems are not supported without checking units. Sampling and diagnostic builds are not suitable for precise CPU timings.

## Build and run

Use Python 3.12+, a native Rust toolchain, `ps`, and an optimized, **prebuilt native executable**. Record the revision, build options, compiler and machine separately. Build matching baseline and candidate binaries from isolated checkouts before running the memory tests; do not point at a shell launcher or mix `pgo` and `no-pgo` builds. The common document and source tree must be frozen and compatible with both binaries. The harness hashes binaries and selected fixtures but does not prove a binary was built from the supplied source tree, hash every transitive document dependency, or enforce machine idleness.

```sh
python3 projects/rbel-memory/paired.py \
  --baseline /tmp/rbel-baseline --candidate /tmp/rbel-candidate \
  --document "$PWD/areas/rbel/benchmark-text.rbel.md" --cwd "$PWD" \
  --rounds 3 --batches 50 --warmup 10 --out /tmp/rbel-memory-paired
```

Output must not exist. Each mode and the document run baseline/candidate serially in alternating AB/BA order. Raw per-checkpoint receipts, per-run stdout/stderr, fixture/binary hashes, comparison JSON and `result.json` are retained. The run starts in **observation mode**. In the synthetic session, every batch evaluates 16 operations, so byte-per-batch slopes are not byte-per-object values. `verify` checks the retained list length against the expected count; clearing and post-clear RSS are recorded separately. Short runs may not expose small leaks or growth above RSS page noise.

To include the proposal graph, pass `--proposal-source /path/to/merged-source --proposal-turns 10`. Both binaries run against that same graph/worker and the same fake server; the runner requires matching graph/worker/fake hashes. This deliberately fixes the graph, so changes to it require a separately designed equivalence check. Use source trees matching the binaries. The fake backend and worker are separate processes; worker-only RSS does not include total application memory or background services. The built-in workload is a sustained graph session, not Callrec's action-store pipeline.

## Allocation counters

`heap-build.py` derives a diagnostic binary from a **committed** revision in a disposable archive. It uses the same `heap_probe.rs` wrapper and benchmark timing boundaries as the earlier architecture-wave investigation. It fails if the expected seven source boundaries have changed; adapt and revalidate it for a different runtime version instead of silently measuring a different region. Dirty and untracked changes are not included. It is a normal native build, not a profile-guided build.

```sh
python3 projects/rbel-memory/heap-build.py /path/to/repo BASE_REV /tmp/rbel-baseline-heap
python3 projects/rbel-memory/heap-build.py /path/to/repo CANDIDATE_REV /tmp/rbel-candidate-heap
# Add to the paired command:
#   --baseline-heap /tmp/rbel-baseline-heap --candidate-heap /tmp/rbel-candidate-heap
```

Diagnostic intervals can include the release of allocations that existed before the interval. They are process-wide counts, not a complete object-retention graph. For benchmark modes that spawn children, the child's allocations are not necessarily counted; first verify the particular document emits one interval for each ID. Missing or inconsistent intervals fail the run. The diagnostic process's RSS is not used as the release-build RSS gate.

## Lifetime characterization

```sh
python3 projects/rbel-memory/cycle-test.py --repo "$PWD" --revision HEAD --out /tmp/rbel-cycle-check
```

This builds and runs two focused tests on that committed revision. `result.json` records the revision and source/test hashes. It does not modify the checkout, exercise unreachable graphs beyond a one-pair self-cycle, or replace a long-session investigation.

## Limits and interpretation

Without limits, comparisons return `observe`; no arbitrary threshold is enforced. After multiple representative, idle-machine baselines establish variation, opt in to limits:

- `--max-peak-pct N`: maximum median paired percentage increase in process peak RSS for the four controls and release document.
- `--max-bounded-slope-bytes N`: maximum median paired increase in bounded-control RSS slope, bytes per batch. It does not apply to intentionally retained history or cyclic characterization.
- `--max-alloc-pct N`: maximum median paired increase in either allocation calls or requested bytes **per benchmark ID**; requires both heap binaries.
- `--max-proposal-median-pct N`: maximum median paired increase in the proposal worker's median checkpoint RSS; requires `--proposal-source`. It is not a peak or process-tree limit.

A violation exits 1; a failed command or incompatible fixture also exits 1 and records failure evidence. `partial_pass` means at least one comparison has a limit while another remains observation-only. Omitted workloads and metrics are never covered by a pass. Limits apply to median paired changes, not confidence intervals or per-sample maxima. Choose thresholds based on repeated baseline variability and review raw results; this setup does not autonomously infer them. `--timeout` bounds the overall series between commands; each child has `--command-timeout`. Keep separate elapsed-time and behavior checks in the CPU harness.

`compare.py` can also compare individually collected matching receipts; run `--help` for the repeatable `--baseline`/`--candidate` options. Run `python3 -m unittest discover -s projects/rbel-memory -p 'test_*.py'` for the comparison-rule checks.
