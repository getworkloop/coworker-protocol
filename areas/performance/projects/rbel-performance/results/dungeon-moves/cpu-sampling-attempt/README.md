# Prepared Dungeon CPU-stack diagnostic

PREPARED ONLY. No runtime, build, benchmark, or `/usr/bin/sample` invocation was executed during preparation. All files are disposable and outside the checkout.

`original-repro.py` is exactly `git show 2eaf829:projects/cwp-launch/repro-dungeon-repl.py`. `prepare-driver.py` produces `sample-dungeon.py`, its complete `driver.patch`, and `preservation-audit.json`. AST/source assertions prove byte-identical original `collect` and `submit` definitions and identical three original submission expressions. Two sampling brackets are the only move-path additions. The binary and three workload source hashes are pinned in `audit-config.json`; the audited binary is `/tmp/rbel-len-source-replay/rbel`, runtime-equivalent to merged 2eaf829.

After explicit CPU-slot authorization, prepare a disposable archive and run from the trusted checkout with its direnv environment:

```sh
scratch=$(mktemp -d /tmp/rbel-dungeon-sampling-source.XXXXXXXX)
git archive 2eaf829 | tar -x -C "$scratch"
direnv exec . python3 /tmp/rbel-dungeon-sampling/sample-dungeon.py \
  --binary /tmp/rbel-len-source-replay/rbel --cwd "$scratch" \
  --reference-json /absolute/path/to/clean-original-control.json \
  --output /tmp/rbel-dungeon-sampling/run/diagnostic.json \
  --reports /tmp/rbel-dungeon-sampling/run/reports
```

The reference must contain exactly startup, prepared load, examine_bell, and leave_crypt with completed=true and provider_calls=0. Exact phase/submission/rendered-output equality is checked, including the unchanged gm/eight-message assertions. This uses the original intended PTY loading route and no provider. No diagnostic input is appended. The actual binary is the direct PTY child, so the sampled PID is the evaluator, not a shell/Nix wrapper.

Immediately before each warmed move, launch `/usr/bin/sample PID 1 1 -file PHASE.sample.txt`. Wait at most 200ms (configurable 1–500ms) for its PID-specific `Sampling process` log banner, polling every 5ms. Then invoke the unchanged original submit. If the banner is unavailable, continue after the bounded pre-roll and explicitly mark coverage unconfirmed. After original collect returns, wait at most 8 seconds for the sampler, then terminate/kill with bounded cleanup; this wait is outside original submit/collect timing. Finish bell sampling before starting exit sampling. Raw sampler stdout/stderr, status, bounds, report SHA and launch/submit/collect timestamps are retained. Failed sampler/report or failed exact parity yields a failing diagnostic exit status.

All recorded phase elapsed times are perturbed diagnostic observations, NEVER benchmark results. The one-second sample window includes idle time around a substantially shorter move. A banner is only evidence of plausible overlap, not a precise sampling-start timestamp. macOS task-port permissions or sandbox restrictions may prevent attachment; preserve that failure and do not infer performance from it. The binary reportedly has nm symbols, but inlining/demangling and stack unwinding may still limit attribution. No attachment feasibility has been tested.

Offline, for each raw report:

```sh
python3 /tmp/rbel-dungeon-sampling/analyze-sample.py \
 /tmp/rbel-dungeon-sampling/run/reports/examine_bell.sample.txt \
 --output-prefix /tmp/rbel-dungeon-sampling/run/examine_bell
```

The conservative parser retains raw lines, thread roots, inclusive and exclusive tree counts. It explicitly tags low-level terminal/event waits `IDLE_BLOCKING_EXCLUDED`; lock waits remain separately tagged and retained. Other heuristic tags cover evaluator/dispatch, allocator/drop, lookup, compiler/macro, copy, and unknown active candidates. It excludes idle tags only from interpretation, never from the raw report or annotated file. Check every tagged stack before attributing costs. Generic Bel reader names are not classified as blocking reads. All threads are retained; do not call their aggregate the main evaluator without inspecting roots. Unrecognized call-tree lines or inconsistent counts suppress quantitative category totals and fail analysis, requiring an explicit format adaptation against the preserved report. The parser is prepared but unvalidated on this machine's sample output.

This can identify broad active CPU stacks complementary to named lifetime spans. It cannot identify the exact 66ms unnamed bell or 53ms exit wrapper interval from a one-second process sample. Counts are not CPU milliseconds, exact percentages, self-times of Bel functions, or benchmark latencies. No optimization is selected by this preparation.
