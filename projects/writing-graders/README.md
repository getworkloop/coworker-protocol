# Writing graders

The review app sends the selected file to OpenRouter. Choose a file you
can share with that service. Luna identifies clauses and Jev classifies
their grammatical voice. A separate Jev request evaluates who acts using
the same document and clauses. Neither request receives the other’s grades.
Check their work against the source before editing.

The [writing intent](INTENT.md) explains what readers should gain. See the
[rubrics](rubrics.md) and [worked review](example.md) for how to interpret
a voice grade and assess actor clarity separately.

## Local writing review

From the repository root, with the development shell and `OPENROUTER_API_KEY`
set, build the Wasm bridge and install the Python host dependency.

```sh
sh projects/writing-graders/build-wasm.sh
uv venv projects/writing-graders/.venv
uv pip install --python projects/writing-graders/.venv/bin/python -r projects/writing-graders/requirements.txt
projects/writing-graders/.venv/bin/python projects/writing-graders/review.py
```

Open the URL printed by the server and enter a repository file path.
Set `VOICE_SEGMENTER_MODEL` to select the Responses model. The default Wasm
artifact is `~/.cache/rbel/rbel-python-bridge.wasm`; set `VOICE_RBEL_WASM`
to override it for both building and running. Rebuild after runtime changes.

Each new review starts its own evaluator. Repeat assessments through the
same Python `ReviewSession` reuse its loaded program by default. Clear
**Reuse evaluator within this review** to isolate each call. Python callers
can pass `reuse_evaluator=False` to `ReviewSession`, and HTTP callers can
include `{"reuse_evaluator": false}` in the `/api/assess` request. The generic
`RbelHost` creates a fresh evaluator by default.

## Reading and correcting grades

The app stores reviews in `~/.local/share/writing-graders/reviews`. Set
`VOICE_REVIEW_DIR` to change that location. Each clause keeps its original
classification and grade. Correcting a label updates the displayed grade.
Choose **Use Jev’s classification** to restore the original.

The active percentage counts active clauses among all active and passive
clauses. The grader abstains on unclear or inapplicable spans and excludes
them from the percentage. Check for omitted clauses separately.

## Comparing a revision

Review the original, edit the passage, and review it again. Choose the matching
clause in each saved review by reading the text. Clause numbers start at 1
and can shift after an edit. Copy the review IDs from the heading above each review.

```sh
python3 projects/writing-graders/compare.py BEFORE_ID:1 AFTER_ID:2
```

Check the printed excerpts before interpreting the changes. The comparison
shows each dimension separately. A decline deserves review even when the
other score improves. Missing assessments, abstentions, and changed rubrics
leave that dimension undecided. Older reviews can lack clarity grades.
Voice corrections leave clarity grades intact.

## Checking the grader offline

From the repository root, run the example with Python. The integration test
also needs the Wasm bridge and Python environment above. Both run locally.

```sh
python3 projects/writing-graders/test_example.py
projects/writing-graders/.venv/bin/python projects/writing-graders/test_review_rbel.py
```
