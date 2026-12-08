"""Experimental Python embedding of CWR model adapters on the RBel VM."""
import importlib.util
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

def _code(path):
    return "\n".join(re.findall(r"```rbel code=[^\n]*\n(.*?)\n```", path.read_text(encoding="utf-8"), re.S))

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
        source = "\n".join(_code(path) for path in dict.fromkeys(sources))
        if not source.strip():
            raise ValueError("CWR program source is missing")
        arguments = " ".join("(json/decode " + json.dumps(json.dumps(arg, ensure_ascii=False), ensure_ascii=False) + ")" for arg in args)
        return self.host.eval("(do " + source + " (" + function + " " + arguments + "))")

    def responses(self, endpoint, model, input):
        return self.run_adapter("cwr/adapters/openresponses/create", endpoint, model, input)

    def decisions(self, request):
        return self.run_adapter("cwr/adapters/openrouter/decisions", request)

    def run_adapter(self, function, *args):
        return self.run(ROOT / "areas/cwr/adapters/openresponses.rbel.md", function, *args)
