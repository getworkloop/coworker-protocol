"""Experimental Python host for the RBel WASI capability bridge."""
import json
import struct
from pathlib import Path
import wasmtime

def _text_arguments(frame):
    """Read the Wasm host's length-prefixed UTF-8 argument list."""
    offset = 1
    while offset < len(frame) - 1:
        if frame[offset:offset + 1] != b"s":
            raise ValueError("expected a text argument")
        size, = struct.unpack_from("<I", frame, offset + 1)
        offset += 5
        end = offset + size
        if end >= len(frame):
            raise ValueError("truncated text argument")
        yield frame[offset:end].decode()
        offset = end
    if frame[offset:] != b")":
        raise ValueError("invalid text frame")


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
                frame = bytes(memory.read(caller, req_ptr, req_ptr + req_len))
                if name not in self.capabilities:
                    raise ValueError("missing host capability: " + name)
                if frame.startswith(b"("):
                    result = self.capabilities[name](list(_text_arguments(frame)))
                    response = b"s" + result.encode()
                else:
                    scalar = frame.startswith(b"s")
                    argument = frame[1:].decode() if scalar else json.loads(frame)
                    result = self.capabilities[name](argument)
                    if scalar and isinstance(result, str):
                        response = b"s" + result.encode()
                    elif scalar and result is None:
                        response = b""
                    else:
                        response = json.dumps(result, ensure_ascii=False).encode()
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
        self.run_documents_texts = exports.get("rbel_eval_documents_texts")
        for option in ("rbel_enable_text_calls", "rbel_enable_text_results"):
            enable = exports.get(option)
            if enable is not None:
                enable(self.store)
        if reuse_evaluator:
            enable_reuse = exports.get("rbel_enable_reuse")
            if enable_reuse is None:
                raise ValueError("RBel Wasm module does not support evaluator reuse")
            enable_reuse(self.store)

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

    def eval_documents_texts(self, documents, receiver, *texts):
        """Load documents and call the receiver with zero or more UTF-8 fields."""
        if self.run_documents_texts is None:
            raise ValueError("Rebuild RBel Wasm for multiple document arguments")
        if not all(isinstance(value, str) for value in texts):
            raise TypeError("RBel document arguments must be strings")
        data = self._document_frame(documents) + self._field(receiver)
        return self._invoke(self.run_documents_texts, data + b"".join(map(self._field, texts)))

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
            if result.startswith("s"):
                return result[1:]
            return json.loads(result)
        finally:
            self.free(self.store, source, size)
