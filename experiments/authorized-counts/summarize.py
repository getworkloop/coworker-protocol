"""Validate phase order and counters. Keep interrupted controls explicitly labeled."""
import csv
from pathlib import Path
import sys

directory = Path(sys.argv[1])
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(("size", "arm", "phase", "seconds", "reads", "writes", "bytes_in", "bytes_out",
                 "blocks", "peak_bytes", "candidates", "predicates", "evaluations", "writer_bits",
                 "child_reads", "postings", "membership", "summaries"))
for size in (list(map(int, sys.argv[2:])) or [3, 1000, 10000]):
    paired = directory / f"{size}-paired.csv"
    arms = ["aggregate", "ivm"]
    if size == 3 and not paired.exists():
        arms.append("scan")
    for arm in arms:
        path = paired if paired.exists() else directory / f"{size}-{arm}.csv"
        resumed = directory / f"{size}-ivm-resumed.csv"
        retry = arm == "ivm" and resumed.exists()
        if retry:
            path = resumed
        with path.open() as stream:
            rows = list(csv.reader(stream))[1:]
        if path == paired:
            starts = [i for i, row in enumerate(rows) if row[0].startswith("worker-init:")]
            assert len(starts) == 2, path
            rows = rows[:starts[1]] if arm == "aggregate" else rows[starts[1]:]
        phases = [row[0].split(':')[0] for row in rows]
        first = phases.index("worker-init")
        phases = phases[first:]
        expected_phases = ["worker-init", "attach", f"subscribe-{size}", f"complete-{size-1}",
                           f"complete-{size-2}", "permission-setup", "hide", "restore", "verified"]
        if retry and phases != expected_phases:
            print(f"Interrupted {path} after {phases[-1]}", file=sys.stderr)
            assert phases == expected_phases[:len(phases)], path
        else:
            assert phases == expected_phases, path
        for index, (label, seconds, *stats) in enumerate(rows):
            phase, *work = label.split(':')
            counts = list(map(int, work))
            if index >= first:
                assert len(counts) == 8, label
            if phase.startswith('subscribe-'):
                expected = ([0] * 7 + [2] if arm == 'aggregate'
                            else [size, size, 1, 0, size * 2, 0, 0, 0])
                assert counts == expected, label
            if phase.startswith('complete-'):
                expected = {'aggregate': [0, 4, 0, 6], 'ivm': [1, 1, 1, 0],
                            'scan': [size, size, 1, 0]}
                assert counts[:4] == expected[arm], label
            if phase in ('hide', 'restore') and arm == 'aggregate':
                assert counts[:4] == [0, 3, 0, 6], label
            group = "setup" if path == paired and index < first else arm
            if retry:
                group = "ivm-resumed"
            writer.writerow((size, group, phase, seconds, *stats, *(counts or [''] * 8)))
