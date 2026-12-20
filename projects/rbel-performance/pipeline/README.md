# Run a JSON decoding experiment

The [runner](../experiment.py) automates local verification and reads GitHub checks.
The coordinator owns the project workspace’s experiment log, reviews the
evidence and merges. Use the [protocol](../experiment-protocol.md) for the
decision. This version covers compiled evaluator changes for the JSON decoding
milestone. It runs both executables against the same tracked inputs. A change
to runtime-loaded source or the benchmarks needs an isolated comparison.

Run from the repository root. Keep the reference machine on AC, idle and in
the pinned development shell. Use one measurement job per machine. The runner
takes a lock shared by checkouts under the same home directory. Keep other
builds and profilers off that machine. Keep local runs in ignored `tmp/`
directories. Choose a new output directory each time, except when certifying
a finished local run. Incomplete runs retain their logs for diagnosis.

## Establish a reference

Fetch, fast-forward clean main, then build and measure. Omit `--verified` for
the first reference, a fresh comparison after drift and the final roadmap run.

```sh
git fetch origin main
git switch main
git merge --ff-only origin/main
runner=projects/rbel-performance/experiment.py
runs=tmp/experiments
direnv exec . python3 -B "$runner" refresh --out "$runs/main-1"
```

This builds fresh test and profile-guided native executables. It runs the full
correctness suite once and takes five samples of every benchmark. It then uses
that same native executable for five checked measurements of every focused workload.
`baseline.json` identifies the commit, Git tree, toolchain, binary and report.
The runner checks a local reference ID stored under
`~/.cache/coworker-protocol/` to prevent accidentally mixing hosts. Keep the
cache and private run metadata local.

Keep the clean #213 run (`31fdaf4`) as `$runs/base213` alongside each new
main baseline, or pass its directory with `verify --frozen PATH`. When main
is #213 the runner uses the same measurements for both comparisons. After
main advances, the runner checks suite and focused timings against both
references and repeats flagged documents against the corresponding binary.
Changed inputs, incompatible builds or unmatched workload sets need a
separate comparison and a new reference for affected cases. Preserve the
original reference when adding workloads.

## Check a risky change first

For a known failure, run its Rust test before spending time on a native or
Wasm build. Use a distinct directory for each attempt.

```sh
direnv exec . python3 -B "$runner" preflight --out "$runs/early-1" \
  --rust-filter typed_traversal_dispatch_leaves_queued_threads_in_control
```

Repeat `--rust-filter` for other tests or modules. Each substring must match
at least one passing test. A failed or ignored test stops the run. Without
`--tests PATH` this builds only the optimized test executable. A supplied
test executable is useful for discovery. Check that it matches the source
being explored. A standalone preflight never supplies acceptance evidence.

On a committed candidate, pass the same filters directly to `verify`. That
builds a fresh test executable once, runs the selected checks first, then
uses that executable again for the required focused and full tests.
The run records the filters and binary hash in `preflight.json`.

## Overlap preparation on an idle host

With a [cache-aware bootstrap](../../../coworkers/rbel-bootstrap/README.md#share-startup-images-across-builds),
the runner shares startup images across test, native and Wasm builds.
Sibling runs such as `$runs/main-1` and `$runs/trial-1` use
`$runs/.rbel-images`. The cache contains only generated data and its manifest.
Source or toolchain changes invalidate it. The final binaries, PGO training,
correctness checks and timing samples remain fresh. To audit a cold build,
prefix the command with `RBEL_IMAGE_CACHE=`. Check the hit or miss lines
in `test-build.log`, `build.log` and `wasm-build.log`. Older checkouts
without the helper build independently as before.

`verify` and `refresh` take `--jobs 1` (default), `--jobs 2` or `--jobs 3`.
The limit counts independent tasks. A single compiler can use several cores.
Try three for a candidate on a dedicated Studio, or two for a fresh baseline.
An exact-tree refresh with a verified suite only needs the native build.

With multiple jobs, verification overlaps native compilation, Rust test
preparation and Wasm compilation. It then runs native and Wasm checks
together. On a retry, the prior regression precheck runs alone before any
Wasm work. All workers finish before the runner takes performance samples.
The machine lock covers the entire run, including preparation. Keep other
jobs off the host.

Compare elapsed time on the same host, revision, build settings and
workload. Use the total in `report.md` or sum `stage_seconds` in `local.json`.
`task_seconds` shows individual overlapping costs and must stay out of
that total. Compare the A/A variation, sample ranges and outcomes as well
as elapsed time. Use one job if parallel builds exhaust memory or make
timings less stable. Serial verification defers Wasm until primary and
secondary measurements finish, which can save work on a failed screen.

## Screen a hypothesis

Record the pinned commit, owner, machine, proposed change, expected gain,
primary IDs and behavior at risk before editing. In an isolated checkout,
build two executables on the same machine with identical flags. Check the
affected behavior first. `no-pgo` builds work for discovery.

```sh
direnv exec . python3 -B "$runner" probe \
  --base-binary "$runs/before" --candidate-binary "$runs/after" \
  --primary json-decode-string-1 --out "$runs/discovery"
```

The probe measures five alternating pairs of identical baseline copies,
then five fresh baseline and candidate pairs. It reports whether every primary
won at least four times and cleared both 10% and twice the median absolute
paired variation. A completed probe writes its decision to `discovery.json`.
Its exit status indicates whether it collected valid measurements. Discovery
never certifies a candidate.

## Verify a committed candidate

When several compatible changes address the same bottleneck, probe each
against the pinned base, then probe the combination. Record each result and
commit the selected batch and its tests on a branch based on that main.
Verify the combined revision once. Repeat `--primary` for co-primary cases
in the same document. Keep independent hypotheses separate.
Start CI on a draft PR in parallel with local acceptance on the reference
machine. Verify the same clean commit. In this example set `PR` to its number.

```sh
direnv exec . python3 -B "$runner" verify \
  --baseline "$runs/main-1" --out "$runs/trial-1" \
  --hypothesis 'Reduce repeated binding work on typed calls by 10%.' \
  --primary json-decode-string-1 --group-size 3 --pr "$PR"
```

The default document is the [JSON micro benchmark](../../../areas/rbel/benchmark-json-decode-micro.rbel.md).
Use `--document PATH` for a different tracked document with named examples.
Repeat `--primary ID` for co-primary cases. Choose the group size in advance.
The default is three. Use one for an ungrouped trial.

1. Check the clean revisions, local toolchain and baseline digests. Run the
   native build, focused Rust tests, checked examples, reference comparisons,
   CLI and real terminal checks. Add specific tests for the change.
2. Use equal-length sibling executable paths and alternate AB and BA in fresh
   processes. Set each floor to the greater of 2% and twice the median absolute
   change over five A/A groups, rounded up to 0.01 percentage point. Each group
   uses the median of its paired percentage changes. Require that floor and
   four wins in five groups, then swap paths and require the same floor and
   eight wins in ten fresh groups. A failed primary ends the trial.
3. Compare the remaining JSON cases, check native and Wasm behavior and run
   one full correctness pass plus five samples per workload. The suite reuses
   the test and native executables from step 1, including for the Dungeon
   replay. Compare all original 130 IDs and any new
   workloads. A newly missed target blocks acceptance. A slowdown above 10%
   triggers ten fresh pairs of the relevant document. Apply the
   [material regression policy](../experiment-protocol.md#material-regression-policy)
   to every flagged case, including siblings. Report paired percentage and
   nanoseconds per operation, caller impact and cumulative drift. On a retry,
   precheck previously failing cases before the expensive suite.
   Cases without a standalone document, including terminal
   replay and correctness duration, need separate investigation if flagged.
   The runner compares the single duration with the baseline duration or a
   historical five-run median. Use the standalone no-argument `bench.sh`
   for a five-run investigation on an idle machine.
4. Inspect the local stage times in `report.md` and `local.json`, the
   workload medians and ranges in `suite.txt`, individual samples and
   slower cases. Exit 1 means the local decision failed. An invalid input,
   interrupted check or failed external command cannot certify a run.
   Keep each run for review, including failures.

The `material-v1` rule blocks a repeated slowdown when it exceeds 10% and
adds at least 500 ns per operation. A repeated slowdown above 10% below that
floor requires caller review. Check the measured impact on each affected
caller, including realistic repetition counts. Stop if there is material
harm or unresolved uncertainty. Correctness, target, parity, primary and CI
requirements still apply.

For a same-base retry, add `--retry-of "$runs/trial-1"` to `verify` and choose
a fresh output directory. The runner tests previously slow cases against
their original references after the optimized build. A material failure
stops the run before the full suite. After two consecutive material failures,
isolate or remove the responsible change. A passing precheck still requires
independent confirmation.

## Reassess an older run

For a complete run from the percentage-only runner based on #213, use the
original checkout and a new directory. This checks saved binary and report
hashes, recomputes the suite comparison and replays the raw repeat pairs.
It leaves the source intact, runs no benchmarks and carries over no CI result.

```sh
direnv exec . python3 -B "$runner" reassess --source "$runs/trial-old" \
  --baseline "$runs/base213" --out "$runs/trial-1"
```

Missing or mismatched evidence requires a fresh verification.

## Certify the measured revision

Without `--pr` the command stops after local verification. If the local checks
passed, run this step separately once the PR exists. This also lets you retry
a transient GitHub failure without timing again.

```sh
direnv exec . python3 -B "$runner" certify --out "$runs/trial-1" --pr "$PR"
```

If caller review is pending, `verify --pr` stops before contacting GitHub.
Use the same output directory with `certify` and add `--caller-review "$evidence"`.
Include each caller, its measured change and a reference to the measurements.
The coordinator assesses the evidence. The runner requires a nonempty note,
records it in `verification.json` and checks for it again before reuse.
The note cannot override a failed check.

Certification waits for CI and checks the repository, base and head commits,
required jobs, review state and local evidence. Only a successful run writes
`verification.json`. Review all results and any outstanding feedback before
merging. Include the measurements in the PR description. Record the outcome in
the project log at the next commit. Changing the proposed commit requires a
new verification.

## Check callers during discovery

The caller check compares the entire workload document with its saved
fingerprint. Keep the inputs intact when interpreting a result.

| Workload | What to look for |
| --- | --- |
| [lengthcall](../results/json-segments-225/verified-225/lengthcall/workloads.rbel.md) | Longer lists come first. Compare the public sort with the separate closure and fold examples. |
| [pushcall](../results/json-segments-225/verified-225/pushcall/workloads.rbel.md) | Each push puts the newest item first. The final reversal restores input order. |
| [sortcall](../results/json-segments-225/verified-225/sortcall/workloads.rbel.md) | The first benchmark sorts the same five integers repeatedly. |
| [textcall](../results/json-segments-225/verified-225/textcall/workloads.rbel.md) | Check the expected strings before comparing timings. The helper reverses the prefix twice to preserve its order. |

Use a clean candidate checkout containing the helper, both same-host reference
runs and a prebuilt native PGO executable in `$runs/early/native`. Supply the
full candidate commit and binary SHA-256 recorded at build time. The helper
checks both against the checkout and file. It trusts the build record for
the binary's provenance. Keep any experiment-specific guards in place.

```sh
direnv exec . python3 -B "$runner" caller-precheck capture \
  --source "$runs/early" --commit "$build_commit" --native-sha256 "$native_sha256" \
  --baseline "$runs/main-1" --frozen "$runs/base213" --out "$runs/early-callers" \
  --family callers --family somecall --family sortcall --family textcall
```

Choose each family explicitly. Under one measurement lock, capture compares
each family with main and then #213 using the stages below. It checks the
inputs again and reconstructs all reports before writing `diagnostic.json`.
Keep the printed SHA-256 separately in the experiment log. Leave the output
directory unchanged, including stderr logs. Replay from the repository root
with the same checked documents, without the binaries or measurement lock.

```sh
python3 -B "$runner" caller-precheck replay --saved "$runs/early-callers" \
  --sha256 "$digest_from_capture"
```

The digest detects changes after capture only if its separate copy is trusted.
It cannot authenticate the host. Both commands print repeat deltas per call
and per benchmark loop. Inspect each `callers/FAMILY/REFERENCE/replay.json`
for all stages and raw pair hashes. These diagnostics cannot supply a local
decision, retry, caller approval or certification. Run `verify` and any needed
caller review separately.

## Replay callers before certification

After a successful local verification, run this optional check in the same
clean candidate checkout on the reference host. Supply the same moving and
frozen baselines. Use a fresh output directory outside the original runs.

```sh
direnv exec . python3 -B "$runner" callers --source "$runs/trial-1" \
  --baseline "$runs/main-1" --frozen "$runs/base213" --out "$runs/callers-1"
```

This runs the [seven checked documents from #225](../results/json-segments-225/verified-225/)
against each reference. Repeat `--family` to narrow the selection, for
example `--family callers --family somecall`. The runner holds the measurement
lock across all families. It checks power, binaries, documents and call counts,
then uses five A/A pairs, five screening pairs and ten fresh pairs with
executable locations exchanged. Each stage alternates AB and BA. A is the
reference. B is a second reference copy for A/A and the candidate otherwise.

Inspect `report.md` and `summary.json`. Each family and reference retains its
design, inputs, diagnostics, raw pairs, summaries and totals. The reports
check raw seconds per operation against the saved summaries. To regenerate a
report offline, add `--saved "$runs/callers-1"` and change `--out` to a new
directory. For the original `arch-*.py` runs use their common parent as
`--saved`. Retain the original build directories and Git objects. Offline
replay compares the recorded host identities without taking the lock.

The legacy `material` field in each totals file describes the entire timed
loop. Review per-operation cost separately. For example, 8,000 repetitions
of a single map end test are a stress check. The public eight-item map runs
eight callbacks per invocation. Use its directly measured time. Never add
the end-test cost to the map result or infer production volume from the
benchmark count. Check additional affected callers, realistic frequencies,
target losses and budgets separately. Record gaps and the reviewer's
conclusion in `--caller-review`. The command never certifies a run.

## Refresh merged main

```sh
git fetch origin main
git switch main
git merge --ff-only origin/main
direnv exec . python3 -B "$runner" refresh \
  --verified "$runs/trial-1" --out "$runs/main-2"
```

An identical Git tree, matching reference environment and intact verification
allow reuse of just the full-suite report. This works across a squash merge.
A different tree or environment triggers the full suite. Missing or corrupt
files in a supplied run stop the command. Investigate and refresh without
`--verified` for a fresh full suite. In every case, rebuild clean main and
remeasure the focused workloads. Compare them with the candidate before
starting another experiment. Count each merge toward the five-merge review.

### Report JSON decoding after refresh

From the repository root, print the [original nine decoding targets](../roadmap.md#1-json-decoding)
for one completed refresh. The full response with its schema and the plain
control appear separately.

```sh
python3 -B "$runner" decode-report "$runs/main-2"
```

The count uses unrounded medians. Eight small cases must be below 1 ms,
including the empty object with a schema. The bare empty object is excluded.
Notification meets its target at or below 1 ms. Suite status stays separate.

The command checks five raw samples per case against the saved medians and
ranges in `baseline.json`. It trusts the recorded revision and native digest.
Changes that preserve those summaries can go undetected. It only prints a
report, takes no measurement lock and never certifies a result. Check host
and build compatibility separately before comparing different runs.

### Check for drift during refresh

On clean, up-to-date main, add the previous clean baseline used by the
verified candidate. Keep all three original builds and their raw records.

```sh
direnv exec . python3 -B "$runner" refresh --verified "$runs/trial-1" \
  --previous "$runs/main-1" --out "$runs/main-2"
```

With exact suite reuse, this checks the host, trees, binaries, suite hashes,
accepted confirmation and secondary pairs, and previous five-sample logs.
It rebuilds main and records five fresh observations of each workload.
The first comparison uses those medians against two distinct references,
the accepted executable and previous clean main. A different verified tree
or environment still takes the full refresh path without comparing unrelated
builds. Omit `--previous` for the original manual comparison workflow.

- A slowdown over 10% or newly lost JSON target against the accepted
  executable triggers a matched comparison across all focused documents.
  Against previous main, the same signals select entire affected documents.
  Add `--repeat-all` to request every document against both. The report
  records that choice.
- Under the same lock, each comparison takes five A/A pairs, ten direct
  pairs and ten with locations swapped. Only the latter two contribute to
  the combined column. Examine each placement and sibling separately.
  These diagnostics never supply discovery, verification or clean samples.
- A lost target stays visible even if the repeat improves. A target loss
  or a slowdown over 10% on either placement or their combined result
  holds back `baseline.json` for investigation. Keep the failed output and
  establish a fresh full baseline in a new directory without `--verified`
  or `--previous`. This check concerns baseline reliability. Candidate
  regression rules remain unchanged.

See `drift/report.md`, `drift/initial.json` and `drift/summary.json`. The
initial file records all clean ranges and the selected documents before
paired checks begin. A successful refresh retains its original five samples
even if the repeats differ. To check saved results without acquiring the
measurement lock, running an executable or publishing a baseline, use

```sh
python3 -B "$runner" drift --source "$runs/main-2" --verified "$runs/trial-1" \
  --previous "$runs/main-1" --out "$runs/review-2"
```

For earlier separate captures, point `--accepted-pairs` and
`--previous-pairs` at the roots containing the per-document pair logs.
Keep both references distinct. Missing required samples or inconsistent
hashes stop the replay. A saved repeat failure exits 1.

## Analyze a saved macOS sample

Use [analyze_sample.py](analyze_sample.py) for new profiles and fresh reviews
of saved reports. The [archived analyzer](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-performance/results/dungeon-moves/cpu-sampling-attempt/analyze-sample.py)
belongs to the original evidence. In a profiling script, change only the
analyzer path and choose a fresh output prefix. To review an existing capture
without running the sampler or evaluator, use

```sh
python3 -B projects/rbel-performance/pipeline/analyze_sample.py \
  tmp/profiles/run-1/native.sample.txt --output-prefix tmp/profiles/review-1/tree
```

`tree.annotated.json` retains the raw frames and thread roots. A wait such as
`__select` anywhere in a stack still marks it idle. Evaluator symbols such as
`select_bindings` and `select_branch` no longer match a wait. Inspect the full
stack before interpreting a tag. `tree.summary.json` counts each frame's samples
after subtracting its direct children. These counts describe the sampled tree
and cannot establish latency or speedup. An unparsed line or inconsistent
count suppresses totals and returns a failure. Existing outputs are never
overwritten.

## Test the runner

```sh
python3 -B -m unittest discover -s projects/rbel-performance -p 'test_*.py'
python3 -B -m unittest discover -s coworkers/rbel-bootstrap -p test_cache_images.py
```

The unit tests use temporary executables and saved benchmark data. They run
without building RBel or contacting GitHub.

## Backlog

- Reuse named Rust filter sets while preserving per-filter match checks.
- Generate a draft PR evidence section with links to the raw runs and gaps
  for reviewer decisions. Keep private host metadata local.
- Show the current stage, elapsed time and first failure from existing logs.
