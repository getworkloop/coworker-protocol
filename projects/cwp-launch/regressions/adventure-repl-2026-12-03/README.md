# Adventure REPL failures — December 3, 2026

Two unresolved failures observed on `ac08b001b453636fb71207d5b767ca1b9268328c`
with local adventure and Codex adapter changes. This case preserves the inputs,
outputs, and retained source needed to investigate them. Neither failure has a
reliable deterministic reproducer yet. A successful rerun does not establish a fix.

| Case | Expected behavior | Observed behavior |
| --- | --- | --- |
| [Primitive arity](primitive-arity.md) | The first Dungeon move returns a reply and the REPL remains usable. | After 8.212 seconds, partial quoted output followed by `too many arguments to bootstrap primitive`. |
| [Unexpected exit](unexpected-exit.md) | The Pocket Monsters recall returns a reply, then conversation and scene inspection runs. | Five live turns and two software turns completed; the REPL closed during recall after 120.382 seconds without a reply or explanatory REPL error. |

The JSON captures retain every submitted form and partial output, along with
revision, dirty-tree status, timings, and driver errors. The Markdown transcripts
are readable copies. The original exit status was not captured; the cause of the
exit and whether the first failed move committed a reply remain unknown.

## Rerun

Use a disposable checkout to keep the source snapshot separate from current
implementation. From the repository containing this case:

```sh
case_dir="$PWD/projects/cwp-launch/regressions/adventure-repl-2026-12-03"
git worktree add --detach /tmp/cwp-adventure-repro ac08b001b453636fb71207d5b767ca1b9268328c
cd /tmp/cwp-adventure-repro
git apply "$case_dir/source-snapshot.patch"
cp "$case_dir/run.py" projects/cwp-launch/dogfood-text-adventures.py
nix develop -c cargo build --locked --manifest-path coworkers/rbel-codex/Cargo.toml
nix develop -c python3 projects/cwp-launch/dogfood-text-adventures.py --output-base /tmp/adventure-regression
```

This explicitly runs live Codex turns using the local signed-in provider; replies
vary. Allow up to 15 minutes per phase. The driver exits nonzero on an evaluation
error, missing reply caused by REPL exit, or timeout. Success requires the entire
sequence through final record/scene inspection. Read the output as well: this
runner does not assert narrative quality or every protocol field. It saves JSON
and Markdown incrementally, including partial failure output and future process
exit status. Capture stdout/stderr separately if needed.

`source-snapshot.patch` freezes the retained local adventure/runtime/adapter
changes against the observed base; it is test input, not an implementation fix.
It was retained after the observations, not captured atomically at failure time.
`run.py` also includes the subsequent cleanup change that tolerates an already
closed PTY and records exit status. Neither original capture had that extra data.
The snapshot intentionally does not include local environment settings or build
artifacts. The runner sets `RBEL_CODEX_ADAPTER` to the freshly built local adapter.

Local fake-provider/thread and text-printing probes did not reproduce the arity
error. A partial fake-provider adventure run was stopped before completion.
Those checks do not establish a provider, printer, or optimizer root cause.

## Check retained evidence without a provider

```sh
python3 projects/cwp-launch/regressions/adventure-repl-2026-12-03/check_capture.py
```

This verifies checksums and the observed failure boundaries; it does not execute
the runtime or turn intermittent observations into deterministic failing tests.
The case stays outside the default suite so it can be merged while unresolved.

Source discussion: Randall requested regression coverage, then clarified:
“i don't want to fix, i just want to put the regression up and merge it so that others can find it”.
Assistant observations and transcripts are retained here; player submissions,
software authors, and reply links remain as recorded in each transcript.
