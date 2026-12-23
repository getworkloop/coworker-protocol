"""Run with the review venv after building the Wasm bridge."""
import json
import os
import tempfile
import threading
import urllib.error
import urllib.request
from pathlib import Path
from unittest.mock import patch

import review
path = "projects/writing-graders/README.md"
text = (review.ROOT / path).read_text(encoding="utf-8")
candidates = ["The review app sends the selected file to OpenRouter.", "printed by the server"]
seen = []
metadata = {"empty": [], "object": {}, "extra": [False, None, "", "café 🚀"]}
def fake_api(path, payload, key):
    seen.append((path, payload))
    if path == "v1/responses":
        return {"id": "sample", "model": "test",
                "output": [{"type": "reasoning"}, {"type": "message", "content": [
                    {"type": "other"}, {"type": "output_text", "text": json.dumps({"clauses": candidates})}]}]}
    if "actor_0" in payload["questions"]:
        return {"model": "clarity-test", "metadata": metadata, "answers": {
            "actor_0": {"type": "choice", "choice": "explicit"},
            "actor_1": {"type": "choice", "choice": "clear"}}}
    return {"model": "test", "answers": {
        "clause_0": {"type": "choice", "choice": "active"},
        "clause_1": {"type": "choice", "choice": "passive"}}}

def transport(provider):
    return lambda path, body, key: json.dumps(provider(path, json.loads(body), key))

body = '{"input":"café 🚀", "value":1e-400}'
reply = '{"value":1.00000000000000001}\n'
with patch("urllib.request.urlopen") as send:
    send.return_value.__enter__.return_value.read.return_value = reply.encode()
    assert review.api("v1/responses", body, "test-only") == reply
    sent = send.call_args.args[0]
    assert sent.data == body.encode()
    assert sent.get_header("Authorization") == "Bearer test-only"

review.api = transport(fake_api)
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
assert [c["grade"]["result"] for c in r["clauses"]] == [3, -3]
assert r["clauses"][0]["grade"]["grader"] == "test"
assert all(text[x["start"]:x["end"]] == x["text"] for x in r["clauses"])
assert [x[0] for x in seen] == ["v1/responses", "alpha/decisions", "alpha/decisions"]
assert r["provider"]["clarity_response"]["metadata"] == metadata
assert json.loads(seen[0][1]["input"].split("DOCUMENT: ", 1)[1]) == text
assert set(seen[1][1]["questions"]["clause_0"]["criteria"]) == {"active", "passive", "unclear"}
assert set(seen[2][1]["questions"]["actor_0"]["criteria"]) == set(review.CLARITY)
assert [c["clarity"]["result"] for c in r["clauses"]] == [3, 2]
assert set(seen[2][1]["questions"]) == {"actor_0", "actor_1"}
assert seen[2][1]["state"] == {"document": text}
assert set(seen[1][1]["questions"]) == {"clause_0", "clause_1"}
request("/api/reviews/" + r["id"], {"index": 0, "correction": "unclear"})
r = request("/api/reviews/" + r["id"])
assert r["clauses"][0]["original"] == "active"
assert r["clauses"][0]["clarity"]["result"] == 3
assert r["clauses"][0]["correction"] == "unclear"
assert r["clauses"][0]["grade"]["result"] is None
assert r["clauses"][0]["original_grade"]["result"] == 3
for correction, expected in (("passive", -3), (None, 3)):
    updated = request("/api/reviews/" + r["id"], {"index": 0, "correction": correction})
    assert updated["clauses"][0]["grade"]["result"] == expected
    assert updated["clauses"][0]["original_grade"]["result"] == 3
def nullable_metadata(path, payload, key):
    response = fake_api(path, payload, key)
    if path == "v1/responses":
        response.update(id=None, model=None)
    return response

review.api = transport(nullable_metadata)
isolated = request("/api/assess", {"path": path, "reuse_evaluator": False})
assert isolated["provider"]["segmentation_model"] is None
assert isolated["provider"]["segmentation_response_id"] is None
assert [x["original"] for x in isolated["clauses"]] == ["active", "passive"]
assert [x[0] for x in seen[3:]] == ["v1/responses", "alpha/decisions", "alpha/decisions"]
# Older reviews have labels but no grade records. Reading one must not rewrite it.
legacy = review.DATA / (isolated["id"] + ".json")
for clause in isolated["clauses"]:
    del clause["grade"], clause["original_grade"], clause["clarity"]
del isolated["intent"]
legacy.write_text(json.dumps(isolated))
assert review.load(isolated["id"])["clauses"][1]["grade"]["result"] == -3
assert json.loads(legacy.read_text()) == isolated
assert "clarity" not in review.load(isolated["id"])["clauses"][0]

def incomplete_api(path, payload, key):
    response = fake_api(path, payload, key)
    if "actor_0" in payload.get("questions", {}):
        del response["answers"]["actor_1"]
    return response

review.api = transport(incomplete_api)
try:
    request("/api/assess", {"path": path})
except urllib.error.HTTPError as error:
    assert error.code == 400 and "actor clarity" in json.load(error)["error"]
else:
    raise AssertionError("Incomplete actor assessment accepted")
assert len(request("/api/reviews")) == 2
server.shutdown()
server.server_close()

# A reuse-enabled review owns its evaluator and its loaded program.
with tempfile.TemporaryDirectory(prefix="rbel-review-session-") as temp:
    program = Path(temp) / "counter.rbel.md"
    program.write_text("""```rbel code
(namespace nil)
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
