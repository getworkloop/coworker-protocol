# Frozen equality screen — preparation only

Pinned merged source 2eaf829, independent of unmerged implementation experiments. No build or measurements have been run here. `source/` is a disposable archive. `provenance.json` identifies measured origins; `SHA256.json` freezes every fixture/runner/provenance file outside the archive.

`equality.rbel.md` copies four complete fences byte-for-byte from `/tmp/rbel-whole-count-legs/legs.rbel.md`: primary `equal-input-to-prepared-reconstruction-18`, then its -5 control and original whole-count -5/-18. All keep calls=100 and timing=closure. The sharing proof, prepared n/u/rebuilt objects, callback scope, complete expected values, and timed expression remain unchanged. Preparation and expected-result checks occur outside the closure clock through the existing benchmark harness.

`checkpoint.rbel.md` is a byte-identical copy of the measured nonzero document: actual captured 5/18/18 canonical values, original independent setup checks, 20 calls each, exact dynamic lock and `(fn (message) 'caught)` error descriptor. Its binary/ternary public comparisons retain their original timing mode. Keeping the documents separate preserves their private/public execution contexts and avoids introducing global helper rebindings. The pinned official root has no standalone ordinary atom/structural-equality control matching this request; none has been invented or substituted from get/comparator workloads.

After CPU permission, from the trusted checkout:

```sh
direnv exec . python3 /tmp/rbel-equality-screen-fixtures/run.py \
 --baseline /absolute/path/to/baseline-rbel \
 --candidate /absolute/path/to/candidate-rbel \
 --scratch-base /tmp/rbel-equality-screen-fixtures/source \
 --output /tmp/rbel-equality-screen-fixtures/results
```

The runner does five alternating pairs, baseline-first on odd pairs and candidate-first on even pairs. Each variant executes the two documents serially. It retains full stdout/stderr and command/exit/timestamp records, hashes both binaries, records direnv environment, requires all six case IDs exactly, stops on first failed expectation/process, and reports five-sample median/min/max per case and binary. Never overlap with any other build or measurement. Output directory and scratch fixture destinations must be fresh; for another authorized run create a new archive with `git archive 2eaf829` rather than modifying existing evidence. No timing result exists yet.
