# Independent bounded reduce-join trial

Disposable archive of merged `2eaf829`; no shared checkout edits. This is a screen, not retention/full validation. Original PG `reduce` and `cons` remain exact. See `ATTACHMENT.md` for hypotheses, complete-group guards, optional canonical-if certificate, revision invalidation, fallback and allocation limits.

`candidate.patch` is the complete four-file source change, including focused tests. Apply with `patch -p1` at a clean archive root. `frozen-source.json` pins the exact source, `generator-proof.json` verifies explicit generator rendering and exact source body, `generated.rs` preserves output. `rbel` is optimized, measurement-free. Binary SHA and exact build command are in `runtime-build-metadata.json`. The separate optimized `native-tests` binary used the same frozen source.

Commands from the trusted repository root:

```
direnv exec . sh /tmp/rbel-reduce-compilation-trial/source/coworkers/rbel-bootstrap/build.sh /tmp/rbel-reduce-compilation-trial/native-tests --test
direnv exec . /tmp/rbel-reduce-compilation-trial/native-tests bounded_reduce_join --nocapture
direnv exec . sh /tmp/rbel-reduce-compilation-trial/source/coworkers/rbel-bootstrap/build.sh /tmp/rbel-reduce-compilation-trial/rbel
direnv exec . python3 /tmp/rbel-reduce-compilation-trial/screen.py
direnv exec . python3 /tmp/rbel-reduce-compilation-trial/real-screen.py --candidate /tmp/rbel-reduce-compilation-trial/rbel --output /tmp/rbel-reduce-compilation-trial/real-pair
```

Do not rerun the last two commands without a fresh serialized CPU slot; the real driver intentionally refuses an existing output directory. Direnv used the cached approved development shell after its refresh-file writes were sandbox-denied; complete stderr is preserved.

Five focused tests passed, covering zero through four elements, exact singleton/final dotted payload identity, fresh join allocation and original interpreter parity; five/malformed/dotted/cyclic spine and nonjoin direct declines; callback right-fold order and once-only error; optional descriptor/registry refusal with other plans attached; helper/primitive/registry epoch invalidation and reattachment refusal. Existing VM admission's depth<1900 and arity guard remain unchanged. Cycles are tested by direct plan decline, without asking the original unbounded fold to terminate.

First test build failed only because fixture `unwrap_err()` requires Value:Debug. Original source and `build-tests.log` are retained; the repaired assertion uses `.err().expect()`, with `build-tests-repaired.log`. No algorithm change followed that failure. `focused-tests.log` preserves all results.

Component screen uses the ORIGINAL `/tmp/rbel-private-list-components/source/areas/rbel/private-list-components.rbel.md`, unchanged calls/input/setup/expectations. Twelve cases, three alternating pairs, explicit pinned baseline SHA, direnv on every invocation. `timing=closure` evaluates operands before the timer; expected result checking is built into the benchmark outside timing. `screen-metadata.json`, `screen-stages.json`, six stdout/stderr pairs, `screen-summary.json` and `.tsv` contain all raw observations and medians/ranges. Nanoseconds in summaries are per call, not full batch. Primary reduce-two median 975→464ns (-52.41%); secondary reduce-three 1435→599ns (-58.26%). The arbitrary-callback count proof's median rises 5.39% (single-call case), retained explicitly; none of the twelve median regressions exceeds10%. No reruns or discarded component samples.

The one real pair runs one original workflow per binary; moves are warm after the unchanged adventure load. It has no excluded-prime cohort and is not a workflow median. `driver-proof.json` proves AST equality of the original collector, submitter and all three submission calls. `real-pair/metadata.json` pins workload and binaries. Each record is checked against the known clean reference SHA e75c984165f7dec838e027d1a43e86ea7b37a91ee1f54347dcc4f84e18108234, requiring exact source/rendered transcript and zero providers. Raw startup/load/both moves, shutdown evidence and exact parity are preserved in `real-pair/`.

No full native/Wasm/document confirmation, commit, PR, merge, production retention, or extra PTY measurements have been performed.
