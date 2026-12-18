"""Refresh a clean merged baseline, reusing evidence only for a verified Git tree."""
import json
import math
import re
import shutil
import subprocess
import statistics
from pathlib import Path

from .pairs import workloads
from .suite import parse_suite
from .regressions import needs_review
from .ci import check_pr, validate_local
from .common import (BOOTSTRAP, FOCUS, build_native, check_power, checkout, digest,
                     git, prepare, require, run, save, toolchain)


def focus_path(root, doc):
    return root / (doc.name.replace(".rbel.md", ".txt") if doc in FOCUS else "primary.txt")


def focus_summary(ids, samples, path):
    """Validate each complete invocation before asking for the next one."""
    series = {key: [] for key in ids}
    for index, lines in enumerate(samples):
        for line in lines:
            key, value = line.split()
            elapsed = float(value)
            require(key in series and len(series[key]) == index and
                    math.isfinite(elapsed) and elapsed > 0, f"Invalid measurement {line}")
            series[key].append(elapsed)
        require(all(len(v) == index + 1 for v in series.values()), f"Incomplete sample in {path}")
    require(all(len(v) == 5 for v in series.values()), f"Expected five fresh samples in {path}")
    return {key: {"median": statistics.median(v), "min": min(v), "max": max(v)}
            for key, v in series.items()}


def read_focus(root, document):
    path = focus_path(root, document)
    ids = workloads(document)
    lines = path.read_text().splitlines()
    size = len(ids)
    return focus_summary(ids, (lines[i:i + size] for i in range(0, len(lines), size)), path)


def measure_focus(binary, document, out):
    ids = workloads(document)
    print("Five checked samples", document, flush=True)

    def samples(raw, err):
        for _ in range(5):
            text = subprocess.check_output([binary, "--benchmark", document], stderr=err, text=True, timeout=1800)
            raw.write(text)
            raw.flush()
            yield text.splitlines()

    with out.open("x") as raw, out.with_suffix(".err").open("x") as err:
        return focus_summary(ids, samples(raw, err), out)


def reuse_suite(verified, merged_tree, info):
    if verified is None:
        return None
    record = json.loads((verified / "verification.json").read_text())
    if record["tree"] != merged_tree or record["passed"] is not True or record["toolchain"] != info:
        return None
    commit = record["commit"]
    require(re.fullmatch("[0-9a-f]{40}", commit), "Expected a full verified commit ID")
    require(git("rev-parse", commit + "^{tree}") == merged_tree, "Invalid verified tree")
    local_path, ci_path = verified / "local.json", verified / "ci.json"
    require(digest(local_path) == record["local_sha256"] and digest(ci_path) == record["ci_sha256"],
            "Local or CI evidence changed after verification")
    local = validate_local(verified)
    require(all(record[k] == local[k] for k in ("base", "commit", "tree", "toolchain", "suite_sha256")),
            "Inconsistent verification record")
    if "policy" in local:
        require(record.get("policy") == local["policy"], "Verification policy mismatch")
        if needs_review(local):
            require((record.get("caller_review") or "").strip(), "Missing caller review")
    ci = json.loads(ci_path.read_text())
    require(ci["number"] == record["pr"], "PR number differs from CI evidence")
    check_pr(ci, local)
    return local


def refresh(out, verified=None, *, jobs=1, previous=None, repeat_all=False):
    require(not previous or verified, "Supply --verified with --previous")
    require(not repeat_all or previous, "Supply --previous with --repeat-all")
    if previous:
        require(all(not out.resolve().is_relative_to(root.resolve()) for root in (previous, verified)),
                "Keep the new refresh outside the original evidence")
    start = checkout()
    require(git("branch", "--show-current") == "main" and
            git("rev-parse", "origin/main") == start["commit"], "Fetch and fast-forward main first")
    info = toolchain()
    check_power()
    evidence = reuse_suite(verified, start["tree"], info)
    reused = evidence["commit"] if evidence else None
    documents = list(FOCUS)
    out.mkdir(parents=True)
    plan = {**start, "toolchain": info, "reused_suite_from": reused}
    if previous:
        plan["drift"] = {"repeat_all": repeat_all, "exact_match": bool(reused)}
    save(out / "start.json", plan)
    durations = {}
    if reused:
        if previous:
            from . import drift
            drift.references(verified, previous, evidence)
        print("Exact tree match. Reusing pre-merge suite from", reused, flush=True)
        shutil.copyfile(verified / "suite.txt", out / "suite.txt")
        suite_hash = evidence["suite_sha256"]
        require(digest(out / "suite.txt") == suite_hash, "Copied suite failed validation")
        primary = Path(evidence["document"])
        if primary not in documents:
            documents.append(primary)
        native_hash = build_native(out)
    else:
        if previous:
            print("No exact verified match. Running the full suite without drift comparisons.", flush=True)

        def build_tests():
            run(out / "test-build.log", BOOTSTRAP / "build.sh", out / "tests", "--test")

        if jobs == 1:
            build_tests()
            native_hash = build_native(out)
        else:
            built = prepare({"Test build": build_tests, "Native build": lambda: build_native(out)},
                            jobs, durations)
            native_hash = built["Native build"]
        check_power()
        run(out / "suite.log", BOOTSTRAP / "bench.sh", "--prebuilt", out / "tests", out / "native")
        extract_suite(out)
        suite_hash = digest(out / "suite.txt")
    check_power()
    focus = {}
    for doc in documents:
        focus[str(doc)] = measure_focus(out / "native", doc, focus_path(out, doc))
        check_power()
    result = {**start, "reused_suite_from": reused, "toolchain": info, "native_sha256": native_hash,
              "suite_sha256": suite_hash, "focus_seconds": focus, "jobs": jobs, "task_seconds": durations}
    if reused and previous:
        require(drift.diagnose(out, verified, previous, out / "drift", clean=result, repeat_all=repeat_all),
                "Review drift evidence. Run a fresh full refresh without --verified before relying on main")
    require(checkout() == start and git("rev-parse", "origin/main") == start["commit"],
            "Checkout or pinned main changed while measuring")
    require(digest(out / "suite.txt") == suite_hash and digest(out / "native") == native_hash
            and toolchain() == info, "Suite, executable or reference environment changed during refresh")
    save(out / "baseline.json", result)
    return result


def extract_suite(out):
    raw = (out / "suite.log").read_text()
    parse_suite(raw)
    lines = raw.splitlines()
    times = [s for s in lines if re.match(r"^(Correctness |Run [1-5]:|Suite median )", s)]
    first = next((i for i, s in enumerate(lines) if s.startswith("Target tier ")), len(lines))
    text = "\n".join(times + lines[first:]) + "\n"
    parse_suite(text)
    (out / "suite.txt").write_text(text)
