"""Local acceptance checks for compiled RBel changes. No changes to Git or GitHub."""
import json
from collections import defaultdict
from pathlib import Path
from time import monotonic

from .checks import native_checks, rust_checks, wasm_checks
from .common import (BOOTSTRAP, FOCUS, build_native, check_power, checkout, digest, git,
                     require, run, save, toolchain)
from .pairs import measure_pairs, run_pairs, workloads
from .refresh import extract_suite
from .suite import benchmark_documents, compare_suites, parse_suite


def validate_base(baseline, candidate):
    record = json.loads((baseline / "baseline.json").read_text())
    require(record["commit"] == git("rev-parse", "origin/main"), "Refresh the baseline on current main")
    require(record["tree"] == git("rev-parse", "origin/main^{tree}"), "Baseline tree mismatch")
    require(git("merge-base", "origin/main", "HEAD") == record["commit"],
            "Candidate does not include current main")
    require(candidate["tree"] != record["tree"], "Candidate has no changes")
    require(record["toolchain"] == toolchain(), "Toolchain mismatch. Rebuild the baseline")
    require(record["native_sha256"] == digest(baseline / "native"), "Baseline binary changed")
    require(record["suite_sha256"] == digest(baseline / "suite.txt"), "Baseline suite changed")
    return record


def recheck(report, paired, base, trial, out):
    """Rerun each affected document once. Workflow and suite-time changes need review."""
    sources = benchmark_documents()
    by_doc = defaultdict(set)
    pending = []
    for key in report["regressions"]:
        if key not in sources:
            pending.append(key)
        else:
            by_doc[sources[key]].add(key)
    for path, samples in paired.items():
        for key, row in samples.items():
            if row["gain_pct"] < -10:
                by_doc[path].add(key)
    checks = {}
    for index, (path, keys) in enumerate(sorted(by_doc.items())):
        print("Rechecking", path, *sorted(keys), flush=True)
        readings = measure_pairs(base, trial, Path(path), out / str(index), count=10, reverse=True)
        check_power()
        require(keys <= readings.keys(), f"Recheck omitted flagged cases in {path}")
        checks[path] = readings
        # A repeat can uncover a different slowdown in the same document.
        # Keep those cases open for investigation alongside repeated signals.
        pending.extend(f"{path} / {key}" for key, row in sorted(readings.items())
                       if row["gain_pct"] < -10)
    return {"measurements": checks, "unresolved": pending}


def validate_inputs(document, primaries):
    document = document.resolve(strict=True).relative_to(Path.cwd())
    require(len(set(primaries)) == len(primaries) and set(primaries) <= workloads(document),
            "Select distinct primary IDs from the benchmark document")
    # Both arms run from one checkout. Do not compare a changed input with itself.
    require(git("ls-files", "--", str(document)) == str(document), "Use a tracked benchmark")
    changed = git("diff", "--name-only", "origin/main", "HEAD", "--", str(document),
                  ":(glob)areas/**/*.rbel.md", "areas/rbel/benchmark-fixtures",
                  "projects/rbel-performance/benchmarks", "projects/cwp-launch/repro-dungeon-repl.py",
                  "projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md")
    require(not changed, f"Benchmark or runtime-loaded source changed. Compare isolated inputs: {changed}")
    return document


def local_run(baseline, out, document, primaries, group_size, hypothesis):
    candidate = checkout()
    original = validate_base(baseline, candidate)
    previous = parse_suite((baseline / "suite.txt").read_text())
    check_power()
    require(group_size > 0 and primaries and hypothesis.strip(), "Declare the trial before running")
    document = validate_inputs(document, primaries)
    out.mkdir(parents=True)
    trial = {**candidate, "base": original["commit"], "toolchain": original["toolchain"],
             "document": str(document), "primaries": primaries, "group_size": group_size,
             "hypothesis": hypothesis}
    save(out / "start.json", trial)
    timings = trial["stage_seconds"] = {}
    started = monotonic()

    def record_stage(name):
        nonlocal started
        now = monotonic()
        timings[name] = round(now - started, 3)
        started = now

    binary = out / "native"
    base = baseline / "native"
    run(out / "test-build.log", BOOTSTRAP / "build.sh", out / "tests", "--test")
    trial["tests_sha256"] = digest(out / "tests")
    trial["native_checks"] = rust_checks(out / "tests", out / "rust")
    record_stage("Test build and focused Rust checks")
    trial["native_sha256"] = build_native(out)
    record_stage("Native build")
    trial["native_checks"].update(native_checks(base, binary, out / "checks"))
    check_power()
    record_stage("Native checks")
    print("Calibrating A/A, screening, then confirming", *primaries, flush=True)
    primary = run_pairs(base, binary, document, primaries, out / "primary", group_size)
    check_power()
    record_stage("Primary measurements")
    trial["thresholds"] = primary["thresholds"]
    trial["screening"] = {k: primary["screening"][k] for k in primaries}
    trial["confirmation"] = {k: primary["confirmation"][k] for k in primaries if primary["confirmation"]}
    if not primary["passed"]:
        return finish(out, trial, ["Primary timing gate failed"])
    trial["secondary"] = {str(document): primary["confirmation"]}
    for doc in FOCUS:
        if doc.resolve() == document.resolve():
            continue
        print("Checking", doc, flush=True)
        samples = measure_pairs(base, binary, doc, out / "secondary" / doc.stem)
        trial["secondary"][str(doc)] = samples
        check_power()

    record_stage("Secondary measurements")
    wasm = out / "candidate.wasm"
    run(out / "wasm-build.log", BOOTSTRAP / "build.sh", wasm, "--target", "wasm32-wasip1")
    trial["wasm_sha256"] = digest(wasm)
    trial["wasm_checks"] = wasm_checks(base, binary, wasm, out / "wasm")
    record_stage("Wasm build and checks")
    run(out / "suite.log", BOOTSTRAP / "bench.sh", "--prebuilt", out / "tests", binary)
    record_stage("Correctness and five benchmark samples")
    check_power()
    extract_suite(out)
    current = parse_suite((out / "suite.txt").read_text())
    trial["correctness"] = current["correctness"]
    report = compare_suites(previous, current)
    trial["suite_sha256"] = digest(out / "suite.txt")
    trial["comparison"] = report
    # A new target miss cannot be waived by a favorable repeat.
    trial["recheck"] = recheck(report, trial["secondary"], base, binary, out / "repeat")
    record_stage("Comparison and rechecks")
    require(digest(binary) == trial["native_sha256"] and digest(wasm) == trial["wasm_sha256"]
            and digest(out / "tests") == trial["tests_sha256"],
            "Candidate binary changed during verification")
    require(checkout() == candidate and validate_base(baseline, candidate) == original,
            "Inputs changed during verification")
    return finish(out, trial, report["new_misses"] + trial["recheck"]["unresolved"])


def finish(out, trial, blockers):
    trial.update(local_passed=not blockers, blockers=blockers)
    save(out / "local.json", trial)
    save(out / "local.sha256.json", {"sha256": digest(out / "local.json")})
    lines = ["# RBel experiment", "", trial["hypothesis"], "",
             f"Baseline `{trial['base']}`, candidate `{trial['commit']}`.", "",
             "| Primary | Floor | Screen | Confirmation | Median saving |",
             "| --- | ---: | ---: | ---: | ---: |"]
    for key, threshold in trial["thresholds"].items():
        def summary(stage):
            row = trial[stage].get(key)
            if row is None:
                return "Skipped"
            return f"{row['gain_pct']:.2f}% ({row['wins']}/{row['groups']})"
        saving = trial["confirmation"].get(key, {}).get("saving_seconds")
        value = "—" if saving is None else f"{1000 * saving:.4f} ms"
        lines.append(f"| `{key}` | {threshold:.2f}% | {summary('screening')} | "
                     f"{summary('confirmation')} | {value} |")
    lines += ["", "## Local verification time", "", "| Stage | Seconds |", "| --- | ---: |"]
    lines.extend(f"| {name} | {seconds:.1f} |" for name, seconds in trial["stage_seconds"].items())
    if "comparison" in trial:
        if "seconds" in trial["correctness"]:
            lines += ["", f"One full correctness run took {trial['correctness']['seconds']:.2f} s."]
        lines += ["", "## Full suite", "", "See `suite.txt` for all medians and ranges.",
                  "See `local.json` for slower workloads and paired rechecks."]
    lines += ["", "Local checks passed. CI verification is separate." if not blockers
              else "Do not merge. " + ", ".join(blockers)]
    (out / "report.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines), flush=True)
    return trial
