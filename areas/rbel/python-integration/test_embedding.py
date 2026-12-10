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

# Text supplied as data retains code-like content, Unicode and NUL bytes.
receiver = "(fn (text) text)"
text = '\"); (err "never evaluate this")\n café 🚀\0\\'
# Exercise both Python input forms and a receiver that does real work.
assert host.eval_text(receiver, text) == text
assert host.eval_text(receiver, text.encode("utf-8")) == text
assert host.eval_text('(fn (text) (rbel/capability "echo" text))', text) == text
assert host.eval_text("(fn (text) (no text))", "") is True
try:
    host.eval_text(receiver, b"\xff")
except ValueError as error:
    assert "text argument is not UTF-8" in str(error), str(error)
else:
    raise AssertionError("invalid UTF-8 unexpectedly succeeded")
assert host.eval_text(receiver, text) == text

# A reused evaluator shares bindings across expression and data calls.
session = RbelHost(wasm, {}, reuse_evaluator=True)
define = "(do (def bridge/receive (text) (join \\! text)) t)"
assert session.eval(define) is True
assert session.eval_text("bridge/receive", "ok") == "!ok"
session.set_execution_mode("reference")
assert session.get_execution_mode() == "reference"
assert session.eval_text("bridge/receive", "mode") == "!mode"
assert session.eval_documents_text([], "(fn (text) text)", "replacement") == "replacement"
assert session.get_execution_mode() == "reference"
try:
    session.set_execution_mode("invalid")
except ValueError:
    pass
else:
    raise AssertionError("invalid execution mode unexpectedly accepted")
assert session.get_execution_mode() == "reference"
session.set_execution_mode("auto")
assert session.get_execution_mode() == "auto"
assert session.eval(define) is True
assert session.eval_text("bridge/receive", "after") == "!after"
try:
    session.eval_documents([], '(bridge/receive "isolated")')
except ValueError as error:
    assert "bridge/receive" in str(error), str(error)
else:
    raise AssertionError("document evaluation unexpectedly shared a binding")
assert session.eval_text("bridge/receive", "again") == "!again"

# Fresh calls and other Wasm instances retain the original isolation.
assert host.eval(define) is True
for isolated in [host, RbelHost(wasm, {}, reuse_evaluator=True)]:
    try:
        isolated.eval_text("bridge/receive", "ok")
    except ValueError as error:
        assert "bridge/receive" in str(error), str(error)
    else:
        raise AssertionError("another evaluator unexpectedly shared a binding")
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
