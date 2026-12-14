# Abracadabra proposal latency experiments

The paired runner measures two synthetic transcript batches through patched Callrec, the merged Abracadabra graph and worker, CWR, and the real RBel Codex adapter. A deterministic local app-server replaces the model; no audio or network is used. The primary metric is the second `batch_start`–`save_proposals` interval with the fake server. It includes adapter overhead, host translation, parsing and persistence. This interval uses wall-clock trace timestamps and is approximate. First-batch and second-batch time outside the adapter are guardrails. The subtracted adapter interval uses wall-clock stage timestamps and is approximate.

The external merged-repro snapshot supplies synthetic inputs, patched Callrec, and its old `callrec_cwr.py` host bridge. The runner copies each checkout's own merged graph and `worker.rbel.md`, and stages a benchmark-only adaptation of that bridge: it launches the merged worker and translates the merged graph's `investigation`, `interface`, `code`, and `operations` categories to Callrec's `lookup`, `ui_morph`, `code_edit`, and `ops_action`. This translation is a fixture, not a shipped production integration. The fake server emits the merged categories and checks the prompt contract. The original snapshot's graph does not overwrite the checkout.

## Paired comparison

The Codex worker and thread check are pending. Use two checkouts that still include the legacy adapter for this experiment.

Install the repro's patched Callrec environment using its README. Both checkouts must be frozen and use the merged graph/worker. Run on an idle benchmark machine with Rust and Python on PATH:

```sh
REPRO='/path/to/proposal-latency-merged-repro'
CALLREC="$REPRO/dan-callrec-bundle/modules/computer-audio-recording/.venv/bin/callrec"
python3 projects/abracadabra-latency/paired.py \
  --baseline /path/to/baseline-checkout --candidate /path/to/candidate-checkout \
  --repro "$REPRO" --callrec "$CALLREC" --output /tmp/proposal-paired-001 \
  --pairs 5 --timeout 3600 \
  --check 'python3 projects/cwp-launch/test-codex-threads.py' \
  --check './coworkers/bin/rbel --benchmark areas/rbel/benchmark-text.rbel.md'
```

Output must be new and outside the inputs. Each side is staged once, checked, built and warmed at the same path used for measurement. The runner makes serial alternating AB/BA pairs, verifies exact captured requests and normalized saved actions across all samples, and records raw traces, code revisions and diffs, fixture and source hashes, Python packages, and compiler details. Additional `--check` arguments run on both arms; choose tests appropriate to the change. The runner only checks each command's exit status; it does not compare timings printed by check commands or ensure arbitrary checks are adequate. A candidate can change its checked-in Abracadabra graph; `--candidate-overlay` selects an alternate explicit source tree. Callrec is shared, so comparing Callrec changes requires separate infrastructure.

`result.json` reports raw ordered samples and `advance_to_confirmation`, `reject_guardrail`, `reject_no_improvement`, or `inconclusive`. Defaults require at least a 2% median paired gain on the primary metric, at least 80% of pairs faster (four of five for screening; eight of ten for confirmation), and no greater than 10% median regression in either outside-adapter guardrail. These are screening rules, not statistical proof or a final keep decision. Failure, changed source or fixture, timeout, wrong prompts or actions, missing timestamps, or failed checks prevents a passing result; evidence remains on disk. `--min-improvement`, `--max-regression`, `--pairs`, `--timeout`, and `--sample-timeout` set bounds in advance. The overall timeout bounds commands, but staging and hashing can overrun it. A lock prevents concurrent instances of this runner; it cannot stop other benchmarks.

Exact prompt parity preserves the existing full-history protocol. An intentional incremental-history change requires a separately reviewed conversation-state equivalence test and a new comparison contract. Do not disable the parity check to make it pass.

The older standalone `benchmark.py` and `compare.py` use the original repro overlay and are not the merged-graph paired comparison. Use `paired.py` for this project.

## Goal template

After pinning the baseline and selecting tests and budgets:

```text
/goal Improve the second batch-to-saved-proposal time in the Abracadabra paired fake-server
benchmark. Start from the merged baseline and use projects/abracadabra-latency/paired.py
with five alternating pairs for screening, a 2% minimum gain and a 10% regression limit. Confirm promising results with ten fresh alternating pairs and require at least eight to improve. Preserve
workload, request/action parity, language semantics and existing performance targets.
Use the newly merged printer cases and relevant correctness tests as guardrails.

For each attempt record the hypothesis, source revision or patch, commands,
results and decision. Make one reversible change from the best confirmed
candidate; never reset or remove unrelated work. Keep a candidate provisionally
only when the paired runner returns advance_to_confirmation. Investigate or discard
inconclusive and failed candidates. Confirm a potential win with a fresh paired
cohort, full affected correctness and benchmark checks, native/Wasm checks where
relevant, and a live synthetic Codex run against the candidate. Report the model
interval separately. Label unverified work unconfirmed.

Stop when Codex account usage reaches 50% used (50% remaining), or no defensible
in-scope optimization remains. Check account usage before each substantial experiment
and periodically during long runs. Reserve time for confirmation and report.
Keep raw evidence for all outcomes; report the best confirmed result, regressions,
limitations and the next evidence-based experiment.
```

The usage stop is a Goal instruction, not a hard external cap; check it explicitly and use the runner's per-experiment `--timeout`. Live confirmation requires a candidate-aware version of the real Callrec integration with the merged category translation, credentials and access to Codex. The original snapshot driver by itself runs the older graph and is not that confirmation. If the integration or service is unavailable, report the result as unconfirmed.

The repeatability policy is a practical heuristic, not a claim of statistical significance. If baseline-versus-baseline noise exceeds 2%, use a higher predeclared floor for that workload. Run at most one additional predeclared ten-pair cohort for a close result.

Memory measurements are provided in `projects/rbel-memory/README.md`. Run them serially with latency tests. Start in observation mode; set thresholds only after repeated representative baselines. The proposal measurement covers the RBel worker, not the complete Callrec/Codex process tree.

Each paired sample also records `worker_ready_ms`, the host-reported elapsed time to launch and initialize the worker, and the paired percentage change. Startup is observation-only: calibrate repeatability before choosing a guardrail, and evaluate it separately from second-batch latency.
