"""Experimental Python host for the RBel WASI capability bridge."""
import json
import struct
from pathlib import Path
import wasmtime

class RbelHost:
    def __init__(self, wasm, capabilities):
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

    def eval(self, expression):
        return self._invoke(self.run, expression.encode())

    def eval_documents(self, documents, expression):
        def field(value):
            data = value.encode("utf-8")
            return struct.pack("<I", len(data)) + data
        data = struct.pack("<I", len(documents))
        for name, source in documents:
            data += field(str(name)) + field(source)
        return self._invoke(self.run_documents, data + field(expression))

    def _invoke(self, function, data):
        cap = 1048576
        source = self.alloc(self.store, len(data))
        output = self.alloc(self.store, cap)
        try:
            self.memory.write(self.store, data, source)
            n = function(self.store, source, len(data), output, cap)
            if n == -2147483648:
                raise ValueError("RBel input or result invalid or too large")
            result = bytes(self.memory.read(self.store, output, output + abs(n))).decode()
            if n < 0:
                raise ValueError(result)
            return json.loads(result)
        finally:
            self.free(self.store, source, len(data))
            self.free(self.store, output, cap)
