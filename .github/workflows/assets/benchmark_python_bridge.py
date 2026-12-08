"""Measure whole-text round trips through the packaged Python/WASI bridge."""
from pathlib import Path
from time import perf_counter_ns

from rbel_host import RbelHost


directory = Path(__file__).resolve().parent
text = (directory / "host-text-review.md").read_bytes().decode("utf-8")
literal = '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'

start = perf_counter_ns()
host = RbelHost(directory / "rbel-python-bridge.wasm", {})
startup = perf_counter_ns() - start

if host.eval(literal) != text:
    raise RuntimeError("Python bridge warm-up returned different text")

print("metric\tsample\tseconds")
print(f"wasmtime_compile_and_instantiate\t1\t{startup / 1e9:.9f}")
for sample in range(1, 6):
    start = perf_counter_ns()
    result = host.eval(literal)
    elapsed = perf_counter_ns() - start
    if result != text:
        raise RuntimeError(f"Python bridge sample {sample} returned different text")
    print(f"whole_text_round_trip\t{sample}\t{elapsed / 1e9:.9f}")
