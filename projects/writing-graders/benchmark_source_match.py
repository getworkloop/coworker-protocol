"""Reproduce the RBel source matcher cost without model calls."""
import importlib.util
import json
import os
from pathlib import Path
from time import perf_counter

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location(
    "rbel_host", ROOT / "areas/rbel/python-integration/rbel_host.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
wasm = Path(os.environ.get("RBEL_WASM", str(Path.home() / ".cache/rbel/rbel-python-bridge.wasm")))
host = module.RbelHost(wasm, {})
source = HERE / "source-match-repro.rbel.md"
documents = [(str(source), source.read_text(encoding="utf-8"))]

def search(document, expected):
    encoded = json.dumps(json.dumps(document, ensure_ascii=False), ensure_ascii=False)
    expression = '(voice/find-clause "target" (json/decode ' + encoded + ') 0)'
    start = perf_counter()
    actual = host.eval_documents(documents, expression)
    elapsed = perf_counter() - start
    if actual != expected:
        raise AssertionError(f"expected offset {expected}, got {actual}")
    print(f"gap={expected} offset={actual} seconds={elapsed:.3f}", flush=True)

search("target", 0)
search("x" * 1000 + "target", 1000)
