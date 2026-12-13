"""Serial comparisons of checked RBel documents. Times are seconds, gains positive."""

from contextlib import contextmanager
from fractions import Fraction
import json
import math
import os
from pathlib import Path
import shutil
from statistics import median
import subprocess

from .common import digest, require, save


def workloads(document: Path) -> set[str]:
    """Require named examples, including cases outside the chosen primaries."""
    ids = set()
    for line in document.read_text(encoding="utf-8").splitlines():
        words = line.split()
        if words[:1] != ["```rbel"] or "example" not in words or "pending" in words:
            continue
        names = [word[3:] for word in words if word.startswith("id=")]
        if len(names) != 1 or not names[0] or names[0] in ids:
            raise ValueError(f"Missing or duplicate example ID in {line!r}")
        ids.add(names[0])
    if not ids:
        raise ValueError(f"No named benchmark examples in {document}")
    return ids


def _measure(executable, document, cwd, expected, err):
    output = subprocess.check_output([executable, "--benchmark", document], cwd=cwd,
                                     stderr=err, text=True, timeout=1800)
    readings = {}
    for line in output.splitlines():
        fields = line.split()
        if len(fields) != 2:
            raise ValueError(f"Invalid benchmark output: {line!r}")
        name, raw = fields
        seconds = float(raw)
        if name in readings or not math.isfinite(seconds) or seconds <= 0:
            raise ValueError(f"Duplicate or invalid benchmark result: {line!r}")
        readings[name] = seconds
    if readings.keys() != expected:
        raise ValueError(f"Unexpected or missing workloads: {sorted(expected ^ readings.keys())}")
    return readings


def read_pairs(path, names, count):
    """Replay complete alternating pairs. Both arms report seconds per operation."""
    rows = [json.loads(line) for line in path.read_text().splitlines()]
    require(len(rows) == count, f"Expected {count} pairs in {path}")
    for i, row in enumerate(rows):
        require(isinstance(row, dict) and row.get("order") == ("BA" if i % 2 else "AB"),
                f"Incorrect pair order in {path} at pair {i + 1}")
        for arm in ("A", "B"):
            values = row.get(arm)
            require(isinstance(values, dict) and values.keys() == names and all(
                type(x) in (float, int) and math.isfinite(x) and x > 0 for x in values.values()),
                f"Invalid readings in {path} at pair {i + 1} arm {arm}")
    return rows


def _summarize(rows, name, size):
    def grouped(values):
        return [median(values[i:i + size]) for i in range(0, len(values), size)]

    def stats(times):
        return {"min": min(times), "median": median(times), "max": max(times)}

    a = [row["A"][name] for row in rows]
    b = [row["B"][name] for row in rows]
    # Use the reported decimals for ratios. Floating-point noise at exactly
    # 1% variation must not turn a 2.00% floor into 2.01%.
    gains = grouped([100 * (1 - Fraction(str(y)) / Fraction(str(x))) for x, y in zip(a, b)])
    # Subtract before converting to float so exactly 500 ns remains inclusive.
    savings = grouped([Fraction(str(x)) - Fraction(str(y)) for x, y in zip(a, b)])
    return {
        "baseline": stats(a), "candidate": stats(b),
        "gain_pct": float(median(gains)), "saving_seconds": float(median(savings)),
        "variation_pct": float(median(map(abs, gains))),
        "groups": len(gains), "group_size": size,
        "wins": sum(g > 0 for g in gains), "losses": sum(g < 0 for g in gains),
        "ties": gains.count(0),
    }


@contextmanager
def _copy(source, slot):
    # Each assignment gets a fresh inode at the same path, even on macOS.
    slot.parent.mkdir(mode=0o700)
    try:
        shutil.copyfile(source, slot)
        slot.chmod(0o700)
        yield
    finally:
        slot.unlink(missing_ok=True)
        slot.parent.rmdir()


class _Trial:
    def __init__(self, base, candidate, document, out):
        self.cwd = Path.cwd()
        self.document = document.resolve(strict=True)
        self.names = workloads(self.document)
        self.base = base.resolve(strict=True)
        self.candidate = candidate.resolve(strict=True)
        for binary in (self.base, self.candidate):
            if not binary.is_file() or not os.access(binary, os.X_OK):
                raise ValueError(f"Expected executable file: {binary}")
        self.inputs = (self.base, self.candidate, self.document)
        self.hashes = tuple(map(digest, self.inputs))
        self.out = out.resolve()
        self.out.mkdir(mode=0o700, parents=True, exist_ok=True)
        if any(self.out.iterdir()):
            raise FileExistsError(f"Output directory is not empty: {self.out}")
        self.slots = [self.out / name / "native" for name in ("slot-a", "slot-b")]
        save(self.out / "inputs.json", dict(zip(("base", "candidate", "document"), self.hashes)))

    def sample(self, label, count, group_size, *, noise=False, reverse=False):
        if any(type(v) is not int or v < 1 for v in (count, group_size)):
            raise ValueError("Group count and size must be positive integers")
        slots = self.slots[::-1] if reverse else self.slots
        other = self.base if noise else self.candidate
        expected = (self.hashes[0], self.hashes[0 if noise else 1])

        def verify():
            require(tuple(map(digest, self.inputs)) == self.hashes, f"Input changed during {label}")
            require(not slots[0].samefile(slots[1]) and tuple(map(digest, slots)) == expected,
                    f"Executable copies invalid during {label}")

        ports = dict(zip("AB", slots))
        rows = []
        with (_copy(self.base, slots[0]), _copy(other, slots[1]),
              (self.out / f"{label}.jsonl").open("x", encoding="utf-8") as stream,
              (self.out / f"{label}.err").open("x") as err):
            verify()
            for index in range(count * group_size):
                order = "BA" if index % 2 else "AB"
                row = {"order": order}
                for arm in order:
                    row[arm] = _measure(ports[arm], self.document, self.cwd, self.names, err)
                print(json.dumps(row, allow_nan=False), file=stream, flush=True)
                rows.append(row)
            verify()
        return {name: _summarize(rows, name, group_size) for name in sorted(self.names)}


def measure_pairs(base: Path, candidate: Path, document: Path, out: Path,
                  count: int = 5, group_size: int = 1, *, reverse: bool = False) -> dict:
    """Collect count independent groups for secondary checks or regression rechecks."""
    trial = _Trial(base, candidate, document, out)
    summary = trial.sample("pairs", count, group_size, reverse=reverse)
    save(trial.out / "summary.json", summary)
    return summary


def run_pairs(base: Path, candidate: Path, document: Path, primaries: list[str],
              out: Path, group_size: int = 3) -> dict:
    """Calibrate, screen and confirm all primaries. Invalid evidence raises."""
    if not isinstance(primaries, list) or not primaries or len(set(primaries)) != len(primaries):
        raise ValueError("Supply one or more distinct primary IDs")
    trial = _Trial(base, candidate, document, out)
    if not set(primaries) <= trial.names:
        raise ValueError(f"Unknown primaries: {sorted(set(primaries) - trial.names)}")
    noise = trial.sample("noise", 5, group_size, noise=True)
    thresholds = {
        name: max(2.0, math.ceil(200 * Fraction(str(noise[name]["variation_pct"]))) / 100)
        for name in primaries
    }
    save(trial.out / "thresholds.json", thresholds)

    def passes(summary, wins):
        return all(summary[name]["wins"] >= wins and summary[name]["gain_pct"] >= floor
                   for name, floor in thresholds.items())

    screening = trial.sample("screen", 5, group_size)
    confirmation = {}
    if passes(screening, 4):
        confirmation = trial.sample("confirm", 10, group_size, reverse=True)
    result = {
        "passed": bool(confirmation) and passes(confirmation, 8),
        "thresholds": thresholds, "noise": noise,
        "screening": screening, "confirmation": confirmation,
    }
    save(trial.out / "summary.json", result)
    return result
