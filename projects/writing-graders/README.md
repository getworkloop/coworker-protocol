# Writing graders

## Whole-text writing grade

The `grade--writing` action grades a piece of text for active voice. It returns
a list containing the dimension, score, confidence, and reason. The score is +3
for all active voice, +2 for a majority, +1 for an even split, -1 for a
minority, -2 for barely any, -3 for none, and 0 for ungradable text.

The [active voice samples](active-voice-samples.rbel.md) illustrate the six
gradable scores. The [Codex provider](grade-writing-codex.rbel.md) delivers an
action as a synthetic tool result and starts a turn with no user input.

From a development shell, run the controlled CWR action check:

```sh
./coworkers/bin/rbel projects/writing-graders/grade-writing-check.rbel.md
```

To run a public example against the configured Codex provider:

```sh
WRITING_GRADE_TEXT='The team shipped the release.' ./coworkers/bin/rbel projects/writing-graders/grade-writing-live.rbel.md
```

To compare all six labeled samples against the configured provider, run
`./coworkers/bin/rbel projects/writing-graders/active-voice-samples-live.rbel.md`.

The live example creates an in-memory Coworker Runtime ([[CWR]]) graph and a
new Codex thread for each action. It sends the submitted text to the configured
model provider. The action is not yet installed as a workspace service.

## Local active-voice review

From the repository root, with the development shell and `OPENROUTER_API_KEY`
set, build the Wasm bridge and install the Python host dependency:

```sh
sh projects/writing-graders/build-wasm.sh
uv venv projects/writing-graders/.venv
uv pip install --python projects/writing-graders/.venv/bin/python -r projects/writing-graders/requirements.txt
projects/writing-graders/.venv/bin/python projects/writing-graders/review.py
```

Open the URL printed by the server and enter a repository text file. The file is
sent to OpenRouter: the RBel OpenResponses adapter requests Luna clause
identification via host HTTP, and the CWR OpenRouter Decisions adapter requests Jev classification through the
same host HTTP capability. Set
`VOICE_SEGMENTER_MODEL` to select the Responses model. The default Wasm
artifact is `~/.cache/rbel/rbel-python-bridge.wasm`; set `VOICE_RBEL_WASM`
to override it for both building and running. Rebuild after runtime changes.

Each new review starts its own evaluator. Repeat assessments through the
same Python `ReviewSession` reuse its loaded program by default. Clear
**Reuse evaluator within this review** to isolate each call. Python callers
can pass `reuse_evaluator=False` to `ReviewSession`, and HTTP callers can
include `{"reuse_evaluator": false}` in the `/api/assess` request. The generic
`RbelHost` creates a fresh evaluator by default.


Reviews are stored under `~/.local/share/writing-graders/reviews`; set
`VOICE_REVIEW_DIR` to change that location. Original classifications and
reviewer corrections are saved separately. Unclear or non-applicable clauses
are excluded from the active percentage. Models can be wrong or omit clauses.

Run `projects/writing-graders/.venv/bin/python
projects/writing-graders/test_review_rbel.py` for the simulated assessment,
callback error and persistence checks. The test makes no model requests.
