"""Check assessment validation and source spans through the RBel Wasm host."""
import importlib.util
import json
import os
from pathlib import Path
import review
spec = importlib.util.spec_from_file_location("rbel_host", review.ROOT / "areas/rbel/python-integration/rbel_host.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
wasm = Path(os.environ.get("VOICE_RBEL_WASM", str(Path.home() / ".cache/rbel/rbel-python-bridge.wasm")))
host = module.RbelHost(wasm, {})
source = review.HERE / "writing-grader.rbel.md"
documents = [(str(source), source.read_text(encoding="utf-8"))]
def bel(value):
    return "(json/decode " + json.dumps(json.dumps(value, ensure_ascii=False), ensure_ascii=False) + ")"
def evaluate(expression):
    return host.eval_documents(documents, expression)
def expect_error(expression, tag):
    try:
        evaluate(expression)
    except ValueError as error:
        assert tag in str(error), str(error)
    else:
        raise AssertionError("expected " + tag)
doc = chr(0x1f680) + " A. A."
clauses = ["A.", "A."]
answers = {"clause_0": {"type": "choice", "choice": "active"},
           "clause_1": {"type": "choice", "choice": "passive"}}
def review_expression(text, clauses, answers):
    return "(cons 'array (voice/review-clauses (cdr " + bel(clauses) + ") " + bel(answers) + " " + bel(text) + " 0 0))"
actual = evaluate(review_expression(doc, clauses, answers))
assert actual == [
    {"text": "A.", "start": 2, "end": 4, "original": "active", "correction": None},
    {"text": "A.", "start": 5, "end": 7, "original": "passive", "correction": None},
]
expect_error(review_expression(doc, ["A.", "missing"], answers), "clause-not-in-source")
expect_error(review_expression(doc, clauses, {"clause_0": {"type": "choice", "choice": "bad"}}), "invalid-classification")
for invalid in [[], [""], [" \t\n\r"], [42], ["a"] * 201]:
    expect_error("(voice/validate-clauses (cdr " + bel(invalid) + ") 0)", "invalid-clauses")
print("ASSESSMENT_RBEL_TESTS_OK")
