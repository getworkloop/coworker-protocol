# Dungeon move diagnostics after captured-call admission

This directory preserves a diagnostic run of the stock Dungeon Crawler workflow after the captured-call change merged as `e9d690c`. The workflow loaded the prepared adventure, examined the bell, and left the crypt. It completed normally with zero provider calls. Submitted source and output matched the control after diagnostic lines were removed.

The control binary was `/tmp/keep-admission-rebased-runtime`, built from `33c0538`. The runtime and language sources under `coworkers/rbel-bootstrap` and `areas/rbel` were identical between that commit and `e9d690c`. The diagnostic binary added the saved instrumentation patch to an archive of `e9d690c`.

## Saved evidence

`control.json` and `profile-v2.json` contain phase timings, submitted source, and terminal output. `lifetime-only.patch` contains the instrumentation used for the v2 profile, including the profiler module. `spans-v2-0.tsv`, `spans-v2-1.tsv`, and `spans-v2-2.tsv` preserve the load, bell, and exit interval data. The paths printed in the JSON refer to the original scratch directory. `sweep.py` reads the preserved files beside it and produces `sweep.json`; `sweep.txt` contains the saved console report.

`admission-light.patch`, `admission-light.json`, and `admission-light.txt` preserve a separate admission trace. `writer-controls.rbel.md` contains small loaded writer controls. `component-samples.txt` holds five component timing samples in milliseconds, including the writer controls. Those samples do not replace measurements of the complete workflow.

The earlier `profile.json` and intermediate profiler sources remain in the original scratch directory and are not part of this bundle. That earlier analysis subtracted nested child durations across nonlocal continuation crossings, which made its deepest attribution invalid. Use the v2 interval sweep for the figures reported here.

## What the profiler measures

An observation starts when a public callable enters `fast-library`. The profiler keeps the exact continuation stack value and closes the observation when `mev` receives that same stack identity. Completed intervals retain their start and end offsets. The diagnostic also records region-preparation intervals and selected host operations.

Both move phases leave eight observations pending. The bell phase records nine continuation crossings and the exit phase records ten. Seven callable names have pending observations, so all completed observations with those names are excluded from the sweep. They are `cwr/await-outcome`, `cwr/demo-dispatch-response`, `cwr/demo-post`, `cwr/demo-request-message-invocation`, `cwr/request-invocation`, `cwr/select-action`, and `dungeon-crawler/submit-reply`.

For each segment of the measured event, the offline sweep selects the latest-started active interval among the remaining names. These nonoverlapping segments describe attribution to observed public calls. Compiled work and internal host calls can remain inside the nearest observed public call. Time with no eligible interval is retained as `<unobserved>`. The segments sum to the measured event duration. Inclusive durations overlap through nesting and recursion and must not be summed across names.

## Results and limits

The control took 714 ms for the bell and 817 ms for the exit. The instrumented run took 742 ms and 848 ms at the terminal. Its measured event durations were 722.231 ms and 824.634 ms, excluding emission of diagnostic reports and span files. These are one control/profile pair and provide attribution evidence. They do not establish a performance improvement or a stable overhead estimate.

| Observed public call | Bell ms | Exit ms |
| --- | ---: | ---: |
| `cwr/demo-find` | 50.31 | 69.15 |
| `reduce` | 35.65 | 66.91 |
| `cwr/submit-result` | 62.80 | 62.56 |
| `cwr/request-action` | 49.26 | 49.65 |
| `cwr/run-invocation` | 46.69 | 46.60 |
| `cwr/demo-read` | 37.52 | 40.77 |
| `cwr/demo-session-binding` | 34.61 | 37.96 |

Region preparation had 823 attempts and 306 successes for the bell, and 946 attempts and 326 successes for the exit. The sweep attributes approximately 22 ms to preparation in each move, roughly 3% of the measured duration.

Field reads accounted for 127 and 135 calls, with inclusive totals of 2.18 ms and 2.36 ms. `keep` had 12 calls in each move and inclusive totals of 2.39 ms and 2.33 ms. `some` had 14 and 16 calls with inclusive totals of 1.20 ms and 1.35 ms. `put` had 11 calls in each move, inclusive totals of 21.96 ms and 21.60 ms, and sweep attribution of 11.87 ms and 11.67 ms. `rem` had 11 calls in each move with inclusive totals of 9.997 ms and 9.833 ms.

Terminal line emission and `repl-view` each took about 0.05 ms per move. Nearly all measured time remained inside `repl-event`. Parsing and framing within that event were not measured separately. The residual cannot establish how much time belongs to reading, evaluation, or other unobserved work.

The admission trace also corrected an early hypothesis. `ordinary_stack` allows the standard dynamic bindings `err`, `ins`, `outs`, and `lock`. Canonical callback proof already receives the shadows from `region_stack`. Further compiler changes need evidence of the specific admission failure encountered by the workload.

## Recompute the saved analysis

Run this from the repository root. It reads saved data and performs no benchmark runs. The temporary output lets you compare against the checked-in JSON without overwriting it.

```sh
python3 projects/rbel-performance/results/dungeon-moves/post-captured/sweep.py \
  --output /tmp/post-captured-sweep.json > /tmp/post-captured-sweep.txt
cmp projects/rbel-performance/results/dungeon-moves/post-captured/sweep.json \
  /tmp/post-captured-sweep.json
```

The script defaults to its own directory, so an absolute script path works from any working directory. An optional positional directory selects another dataset with the same filenames. The default output is `sweep.json` in that dataset directory. The console parity check compares submitted source and cleaned output. The JSON `parity` field preserves the original analysis format and compares cleaned output only.

## Reproduce the instrumented workflow

The driver requires Python 3, a Unix PTY, a built RBel executable, and the repository's prepared Dungeon fixture. The build requires the checkout's configured Nix/direnv environment. Run the following from a trusted checkout with `e9d690c` available. The archive is disposable. `git apply` creates the profiler source included in the patch.

```sh
set -eu
repo=$(pwd)
artifacts="$repo/projects/rbel-performance/results/dungeon-moves/post-captured"
scratch=$(mktemp -d /tmp/rbel-post-captured.XXXXXX)
git archive e9d690c | tar -x -C "$scratch"
git -C "$scratch" apply "$artifacts/lifetime-only.patch"
direnv exec "$repo" sh "$scratch/coworkers/rbel-bootstrap/build.sh" "$scratch/rbel"
mkdir -p /tmp/e9-lifetime-profile
(cd "$scratch" && python3 "$artifacts/driver.py" \
  /tmp/post-captured-profile.json "$scratch/rbel")
```

The driver uses its working directory to find the fixture and passes that directory to RBel. Its output path and executable path are required arguments in this invocation. Its saved metadata literally reports `head=e9d690c` and `dirty=true`; those fields are fixed labels and do not inspect the executable. Use an archive of the stated revision when relying on them.

The saved patch writes `/tmp/e9-lifetime-profile/spans-N.tsv` and requires that directory to exist. Each new process starts numbering at zero and overwrites those filenames. Preserve the files named by the new run's `LIFETIME_SPANS` lines before running another trace. To analyze a new control/profile pair, place them in a separate dataset directory as `control.json`, `profile-v2.json`, and the corresponding `spans-v2-N.tsv` files, then pass that directory to `sweep.py`.

## Useful next measurements

Representative follow-up cases should include the actual mutable session lookup in `cwr/demo-session-binding`, the captured destructuring and numeric callback used by `cwr/demo-find`, and the `len`/`reduce`/`compose` chains under the REPL's real `err`, `lock`, and source-mark stack. Complete `cwr/read-resource` and `cwr/submit-result` paths also remain useful targets. Preserve record shapes, key/value types, hit positions, and list lengths when constructing isolates. A small standalone `find` case alone cannot explain the observed wrapper cost.

The saved patch includes explicit new-file metadata for public_lifetime.rs so git apply accepts it. This metadata-only repair preserves every instrumentation source line. The reproduction block stops on a failed dependent step.
