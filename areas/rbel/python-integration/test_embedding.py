"""Exercise the Python RBel and CWR embeddings using a built Wasm bridge."""
import importlib.util
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("rbel_host", Path(__file__).with_name("rbel_host.py"))
rbel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rbel)
RbelHost = rbel.RbelHost

wasm = Path(os.environ.get("RBEL_WASM", str(Path.home() / ".cache/rbel/rbel-python-bridge.wasm")))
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
spec = importlib.util.spec_from_file_location("cwr", ROOT / "areas/cwr/python/cwr.py")
cwr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cwr)
requests = []
runtime = cwr.CwrRuntime(wasm, lambda request: (requests.append(request) or {"ok": True}))
assert runtime.responses("https://example.test/responses", "test-model", "hello") == {"ok": True}
assert runtime.decisions("https://example.test/decisions", {"model": "jev", "questions": {}}) == {"ok": True}
assert requests[0]["body"] == {"model": "test-model", "input": "hello"}
assert requests[1]["endpoint"] == "https://example.test/decisions"
assert requests[1]["body"]["model"] == "jev"
print("EMBEDDING_TESTS_OK")
