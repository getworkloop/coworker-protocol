"""Run with the review venv after building the Wasm bridge."""
import json
import os
import tempfile
import threading
import urllib.request
from pathlib import Path

import review
import importlib.util
spec = importlib.util.spec_from_file_location("rbel_host", review.ROOT / "areas/rbel/python-integration/rbel_host.py")
rbel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rbel)
RbelHost = rbel.RbelHost

path = "projects/writing-graders/writing-graders.strategic.intent.md"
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
request("/api/reviews/" + r["id"], {"index": 0, "correction": "unclear"})
r = request("/api/reviews/" + r["id"])
assert r["clauses"][0]["original"] == "active"
assert r["clauses"][0]["correction"] == "unclear"
server.shutdown()

wasm = Path(os.environ.get("VOICE_RBEL_WASM", str(Path.home() / ".cache/rbel/rbel-python-bridge.wasm")))
calls = []
def fail(request):
    calls.append(request)
    raise ValueError("offline")
host = RbelHost(wasm, {"echo": lambda value: value, "fail": fail})
assert host.eval('(rbel/capability "echo" (json/decode "null"))') is None
message = "A newline:\nA unicode rocket: 🚀"
encoded = json.dumps(json.dumps(message, ensure_ascii=False), ensure_ascii=False)
assert host.eval('(rbel/capability "echo" (json/decode ' + encoded + '))') == message
for name, expected in [("missing", "missing host capability"), ("fail", "offline")]:
    try:
        host.eval('(rbel/capability "' + name + '" (json/decode "null"))')
    except ValueError as error:
        assert expected in str(error), str(error)
    else:
        raise AssertionError(name + " unexpectedly succeeded")
assert calls == [None], calls
# Use the actual RBel loader: unnamed/type=code blocks, pending code, and
# RBel-looking fences inside a longer non-RBel block follow document semantics.
first = """````text
```rbel code
(err 'inside-text)
```
````
```rbel type=code
(def doc/base () 40)
```
```rbel code pending
(err 'pending)
```
"""
second = """```rbel code
(def doc/answer () (+ (doc/base) 2))
```
"""
assert host.eval_documents([("first.rbel.md", first), ("second.rbel.md", second)],
                           "(doc/answer)") == 42
try:
    host.eval_documents([("broken.rbel.md", "```rbel code\n(def doc/a () 1)")], "1")
except ValueError as error:
    assert "broken.rbel.md" in str(error) and "unclosed" in str(error)
else:
    raise AssertionError("unclosed RBel document unexpectedly succeeded")

# The Python CWR entry point exposes both provider operations over one I/O binding.
spec = importlib.util.spec_from_file_location("cwr", review.ROOT / "areas/cwr/python/cwr.py")
cwr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cwr)
requests = []
runtime = cwr.CwrRuntime(wasm, lambda request: (requests.append(request) or {"ok": True}))
assert runtime.responses("https://example.test/responses", "test-model", "hello") == {"ok": True}
assert runtime.decisions({"model": "jev", "questions": {}}) == {"ok": True}
assert requests[0]["body"] == {"model": "test-model", "input": "hello"}
assert requests[1]["endpoint"] == "https://openrouter.ai/api/alpha/decisions"
assert requests[1]["body"]["model"] == "jev"
print("REVIEW_RBEL_TESTS_OK")
