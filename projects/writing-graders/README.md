# Writing graders

## Local writing review

The writing grader currently assesses one dimension: grammatical voice.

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

Assessment validation, ordered source matching, source offsets and classification
checks live in `writing-grader.rbel.md`, so they are shared by hosts.
Run `projects/writing-graders/.venv/bin/python
projects/writing-graders/test_assessment_rbel.py` to check Unicode offsets,
repeated clauses and rejected model outputs through the RBel Wasm host.
Whitespace-only clauses use RBel’s `whitec` predicate (space, tab, newline
and carriage return).

The current RBel source matching is substantially slower than Python's native
string search. In a local Wasm check, matching after a 1,000-character gap took
8.22 seconds (including document loading), versus 0.11 seconds for a match at
the start. Larger files need [performance work](https://github.com/getworkloop/coworker-protocol/pull/124) before relying on this reviewer.
