"""Recompute the regression decision from a completed pre-policy run on #213."""
import json
import math
from pathlib import Path
import shutil

from . import regressions as policy
from .accept import finish, load_run, regression_blockers
from .ci import validate_checks
from .common import digest, git, require
from .pairs import _summarize, workloads
from .suite import compare_suites, parse_suite


def replay_repeats(source, record, base_hash, required):
    saved = record["recheck"]["measurements"]
    require(saved.keys() == required.keys(), "Missing or unexpected repeat document")
    measurements = {}
    for index, doc in enumerate(sorted(required)):
        root = source / "repeat" / str(index)
        inputs = json.loads((root / "inputs.json").read_text())
        require(inputs == dict(base=base_hash, candidate=record["native_sha256"],
                               document=digest(Path(doc))), f"Different repeat inputs for {doc}")
        rows = [json.loads(line) for line in (root / "pairs.jsonl").read_text().splitlines()]
        names = workloads(Path(doc))
        require(len(rows) == 10 and required[doc] <= names == saved[doc].keys(),
                "Incomplete repeat evidence")
        for i, row in enumerate(rows):
            require(row["order"] == ("BA" if i % 2 else "AB"), "Incorrect pair order")
            for arm in ("A", "B"):
                require(row[arm].keys() == names and all(
                    type(x) in (float, int) and math.isfinite(x) and x > 0
                    for x in row[arm].values()), "Invalid repeat readings")
        result = {key: _summarize(rows, key, 1) for key in sorted(names)}
        for key, summary in result.items():
            # Legacy runners subtracted binary floats, which can differ at 500 ns.
            old = saved[doc][key]
            require(math.isclose(summary["saving_seconds"], old["saving_seconds"],
                                 rel_tol=1e-10, abs_tol=1e-15)
                    and {**summary, "saving_seconds": old["saving_seconds"]} == old,
                    f"Saved readings disagree with {key}")
        measurements[doc] = result
    return measurements


def reassess(source, baseline, out):
    """Preserve the original result. Never certify, time, or reuse another tree's CI."""
    require(not out.exists() and not out.resolve().is_relative_to(source.resolve()),
            "Use a fresh output directory outside the source run")
    original_hash = digest(source / "local.json")
    trial = load_run(source)
    base = json.loads((baseline / "baseline.json").read_text())
    require("policy" not in trial and trial["base"] == base["commit"] == policy.FROZEN
            and base["toolchain"] == trial["toolchain"]
            and git("rev-parse", policy.FROZEN + "^{tree}") == base["tree"]
            and digest(baseline / "native") == base["native_sha256"]
            and digest(baseline / "suite.txt") == base["suite_sha256"],
            "Expected legacy evidence on the pinned #213 baseline")
    require(git("rev-parse", trial["commit"] + "^{tree}") == trial["tree"],
            "Candidate tree mismatch")
    for name, key in (("native", "native"), ("tests", "tests"), ("candidate.wasm", "wasm"),
                      ("suite.txt", "suite")):
        require(digest(source / name) == trial[key + "_sha256"], f"Changed {name}")
    validate_checks(trial)
    primary_inputs = json.loads((source / "primary/inputs.json").read_text())
    require(primary_inputs == dict(base=base["native_sha256"], candidate=trial["native_sha256"],
                                   document=digest(Path(trial["document"]))),
            "Changed primary inputs")
    report = compare_suites(parse_suite((baseline / "suite.txt").read_text()),
                            parse_suite((source / "suite.txt").read_text()))
    require(report == trial["comparison"], "Original comparison mismatch")
    required, pending = policy.signals(report, trial["secondary"])
    repeats = replay_repeats(source, trial, base["native_sha256"], required)
    legacy = pending + [f"{path} / {key}" for path, rows in repeats.items()
                        for key, row in rows.items() if row["gain_pct"] < -10]
    require(legacy == trial["recheck"]["unresolved"]
            and trial["blockers"] == report["new_misses"] + legacy
            and trial["local_passed"] is (not trial["blockers"]), "Unexplained legacy decision")
    trial.update(policy=policy.POLICY, frozen_commit=policy.FROZEN,
                 original_local_sha256=original_hash, original_blockers=trial["blockers"],
                 recheck=policy.assess(repeats, pending))
    blockers = regression_blockers(trial)
    require(digest(source / "local.json") == original_hash, "Source changed during replay")
    if not blockers:
        policy.validate_decision(trial)
    out.mkdir(parents=True)
    shutil.copyfile(source / "suite.txt", out / "suite.txt")
    return finish(out, trial, blockers)
