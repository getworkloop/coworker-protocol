"""Exercise the Python RBel and CWR embeddings using a built Wasm bridge."""
import importlib.util
import json
from unittest.mock import patch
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
assert host.eval('(rbel/capability "echo" (quote null))') is None
message = "A newline:\nA unicode rocket: 🚀"
assert host.eval_text('(function (value) (rbel/capability "echo" value))', message) == message
for name, expected in [("missing", "missing host capability"), ("fail", "offline")]:
    try:
        host.eval('(rbel/capability "' + name + '" (quote null))')
    except ValueError as error:
        assert expected in str(error), str(error)
    else:
        raise AssertionError(name + " unexpectedly succeeded")
assert calls == [None], calls

# Text supplied as data retains code-like content, Unicode and NUL bytes.
receiver = "(function (text) text)"
text = '\"); (err "never evaluate this")\n café 🚀\0\\'
# Exercise both Python input forms and a receiver that does real work.
assert host.eval_text(receiver, text) == text
assert host.eval_text(receiver, text.encode("utf-8")) == text
assert host.eval_text('(function (text) (rbel/capability "echo" text))', text) == text
assert host.eval_text("(function (text) (not text))", "") is True
try:
    host.eval_text(receiver, b"\xff")
except ValueError as error:
    assert "text argument is not UTF-8" in str(error), str(error)
else:
    raise AssertionError("invalid UTF-8 unexpectedly succeeded")
assert host.eval_text(receiver, text) == text

# Text stays UTF-8 in both directions, even when it looks like JSON.
with patch.object(json, "loads", side_effect=AssertionError("unexpected JSON read")), \
     patch.object(json, "dumps", side_effect=AssertionError("unexpected JSON write")):
    assert host.eval("nil") == ""
    assert host.eval_text('(fn (x) (rbel/capability "echo" x))', "\ufeff" + text) == "\ufeff" + text
    assert host.eval_documents([], '"null"') == "null"
    assert host.eval_documents_text([], receiver, "s") == "s"
    assert host.eval_documents_texts([], "(fn () \"zero\")") == "zero"
    assert host.eval_documents_texts([], receiver, "") == ""
    assert host.eval_documents_texts([], "(fn (a b c) (append a b c))", text, "", "終") == text + "終"

# A reused evaluator shares bindings across expression and data calls.
session = RbelHost(wasm, {}, reuse_evaluator=True)
define = "(do (define-function bridge/receive (text) (prepend text \\!)) t)"
assert session.eval(define) is True
assert session.eval_text("bridge/receive", "ok") == "!ok"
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
# A successful document call installs its state only in the reusable host.
counter = [("counter.rbel.md", """```rbel code
(namespace nil)
(set session/count 0)
(define-function session/next (text)
  (do (set session/count (+ session/count 1)) session/count))
```
""")]
assert session.eval_documents_texts(counter, "session/next", "café") == 1
assert session.eval_text("session/next", "second call") == 2
other = RbelHost(wasm, {}, reuse_evaluator=True)
assert other.eval_documents_text(counter, "session/next", "other session") == 1
for _ in range(2):
    assert host.eval_documents_text(counter, "session/next", "fresh") == 1

# A failed replacement leaves the previous document and counter available.
try:
    session.eval_documents_text(
        [("broken.rbel.md", "```rbel code\n(set session/count 99)")],
        receiver, "failed replacement",
    )
except ValueError as error:
    assert "unclosed" in str(error), str(error)
else:
    raise AssertionError("unclosed RBel document unexpectedly succeeded")
assert session.eval_text("session/next", "original evaluator") == 3

# A malformed final argument must fail before any document code runs.
calls_before = list(calls)
probe = [("probe.rbel.md", '```rbel code\n(rbel/capability "fail" "ran")\n```')]
session.capabilities["fail"] = fail
frame = session._document_frame(probe) + session._field(receiver) + session._field("ok")
for bad, expected in [(b"\x01", "truncated"), (session._field("x")[:-1] + b"\xff", "UTF-8")]:
    try:
        session._invoke(session.run_documents_texts, frame + bad)
    except ValueError as error:
        assert expected in str(error), str(error)
    else:
        raise AssertionError("malformed field was accepted")
assert calls == calls_before
assert session.eval_text("session/next", "still installed") == 4

# Use the actual RBel loader: unnamed/type=code blocks, pending code, and
# RBel-looking fences inside a longer non-RBel block follow document semantics.
first = """````text
```rbel code
(err 'inside-text)
```
````
```rbel type=code
(namespace nil)
(define-function doc/base () 40)
```
```rbel code pending
(err 'pending)
```
"""
second = """```rbel code
(namespace nil)
(define-function doc/answer () (+ (doc/base) 2))
```
"""
assert host.eval_documents([("first.rbel.md", first), ("second.rbel.md", second)],
                           "(doc/answer)") == 42
try:
    host.eval_documents([("broken.rbel.md", "```rbel code\n(define-function doc/a () 1)")], "1")
except ValueError as error:
    assert "broken.rbel.md" in str(error) and "unclosed" in str(error)
else:
    raise AssertionError("unclosed RBel document unexpectedly succeeded")

# The Python CWR entry point exposes both provider operations over one I/O binding.
spec = importlib.util.spec_from_file_location("cwr", ROOT / "areas/cwr/python/cwr.py")
cwr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cwr)
requests = []
def post_json(endpoint, body):
    requests.append({"endpoint": endpoint, "body": json.loads(body)})
    return '{"ok":true}'

runtime = cwr.CwrRuntime(wasm, post_json)
assert runtime.responses("https://example.test/responses", "test-model", "hello") == {"ok": True}
assert runtime.decisions("https://example.test/decisions", {"model": "jev", "questions": {}}) == {"ok": True}
assert requests[0]["body"] == {"model": "test-model", "input": "hello"}
assert requests[1]["endpoint"] == "https://example.test/decisions"
assert requests[1]["body"]["model"] == "jev"
assert requests[1]["body"]["questions"] == {}
structured = [{"role": "user", "content": [{"type": "input_text", "text": "café 🚀"}]}]
assert runtime.responses("https://example.test/responses", "test-model", structured) == {"ok": True}
assert requests[-1]["body"]["input"] == structured
prompt = 'a "quote" and a newline\n café 🚀\0'
assert runtime.responses("https://example.test/responses", "model", prompt) == {"ok": True}
assert requests[-1]["body"] == {"model": "model", "input": prompt}
assert set(runtime.host.capabilities) == {"http"}
try:
    runtime.run_adapter("missing/function", "unused")
except ValueError:
    assert set(runtime.host.capabilities) == {"http"}
else:
    raise AssertionError("missing function unexpectedly succeeded")
# An HTTP request crosses the bridge once, with no per-argument JSON callback.
with patch.object(json, "loads", side_effect=AssertionError("unexpected JSON read")), \
     patch.object(json, "dumps", side_effect=AssertionError("unexpected JSON write")):
    posted = []
    def capture(endpoint, body):
        posted.append((endpoint, body))
        return "received"

    direct = cwr.CwrRuntime(wasm, capture)
    assert direct.run_adapter("cwr/adapters/openresponses/create", "url", "m", "") == "received"
assert len(posted) == 1 and posted[0][0] == "url"
assert json.loads(posted[0][1]) == {"model": "m", "input": ""}
try:
    runtime.run_adapter("missing/function", 42)
except TypeError as error:
    assert "strings" in str(error)
else:
    raise AssertionError("non-text argument was coerced")

# Uninspected fields must reach the next reader without rounding or reformatting.
raw = '{ "score":1.00000000000000001, "small":1e-400 }'
def echo_body(endpoint, body):
    assert body == raw
    return body

passthrough = cwr.CwrRuntime(wasm, echo_body)
assert passthrough.run_adapter("cwr/adapters/openresponses/post", "https://example.test", raw) == raw
invalid = cwr.CwrRuntime(wasm, lambda endpoint, body: '{"score":' + token + '}')
for token in ("NaN", "Infinity", "-Infinity", "1e999"):
    for call, args in [(invalid.responses, ("model", "input")), (invalid.decisions, ({},))]:
        try:
            call("https://example.test", *args)
        except ValueError as error:
            assert "nonfinite" in str(error)
        else:
            raise AssertionError(f"accepted {token}")
print("EMBEDDING_TESTS_OK")
