# Fresh main 9cc3884 lifetime profile

One diagnostic run of the unchanged observed Dungeon Crawler PTY workflow on runtime 9cc3884. The driver loads the prepared adventure, examines the bell, then leaves the crypt. It retains the actual submitted source, prompt handling, complete rendered responses, author check, and eight-message conversation check. Both moves completed with zero provider calls.

## Provenance and changes

The instrumented source is a disposable git archive of 9cc3884, extracted to /tmp/rbel-9cc-lifetime-src. Its only changes are the existing post-captured/lifetime-only.patch instrumentation, with the profiler output directory changed from /tmp/e9-lifetime-profile to /tmp/rbel-9cc-lifetime-profile. The copied driver changes only saved metadata to head/runtime_revision=9cc3884 and instrumentation=lifetime-only.patch. Its source submissions, PTY handling, prompt pattern and actual observed workload are unchanged.

control.json is the parent's completed /tmp/rbel-main-9cc3884/real-baseline.json from the fresh unmodified binary. That JSON reports documentation commit 2c0f2bc836ee783c61b980024f02fa4e0e33ecad and dirty=true. Git comparison verified no differences from 9cc3884 in coworkers/rbel-bootstrap, areas/rbel, areas/cwp, or the observed projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md fixture. The control runtime is therefore 9cc3884. The diagnostic fixture was also verified byte-for-byte against its archived revision.

Build used direnv exec from the current trusted checkout and its cached dev shell. Sandbox restrictions prevented refreshing that checkout's .direnv reload helper; direnv explicitly reused the cached shell. The completed instrumented build and diagnostic run owned the serial CPU slot. No production sources or experiment log were edited. No binary or full archive is packaged.

## Results and limits

|Phase|Unmodified control seconds|Instrumented seconds|Profile interval ms|
|---|---:|---:|---:|
|Startup|0.137|0.155|not traced|
|Load prepared adventure|26.724|28.056|27337.969084|
|Examine bell|0.258|0.271|262.534375|
|Leave crypt|0.369|0.350|339.741958|

Single diagnostic/control runs are observations, not speedup estimates. PTY wall time includes source input and output. Lifetime timing begins at Enter after name inventory and ends after event, terminal-line handling and view; it does not include the final redraw. Instrumentation, retained values and trace writes can perturb execution. Host durations are inclusive and cannot be added to overlapping public lifetimes.

Exact submitted source and rendered-output parity passed for every phase; parity.py removes only four explicit diagnostic record prefixes. It preserves progress prompts, narration, all code echoes and all other output. parity.json records source and output matches separately. Control/profile JSON retain the full original text. Both runs required termination after PTY EOF failed to exit within ten seconds; this happened after measurements and is recorded by the original driver.

Bell has five unmatched lifetimes and five crossing observations; exit has five unmatched and six crossing. The shared excluded labels are cwr/demo-post, cwr/demo-dispatch-response, text-adventuring/submit-reply, cwr/request-invocation and cwr/demo-request-message-invocation. The offline analysis excludes every completed interval with an unmatched label before sweeping. It then assigns each time segment to the latest-started active balanced observation. This is observed lifetime attribution, not independent exclusive CPU cost; residual wrappers and unobserved time require further profiling. The patch's original per-function deepest field uses child subtraction and is deliberately not the ranking source.

Largest balanced observed move segments, milliseconds:

|Observation|Bell|Exit|
|---|---:|---:|
|dungeon-play/move|not observed as named descriptor|53.296|
|text-adventuring/rule-response|31.175|32.066|
|cwr/demo-finish-response|25.468|25.135|
|cwr/demo-read|22.858|29.364|
|cwr/send-message|16.845|16.317|
|cwr/read-resource|15.589|22.535|
|cwr/demo-authorize|14.102|17.759|
|reduce|see sweep.json|30.468|

The separately swept prepare-region guard spans overlap these observations: 18.386ms bell and 18.482ms exit. They are not additional cost. Full ranking, call counts, inclusive intervals, unmatched labels and guard results are retained in sweep.txt/sweep.json and the raw span files.

## Reproduction

Run builds and PTY measurement only when the serial CPU slot is available. From a trusted repository checkout:

```sh
set -eu
repo=$(pwd)
artifacts="$repo/projects/rbel-performance/results/dungeon-moves/latest-main-9cc3884/profile"
scratch=$(mktemp -d /tmp/rbel-9cc-lifetime-repro.XXXXXXXX)
git archive 9cc3884 | tar -x -C "$scratch"
# Check this command succeeds before proceeding:
(cd "$scratch" && patch --dry-run -p1 < "$artifacts/lifetime-only.patch")
# Apply unchanged content, then check success:
(cd "$scratch" && patch -p1 < "$artifacts/lifetime-only.patch")
# Check build success before running the driver:
direnv exec "$repo" sh "$scratch/coworkers/rbel-bootstrap/build.sh" "$scratch/rbel"
mkdir -p /tmp/rbel-9cc-lifetime-profile
(cd "$scratch" && python3 "$artifacts/driver.py" /tmp/rbel-9cc-lifetime-profile/new-profile.json "$scratch/rbel")
```

The profiler overwrites /tmp/rbel-9cc-lifetime-profile/spans-0.tsv through spans-2.tsv on each fresh process. Preserve them before another run. This package uses spans-v2-N.tsv copies because the unchanged inherited sweep.py maps recorded spans-N.tsv paths to that preserved naming convention.

Offline replay of the packaged evidence (no runtime execution):

```sh
python3 projects/rbel-performance/results/dungeon-moves/latest-main-9cc3884/profile/parity.py
python3 projects/rbel-performance/results/dungeon-moves/latest-main-9cc3884/profile/sweep.py
```

## Earlier patch instruction failure

The inherited README recommended git apply. In this standalone archive, git apply --check failed with `error: dev/null: No such file or directory`: the public_lifetime.rs new-file diff has a /dev/null source header but lacks explicit `new file mode 100644` metadata. Standard patch -p1 --dry-run checked all seven files successfully, and patch -p1 applied the exact content without offsets or rejects. This package documents that working route; it does not alter the prior artifact.

The initial shell unexpectedly continued into an uninstrumented build after the failed git-apply check. That build was allowed to finish before the patch was applied and a fresh instrumented build completed. No measurement used the uninstrumented scratch build. It is excluded from the profile evidence.

The parent subsequently applied the following metadata-only repair to the old artifact: add `new file mode 100644` after the public_lifetime.rs diff header, validate git apply --check against a fresh archive, and update the old README to check each dependent step or use set -e. Alternatively, its README can use the already validated patch -p1 dry-run/apply sequence without any patch-content change.

The new-main patch retained here remains the exact originally applied copy, including its old header metadata; use the documented patch -p1 route for this copy.
