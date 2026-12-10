"""Experimental Python host for the RBel WASI capability bridge."""
import json
import struct
from pathlib import Path
import wasmtime

class RbelHost:
    def __init__(self, wasm, capabilities, *, reuse_evaluator=False):
        self.capabilities = dict(capabilities)
        self.engine = wasmtime.Engine()
        self.store = wasmtime.Store(self.engine)
        self.store.set_wasi(wasmtime.WasiConfig())
        linker = wasmtime.Linker(self.engine)
        linker.define_wasi()
        typ = wasmtime.FuncType([wasmtime.ValType.i32()] * 6, [wasmtime.ValType.i32()])
        def callback(caller, name_ptr, name_len, req_ptr, req_len, out_ptr, out_cap):
            memory = caller.get("memory")
            try:
                name = bytes(memory.read(caller, name_ptr, name_ptr + name_len)).decode()
                request = json.loads(bytes(memory.read(caller, req_ptr, req_ptr + req_len)))
                if name not in self.capabilities:
                    raise ValueError("missing host capability: " + name)
                response = json.dumps(self.capabilities[name](request), ensure_ascii=False).encode()
                failed = False
            except Exception as error:
                response = (str(error) or type(error).__name__).encode()
                failed = True
            if len(response) > out_cap:
                return -2147483648
            memory.write(caller, response, out_ptr)
            return -len(response) if failed else len(response)
        linker.define(self.store, "rbel_host", "call",
                      wasmtime.Func(self.store, typ, callback, access_caller=True))
        module = wasmtime.Module.from_file(self.engine, str(Path(wasm)))
        self.instance = linker.instantiate(self.store, module)
        exports = self.instance.exports(self.store)
        self.memory, self.alloc, self.free, self.run, self.run_documents = (exports[x] for x in
            ("memory", "rbel_alloc", "rbel_free", "rbel_eval", "rbel_eval_documents"))
        self.run_text = exports.get("rbel_eval_text")
        self.run_documents_text = exports.get("rbel_eval_documents_text")
        self._set_execution_mode = exports.get("rbel_set_execution_mode")
        self._get_execution_mode = exports.get("rbel_get_execution_mode")
        self._reuse_evaluator = reuse_evaluator
        if reuse_evaluator:
            enable_reuse = exports.get("rbel_enable_reuse")
            if enable_reuse is None:
                raise ValueError("RBel Wasm module does not support evaluator reuse")
            enable_reuse(self.store)

    def set_execution_mode(self, mode):
        """Select a policy on this host's reusable evaluator after initialization."""
        modes = {"auto": 0, "optimized": 1, "reference": 2}
        if mode not in modes:
            raise ValueError("execution mode must be auto, optimized, or reference")
        if not self._reuse_evaluator or self._set_execution_mode is None:
            raise ValueError("execution modes require evaluator reuse and a supporting Wasm module")
        if self._set_execution_mode(self.store, modes[mode]) != 0:
            raise ValueError("could not set RBel execution mode")

    def get_execution_mode(self):
        """Read the reusable evaluator policy, or None before it is created."""
        if not self._reuse_evaluator or self._get_execution_mode is None:
            raise ValueError("execution modes require evaluator reuse and a supporting Wasm module")
        return {0: "auto", 1: "optimized", 2: "reference"}.get(self._get_execution_mode(self.store))

    def eval(self, expression):
        return self._invoke(self.run, expression.encode())

    def eval_text(self, receiver, text):
        """Call a Bel receiver with Python text or UTF-8 bytes as its argument."""
        if self.run_text is None:
            raise ValueError("RBel Wasm module does not support UTF-8 text input")
        receiver_data = receiver.encode("utf-8")
        text_data = text.encode("utf-8") if isinstance(text, str) else text
        return self._invoke(self.run_text, receiver_data + text_data, len(receiver_data))

    def eval_documents(self, documents, expression):
        return self._invoke(
            self.run_documents, self._document_frame(documents) + self._field(expression),
        )

    def eval_documents_text(self, documents, receiver, text):
        """Load documents in a fresh evaluator, then pass text to a Bel receiver."""
        if self.run_documents_text is None:
            raise ValueError("RBel Wasm module does not support UTF-8 document input")
        text_data = text.encode("utf-8") if isinstance(text, str) else text
        data = self._document_frame(documents) + self._field(receiver) + text_data
        return self._invoke(self.run_documents_text, data)

    @staticmethod
    def _field(value):
        data = value.encode("utf-8")
        return struct.pack("<I", len(data)) + data

    def _document_frame(self, documents):
        data = struct.pack("<I", len(documents))
        for name, source in documents:
            data += self._field(str(name)) + self._field(source)
        return data

    def _invoke(self, function, data, *extra):
        cap = 1048576
        size = len(data) + cap
        source = self.alloc(self.store, size)
        output = source + len(data)
        try:
            self.memory.write(self.store, data, source)
            n = function(self.store, source, len(data), output, cap, *extra)
            if n == -2147483648:
                raise ValueError("RBel input or result invalid or too large")
            result = bytes(self.memory.read(self.store, output, output + abs(n))).decode()
            if n < 0:
                raise ValueError(result)
            return json.loads(result)
        finally:
            self.free(self.store, source, size)
