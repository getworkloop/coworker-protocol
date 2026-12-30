"""Aggregate successful trials. Reader rate is per service second."""
import csv
import pathlib
import statistics

print("| n | phase | ops/s | median ms | p95 ms | blocks read / written | bytes read / written |")
print("|--:|:--|--:|--:|--:|--:|--:|")
for path in sorted(pathlib.Path("raw").glob("*.csv"), key=lambda p: int(p.stem)):
    with path.open() as f:
        rows = list(csv.DictReader(f))
    for name in dict.fromkeys(r["phase"] for r in rows):
        samples = [r for r in rows if r["phase"] == name]
        ops = sum(int(r["ops"]) for r in samples)
        ns = sum(int(r["ns"]) for r in samples)
        def mean(field):
            return sum(int(r[field]) for r in samples) / ops

        times = sorted(int(r["ns"]) / int(r["ops"]) / 1e6 for r in samples)
        if len(samples) > 1:
            assert len(samples) == 24
            latency = f"{statistics.median(times):.6f} | {times[22]:.6f}"
        else:
            assert int(path.stem) == ops
            latency = "— | —"
        print(f"| {path.stem} | {name} | {1e9*ops/ns:,.1f} | {latency} | "
              f"{mean('reads'):.2f} / {mean('writes'):.2f} | "
              f"{mean('bytes_in'):.1f} / {mean('bytes_out'):.1f} |")
