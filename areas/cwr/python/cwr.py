"""Experimental Python embedding of CWR model adapters on the RBel VM."""
import importlib.util
import json
import math
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

def _decode_reply(text):
    def finite_number(token):
        value = float(token)
        if not math.isfinite(value):
            raise ValueError("Provider returned a nonfinite number")
        return value

    return json.loads(text, parse_float=finite_number, parse_constant=finite_number)


class CwrRuntime:
    """Run an RBel workflow with CWR adapters and host-provided HTTP."""
    def __init__(self, wasm, post_json, *, reuse_evaluator=False):
        """post_json(endpoint, body_text) returns the provider response as text."""
        spec = importlib.util.spec_from_file_location("rbel_host", ROOT / "areas/rbel/python-integration/rbel_host.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)

        def post(arguments):
            endpoint, payload = arguments
            return post_json(endpoint, payload)

        self.host = module.RbelHost(wasm, {"http": post}, reuse_evaluator=reuse_evaluator)
        self.reuse_evaluator = reuse_evaluator
        self.loaded_text_program = None

    @staticmethod
    def _documents(program):
        sources = [Path(__file__).with_name("http.rbel.md"),
                   ROOT / "areas/cwr/adapters/openresponses.rbel.md",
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

    def run_text(self, program, function, text, *args, result_schema=None):
        """Run a workflow with text as its first argument."""
        program = Path(program).resolve()
        with self._arguments(args) as arguments:
            call = "(" + function + " text" + arguments + ")"
            if result_schema:
                call = "(json/encode " + call + " " + result_schema + ")"
            receiver = "(function (text) " + call + ")"
            if self.reuse_evaluator and self.loaded_text_program == program:
                result = self.host.eval_text(receiver, text)
            else:
                result = self.host.eval_documents_text(self._documents(program), receiver, text)
                if self.reuse_evaluator:
                    self.loaded_text_program = program
            return json.loads(result) if result_schema else result

    def responses(self, endpoint, model, input):
        # Structured input is already a complete Python value. The RBel
        # prompt adapter has a string schema and cannot infer nested types.
        if not isinstance(input, str):
            body = json.dumps({"model": model, "input": input}, ensure_ascii=False, allow_nan=False)
            return _decode_reply(self.run_adapter("cwr/adapters/openresponses/post", endpoint, body))
        return _decode_reply(self.run_adapter("cwr/adapters/openresponses/create", endpoint, model, input))

    def decisions(self, endpoint, request):
        return _decode_reply(self.run_adapter("cwr/adapters/openrouter/request--decisions",
                                           endpoint, json.dumps(request, ensure_ascii=False, allow_nan=False)))

    def run_adapter(self, function, *args):
        return self.run(ROOT / "areas/cwr/adapters/openresponses.rbel.md", function, *args)
