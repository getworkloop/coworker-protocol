"""Compare expression and UTF-8 data input with fresh and reused evaluators."""
from pathlib import Path
from statistics import median
from time import perf_counter_ns
import os

from rbel_host import RbelHost


def main():
    directory = Path(__file__).resolve().parent
    fixture = directory / "host-text-review.md"
    if not fixture.is_file():
        fixture = directory.parent / "benchmark-fixtures/host-text-review.md"
    text_bytes = fixture.read_bytes()
    text = text_bytes.decode("utf-8")
    bundled_wasm = directory / "rbel-python-bridge.wasm"
    default_wasm = bundled_wasm if bundled_wasm.is_file() else Path.home() / ".cache/rbel/rbel-python-bridge.wasm"
    wasm = Path(os.environ.get("RBEL_WASM", str(default_wasm)))
    receiver = "(fn (text) text)"
    literal = '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'
    expression = f"({receiver} (quote {literal}))"

    expression_fresh = RbelHost(wasm, {})
    expression_reused = RbelHost(wasm, {}, reuse_evaluator=True)
    utf8_fresh = RbelHost(wasm, {})
    utf8_reused = RbelHost(wasm, {}, reuse_evaluator=True)
    modes = {
        "expression_fresh": lambda: expression_fresh.eval(expression),
        "expression_reused": lambda: expression_reused.eval(expression),
        "utf8_fresh": lambda: utf8_fresh.eval_text(receiver, text),
        "utf8_reused": lambda: utf8_reused.eval_text(receiver, text),
    }

    for call in modes.values():
        if call() != text:
            raise ValueError("benchmark warm-up returned different text")

    names = tuple(modes)
    samples = {name: [] for name in names}
    print(f"# Fixture size: {len(text_bytes)} UTF-8 bytes")
    print("sample\tmode\tseconds")
    for sample in range(16):
        offset = sample % len(names)
        order = names[offset:] + names[:offset]
        if (sample // len(names)) % 2:
            order = order[::-1]
        for name in order:
            began = perf_counter_ns()
            result = modes[name]()
            seconds = (perf_counter_ns() - began) / 1e9
            if result != text:
                raise ValueError(f"{name} returned different text")
            samples[name].append(seconds)
            print(f"{sample + 1}\t{name}\t{seconds:.9f}")
    for name, values in samples.items():
        print(f"# {name}: {median(values) * 1e3:.3f} ms "
              f"({min(values) * 1e3:.3f}–{max(values) * 1e3:.3f})")


if __name__ == "__main__":
    main()
