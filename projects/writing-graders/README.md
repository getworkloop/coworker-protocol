# Writing graders

Help coworkers improve work documents with inspectable assessments of specific writing characteristics. The first planned assessment measures active voice using Jev and lets a person spot-check and correct its classifications locally.

**Status:** The local Python review app has been implemented and exercised with Luna and Jev; the reviewer embeds the Coworker Runtime ([[CWR]]) through its Python interface, using the RBel Wasm host. The existing lead-with-purpose experiment and calibration records remain historical experiments, not the selected first dimension.

**Owner:** Unassigned. Randall is guiding the direction.

**Dependencies:** Real repository files; the existing [Jev grader experiment](jev-grader.rbel.md); a suitable Jev connection; and usable file reading. [PR #115](https://github.com/getworkloop/coworker-protocol/pull/115) adds an RBel text reader, whose observed performance needs attention separately.

**Next action:** Review assessment quality and the experimental [Python-RBel integration](../../areas/rbel/python-integration/README.md), then plan streaming and JavaScript hosting.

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

Reviews are stored under `~/.local/share/writing-graders/reviews`; set
`VOICE_REVIEW_DIR` to change that location. Original classifications and
reviewer corrections are saved separately. Unclear or non-applicable clauses
are excluded from the active percentage. Models can be wrong or omit clauses.

Run `projects/writing-graders/.venv/bin/python
projects/writing-graders/test_review_rbel.py` for the simulated assessment,
callback error and persistence checks. The test makes no model requests.
