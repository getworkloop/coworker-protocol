"""One decision rule for fresh runs, immutable replays and certification."""
from collections import defaultdict
from decimal import Decimal
import math
from pathlib import Path

from .common import FOCUS, require
from .pairs import workloads
from .suite import benchmark_documents

POLICY = "material-v1"
FROZEN = "31fdaf4391196f55c854ac314e8bf0b8275a8462"


def number(value):
    require(type(value) in (int, float) and math.isfinite(value), "Invalid timing delta")
    return Decimal(str(value))


def signals(report, paired):
    """A relative signal triggers investigation even below the absolute floor."""
    sources = benchmark_documents()
    by_doc = defaultdict(set)
    pending = []
    for key in report["regressions"]:
        if key in sources:
            by_doc[sources[key]].add(key)
        else:
            pending.append(key)
    for path, samples in paired.items():
        for key, row in samples.items():
            if number(row["gain_pct"]) < -10:
                by_doc[path].add(key)
    return by_doc, pending


def assess(measurements, pending=()):
    """Inspect every sibling, including results absent from the initial flags."""
    blocked = list(pending)
    findings = []
    for path, samples in sorted(measurements.items()):
        for key, row in sorted(samples.items()):
            slowdown = -number(row["gain_pct"])
            if slowdown <= 10:
                continue
            added = -number(row["saving_seconds"]) * 1_000_000_000
            material = added >= 500
            if material:
                blocked.append(f"{path} / {key}")
            findings.append(dict(document=path, key=key, slowdown_pct=float(slowdown),
                                 added_ns=float(added), material=material))
    return {"measurements": measurements, "findings": findings, "unresolved": blocked}


def cumulative_pairs(anchor, paired):
    """Screen the focused cases against the same fixed baseline as the suite."""
    result = {}
    for doc, previous in anchor.items():
        require(doc in paired and previous.keys() == paired[doc].keys(),
                f"Unmatched frozen focus cases in {doc}")
        result[doc] = {}
        for key, old in previous.items():
            before = number(old["median"])
            after = number(paired[doc][key]["candidate"]["median"])
            require(before > 0 and after > 0, f"Invalid focused median for {key}")
            result[doc][key] = {"gain_pct": float(100 * (1 - after / before))}
    return result


def comparisons(local):
    yield "Current main", local["comparison"], local["secondary"], local["recheck"]
    if local["base"] != FROZEN:
        frozen = local["cumulative"]
        yield "Frozen #213", frozen["comparison"], frozen["focused"], frozen["recheck"]


def validate_decision(local):
    """Reconstruct required repeats and dispositions instead of trusting a pass flag."""
    require(local["policy"] == POLICY and local["frozen_commit"] == FROZEN,
            "Unexpected regression policy or baseline")
    if local["base"] != FROZEN:
        fixed = local["cumulative"]
        require(fixed["comparison"]["changes_pct"].keys() == local["comparison"]["changes_pct"].keys()
                and all(fixed["focused"][str(doc)].keys() == workloads(doc) for doc in FOCUS),
                "Incomplete frozen comparison")
    for label, report, paired, repeat in comparisons(local):
        changes = report["changes_pct"]
        require(report["regressions"] == sorted(k for k, v in changes.items() if number(v) > 10),
                f"Inconsistent {label} suite regression flags")
        required, pending = signals(report, paired)
        readings = repeat["measurements"]
        require(readings.keys() == required.keys(), f"Incomplete {label} repeats")
        for path, keys in required.items():
            rows = readings[path]
            require(keys <= rows.keys() == workloads(Path(path)), f"Invalid repeat coverage in {path}")
            for row in rows.values():
                require(row["groups"] == 10 and row["group_size"] == 1,
                        f"Invalid repeat sample count in {path}")
                number(row["saving_seconds"])
        decision = assess(readings, pending)
        require(not report["new_misses"] and not decision["unresolved"] and repeat == decision,
                f"Blocked or inconsistent {label} regression decision")


def needs_review(local):
    return "policy" in local and any(check["findings"] for *_, check in comparisons(local))
