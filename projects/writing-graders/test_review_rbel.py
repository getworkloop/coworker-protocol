"""Run with the review venv after building the Wasm bridge."""
import json
import os
import tempfile
import threading
import urllib.request
from pathlib import Path

import review
path = "projects/writing-graders/README.md"
text = (review.ROOT / path).read_text(encoding="utf-8")
candidates = [text[0:30], text[30:60]]
seen = []
def fake_api(path, payload, key):
    seen.append((path, payload))
    if path == "v1/responses":
        return {"id": "sample", "model": "test",
                "output": [{"type": "message", "content": [
                    {"type": "output_text", "text": json.dumps({"clauses": candidates})}]}]}
    return {"model": "test", "answers": {
        "clause_0": {"type": "choice", "choice": "active"},
        "clause_1": {"type": "choice", "choice": "passive"}}}

review.api = fake_api
review.DATA = Path(tempfile.mkdtemp(prefix="rbel-review-test-"))
server = review.ThreadingHTTPServer(("127.0.0.1", 0), review.Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
url = "http://127.0.0.1:" + str(server.server_port)
def request(path, body=None):
    headers = {"X-Review-Token": review.TOKEN, "Origin": url}
    if body is not None:
        headers["Content-Type"] = "application/json"
    data = json.dumps(body).encode() if body is not None else None
    with urllib.request.urlopen(urllib.request.Request(url + path, headers=headers, data=data), timeout=180) as response:
        return json.load(response)

os.environ["OPENROUTER_API_KEY"] = "test-only"
r = request("/api/assess", {"path": path})
assert [x["original"] for x in r["clauses"]] == ["active", "passive"]
assert all(text[x["start"]:x["end"]] == x["text"] for x in r["clauses"])
assert [x[0] for x in seen] == ["v1/responses", "alpha/decisions"]
assert set(seen[1][1]["questions"]) == {"clause_0", "clause_1"}
assert seen[0][1]["input"].endswith("DOCUMENT: " + json.dumps(text, ensure_ascii=False))
assert "Identify all independent" in seen[0][1]["input"]
for index, clause in enumerate(candidates):
    instruction = seen[1][1]["questions"]["clause_" + str(index)]["instructions"]
    assert "Classify the grammatical voice" in instruction
    assert instruction.endswith("Clause: " + clause)
request("/api/reviews/" + r["id"], {"index": 0, "correction": "unclear"})
r = request("/api/reviews/" + r["id"])
assert r["clauses"][0]["original"] == "active"
assert r["clauses"][0]["correction"] == "unclear"
isolated = request("/api/assess", {"path": path, "reuse_evaluator": False})
assert [x["original"] for x in isolated["clauses"]] == ["active", "passive"]
assert [x[0] for x in seen[2:]] == ["v1/responses", "alpha/decisions"]
server.shutdown()
server.server_close()

# The grader uses endpoints chosen by its host, independent of the local
# reviewer's OpenRouter configuration.
endpoints = []
def custom_http(request):
    endpoints.append(request["endpoint"])
    path = "v1/responses" if len(endpoints) == 1 else "alpha/decisions"
    return fake_api(path, request["body"], "test-only")
custom_runtime = review.ReviewSession("test-only").runtime
custom_runtime.host.capabilities["http"] = custom_http
custom_runtime.run_text(
    review.HERE / "writing-grader.rbel.md", "voice/assess", text, "test-model",
    "https://example.test/responses", "https://example.test/decisions",
)
assert endpoints == ["https://example.test/responses", "https://example.test/decisions"]

# A reuse-enabled review owns its evaluator and its loaded program.
with tempfile.TemporaryDirectory(prefix="rbel-review-session-") as temp:
    program = Path(temp) / "counter.rbel.md"
    program.write_text("""```rbel code
(set session/count 0)
(def session/next (text) (do (set session/count (+ session/count 1)) session/count))
```
""", encoding="utf-8")
    first = review.ReviewSession("test-only").runtime
    second = review.ReviewSession("test-only").runtime
    fresh = review.ReviewSession("test-only", reuse_evaluator=False).runtime
    assert first.run_text(program, "session/next", "café") == 1
    assert first.run_text(program, "session/next", "second call") == 2
    assert second.run_text(program, "session/next", "new review") == 1
    assert fresh.run_text(program, "session/next", "isolated call") == 1
    assert fresh.run_text(program, "session/next", "another isolated call") == 1
    try:
        first.host.eval_documents_text(
            [("broken.rbel.md", "```rbel code\n(set session/count 99)")],
            "(fn (text) text)", "failed replacement",
        )
    except ValueError as error:
        assert "unclosed" in str(error), str(error)
    else:
        raise AssertionError("unclosed RBel document unexpectedly succeeded")
    assert first.run_text(program, "session/next", "original evaluator") == 3

print("REVIEW_RBEL_TESTS_OK")
