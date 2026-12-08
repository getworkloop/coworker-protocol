"""Experimental Python embedding of CWR model adapters on the RBel VM."""
import importlib.util
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

class CwrRuntime:
    """Run an RBel workflow with CWR adapters and host-provided HTTP."""
    def __init__(self, wasm, http):
        spec = importlib.util.spec_from_file_location("rbel_host", ROOT / "areas/rbel/python-integration/rbel_host.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.host = module.RbelHost(wasm, {"http": http})

    def run(self, program, function, *args):
        sources = [ROOT / "areas/cwr/adapters/openresponses.rbel.md",
                   ROOT / "areas/cwr/adapters/openrouter-decisions.rbel.md", Path(program)]
        documents = [(str(path), path.read_text(encoding="utf-8"))
                     for path in dict.fromkeys(sources)]
        arguments = " ".join("(json/decode " + json.dumps(json.dumps(arg, ensure_ascii=False), ensure_ascii=False) + ")" for arg in args)
        return self.host.eval_documents(documents, "(" + function + " " + arguments + ")")

    def responses(self, endpoint, model, input):
        return self.run_adapter("cwr/adapters/openresponses/create", endpoint, model, input)

    def decisions(self, endpoint, request):
        return self.run_adapter("cwr/adapters/openrouter/decisions", endpoint, request)

    def run_adapter(self, function, *args):
        return self.run(ROOT / "areas/cwr/adapters/openresponses.rbel.md", function, *args)
