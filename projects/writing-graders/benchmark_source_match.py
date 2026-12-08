"""Measure the reviewer source matcher through a warm Python/Wasm bridge."""

import argparse
import importlib.util
from pathlib import Path
from statistics import median
from time import perf_counter_ns


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RECEIVER = '(fn (source) (voice/find-clause "target" source 0))'
CASES = [
    ("early", b"target" + b"x" * 1000, 0),
    ("late", b"x" * 1000 + b"target", 1000),
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wasm", type=Path)
    parser.add_argument("--matcher", type=Path, default=ROOT / "areas/rbel/benchmark-source-match.rbel.md")
    parser.add_argument("--samples", type=int, default=5)
    parser.add_argument("--gaps", type=int, nargs="+", metavar="CHARACTERS",
                        help="Measure late hits after these character counts")
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    if args.gaps is not None and (min(args.gaps) < 0 or len(set(args.gaps)) != len(args.gaps)):
        parser.error("--gaps must contain distinct nonnegative counts")
    workloads = CASES if args.gaps is None else [
        (f"late-{gap}", b"x" * gap + b"target", gap) for gap in args.gaps
    ]

    spec = importlib.util.spec_from_file_location(
        "rbel_host", ROOT / "areas/rbel/python-integration/rbel_host.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    host = module.RbelHost(args.wasm, {}, reuse_evaluator=True)
    documents = [(str(args.matcher), args.matcher.read_text(encoding="utf-8"))]
    host.eval_documents_text(documents, "(fn (ignored) nil)", b"")

    samples = {name: [] for name, _, _ in workloads}
    for sample in range(args.samples):
        cases = workloads if sample % 2 == 0 else reversed(workloads)
        for name, source, expected in cases:
            start = perf_counter_ns()
            actual = host.eval_text(RECEIVER, source)
            elapsed_ms = (perf_counter_ns() - start) / 1_000_000
            if actual != expected:
                raise AssertionError(f"{name}: expected {expected}, got {actual!r}")
            samples[name].append(elapsed_ms)
            print(f"{name}\t{elapsed_ms:.6f}", flush=True)

    for name, times in samples.items():
        print(f"{name}: {median(times):.3f} ms ({min(times):.3f}–{max(times):.3f} ms)")


if __name__ == "__main__":
    main()
