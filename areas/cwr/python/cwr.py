"""Experimental Python embedding of CWR model adapters on the RBel VM."""
import importlib.util
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

class CwrRuntime:
    """Run an RBel workflow with CWR adapters and host-provided HTTP."""
    def __init__(self, wasm, http, *, reuse_evaluator=False):
        spec = importlib.util.spec_from_file_location("rbel_host", ROOT / "areas/rbel/python-integration/rbel_host.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.host = module.RbelHost(wasm, {"http": http}, reuse_evaluator=reuse_evaluator)
        self.reuse_evaluator = reuse_evaluator
        self.loaded_text_program = None

    @staticmethod
    def _documents(program):
        sources = [ROOT / "areas/cwr/adapters/openresponses.rbel.md",
                   ROOT / "areas/cwr/adapters/openrouter-decisions.rbel.md", Path(program)]
        return [(str(path), path.read_text(encoding="utf-8")) for path in dict.fromkeys(sources)]

    @contextmanager
    def _arguments(self, args):
        """Keep argument data out of RBel source and release it after this call."""
        if not args:
            yield ""
            return
        self.host.capabilities["cwr/argument"] = args.__getitem__
        try:
            yield "".join(f' (rbel/capability "cwr/argument" {i})' for i in range(len(args)))
        finally:
            del self.host.capabilities["cwr/argument"]

    def run(self, program, function, *args):
        with self._arguments(args) as arguments:
            return self.host.eval_documents(
                self._documents(program), "(" + function + arguments + ")",
            )

    def run_text(self, program, function, text, *args):
        """Run a workflow with text as its first argument."""
        program = Path(program).resolve()
        with self._arguments(args) as arguments:
            receiver = "(function (text) (" + function + " text" + arguments + "))"
            if self.reuse_evaluator and self.loaded_text_program == program:
                return self.host.eval_text(receiver, text)
            result = self.host.eval_documents_text(self._documents(program), receiver, text)
            if self.reuse_evaluator:
                self.loaded_text_program = program
            return result

    def responses(self, endpoint, model, input):
        return self.run_adapter("cwr/adapters/openresponses/create", endpoint, model, input)

    def decisions(self, endpoint, request):
        return self.run_adapter("cwr/adapters/openrouter/request--decisions", endpoint, request)

    def run_adapter(self, function, *args):
        return self.run(ROOT / "areas/cwr/adapters/openresponses.rbel.md", function, *args)
