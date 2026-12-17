"""Local acceptance checks for compiled RBel changes. No changes to Git or GitHub."""
import json
from pathlib import Path
from time import monotonic

from .checks import native_checks, rust_checks, rust_preflight, wasm_checks
from .common import (BOOTSTRAP, FOCUS, build_native, check_power, checkout, digest, git,
                     prepare, require, run, save, toolchain)
from .pairs import measure_pairs, run_pairs, workloads
from .refresh import extract_suite
from .suite import compare_suites, parse_suite
from . import regressions as policy

SHARED_INPUTS = (":(glob)areas/**/*.rbel.md", "areas/rbel/benchmark-fixtures",
                 "areas/performance/projects/rbel-performance/benchmarks", "projects/cwp-launch/repro-dungeon-repl.py",
                 "projects/cwp-launch/results/dungeon-dogfood-2026-12-03.rbel.md")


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


def frozen_base(baseline, original, frozen):
    if original["commit"] == policy.FROZEN:
        return baseline, original
    root = frozen or baseline.parent / "base213"
    require((root / "baseline.json").is_file(), "Supply --frozen with the clean #213 baseline")
    record = json.loads((root / "baseline.json").read_text())
    require(record["commit"] == policy.FROZEN and record["toolchain"] == original["toolchain"]
            and record["tree"] == git("rev-parse", policy.FROZEN + "^{tree}")
            and record["suite_sha256"] == digest(root / "suite.txt")
            and record["native_sha256"] == digest(root / "native"),
            "Frozen baseline changed or incompatible")
    require(all(str(doc) in record["focus_seconds"] for doc in FOCUS),
            "Incomplete frozen focus cases")
    changed = git("diff", "--name-only", "--diff-filter=a", policy.FROZEN, original["commit"],
                  "--", *SHARED_INPUTS)
    require(not changed, f"Frozen inputs changed. Establish a comparable reference: {changed}")
    return root, record


def repeat_documents(by_doc, base, trial, out):
    checks = {}
    for index, (path, keys) in enumerate(sorted(by_doc.items())):
        print("Rechecking", path, *sorted(keys), flush=True)
        readings = measure_pairs(base, trial, Path(path), out / str(index), count=10, reverse=True)
        check_power()
        require(keys <= readings.keys(), f"Recheck omitted flagged cases in {path}")
        checks[path] = readings
    return checks


def recheck(report, paired, base, trial, out):
    by_doc, pending = policy.signals(report, paired)
    return policy.assess(repeat_documents(by_doc, base, trial, out), pending)


def load_run(root):
    path = root / "local.json"
    require(digest(path) == json.loads((root / "local.sha256.json").read_text())["sha256"],
            "Saved local evidence changed")
    return json.loads(path.read_text())


def precheck(prior, trial, base, frozen_binary, candidate, out):
    previous = load_run(prior)
    require(previous["base"] == trial["base"] and previous["toolchain"] == trial["toolchain"],
            "Retry requires the same main and toolchain")
    trial["retry_of"] = previous["commit"]
    sources = [("precheck", base, previous.get("recheck", previous.get("precheck")))]
    if trial["base"] != policy.FROZEN:
        sources.append(("precheck_frozen", frozen_binary,
                        previous.get("cumulative", {}).get("recheck", previous.get("precheck_frozen"))))
    blockers = []
    prior_failure = False
    for name, binary, repeat in sources:
        require(repeat is not None, "Previous run has no matching regression measurements")
        by_doc, _ = policy.signals({"regressions": []}, repeat["measurements"])
        for path in by_doc:
            require(Path(path).resolve().is_relative_to(Path.cwd()) and git("ls-files", "--", path) == path,
                    f"Expected tracked retry document: {path}")
        prior_failure |= bool(policy.assess(repeat["measurements"])["unresolved"])
        trial[name] = policy.assess(repeat_documents(by_doc, binary, candidate, out / name))
        blockers.extend(trial[name]["unresolved"])
    if blockers and prior_failure:
        blockers.append("Two material failures. Isolate the responsible change.")
    return blockers


def validate_inputs(document, primaries):
    document = document.resolve(strict=True).relative_to(Path.cwd())
    require(len(set(primaries)) == len(primaries) and set(primaries) <= workloads(document),
            "Select distinct primary IDs from the benchmark document")
    # Both arms run from one checkout. Do not compare a changed input with itself.
    require(git("ls-files", "--", str(document)) == str(document), "Use a tracked benchmark")
    changed = git("diff", "--name-only", "origin/main", "HEAD", "--", str(document), *SHARED_INPUTS)
    require(not changed, f"Benchmark or runtime-loaded source changed. Compare isolated inputs: {changed}")
    return document


def local_run(baseline, out, document, primaries, group_size, hypothesis, *,
              frozen=None, retry_of=None, jobs=1, rust_filters=()):
    require(jobs in (1, 2, 3), "Choose one to three preparation jobs")
    candidate = checkout()
    original = validate_base(baseline, candidate)
    anchor, pinned = frozen_base(baseline, original, frozen)
    previous = parse_suite((baseline / "suite.txt").read_text())
    check_power()
    require(group_size > 0 and primaries and hypothesis.strip(), "Declare the trial before running")
    document = validate_inputs(document, primaries)
    out.mkdir(parents=True)
    trial = {**candidate, "base": original["commit"], "toolchain": original["toolchain"],
             "document": str(document), "primaries": primaries, "group_size": group_size,
             "hypothesis": hypothesis}
    trial.update(policy=policy.POLICY, frozen_commit=pinned["commit"],
                 jobs=jobs, rust_filters=list(rust_filters))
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
    wasm = out / "candidate.wasm"
    tests = out / "tests"
    if rust_filters:
        trial["preflight"] = rust_preflight(out, trial["rust_filters"])
        record_stage("Test build and targeted Rust checks")

    def focused():
        if not rust_filters:
            run(out / "test-build.log", BOOTSTRAP / "build.sh", tests, "--test")
        checksum = digest(tests)
        if rust_filters:
            require(checksum == trial["preflight"]["tests_sha256"], "Preflight binary changed")
        return checksum, rust_checks(tests, out / "rust")

    def build_wasm():
        run(out / "wasm-build.log", BOOTSTRAP / "build.sh", wasm, "--target", "wasm32-wasip1")
        return digest(wasm)

    if jobs == 1:
        trial["tests_sha256"], trial["native_checks"] = focused()
        record_stage("Focused Rust checks" if rust_filters else "Test build and focused Rust checks")
        trial["native_sha256"] = build_native(out)
        record_stage("Native build")
    else:
        tasks = {"Native build": lambda: build_native(out), "Rust preparation": focused}
        # A rejected retry should never pay for Wasm compilation.
        if not retry_of:
            tasks["Wasm build"] = build_wasm
        durations = trial["task_seconds"] = {}
        built = prepare(tasks, jobs, durations)
        trial["tests_sha256"], trial["native_checks"] = built["Rust preparation"]
        trial["native_sha256"] = built["Native build"]
        record_stage("Parallel preparation")
    if retry_of:
        check_power()
        blockers = precheck(retry_of, trial, base, anchor / "native", binary, out)
        record_stage("Prior regression precheck")
        if blockers:
            return finish(out, trial, blockers)
    if jobs == 1:
        trial["native_checks"].update(native_checks(base, binary, out / "checks"))
        record_stage("Native checks")
    else:
        def check_wasm():
            checksum = build_wasm() if retry_of else built["Wasm build"]
            return checksum, wasm_checks(base, binary, wasm, out / "wasm")

        checked = prepare({"Native checks": lambda: native_checks(base, binary, out / "checks"),
                           "Wasm verification": check_wasm}, jobs, durations)
        trial["native_checks"].update(checked["Native checks"])
        trial["wasm_sha256"], trial["wasm_checks"] = checked["Wasm verification"]
        record_stage("Parallel native and Wasm checks")
    check_power()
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
    if jobs == 1:
        trial["wasm_sha256"] = build_wasm()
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
    if anchor != baseline:
        fixed = compare_suites(parse_suite((anchor / "suite.txt").read_text()), current)
        focused = policy.cumulative_pairs(pinned["focus_seconds"], trial["secondary"])
        trial["cumulative"] = {
            "comparison": fixed, "focused": focused, "suite_sha256": pinned["suite_sha256"],
            "native_sha256": pinned["native_sha256"],
            "recheck": recheck(fixed, focused, anchor / "native", binary, out / "repeat-frozen"),
        }
        require(frozen_base(baseline, original, frozen) == (anchor, pinned), "Frozen evidence changed")
    record_stage("Comparison and rechecks")
    require(digest(binary) == trial["native_sha256"] and digest(wasm) == trial["wasm_sha256"]
            and digest(out / "tests") == trial["tests_sha256"],
            "Candidate binary changed during verification")
    require(checkout() == candidate and validate_base(baseline, candidate) == original,
            "Inputs changed during verification")
    return finish(out, trial, regression_blockers(trial))


def regression_blockers(trial):
    return [f"{label}: {key}" if label != "Current main" else key
            for label, report, _, repeat in policy.comparisons(trial)
            for key in report["new_misses"] + repeat["unresolved"]]


def finish(out, trial, blockers):
    trial.update(local_passed=not blockers, blockers=blockers)
    save(out / "local.json", trial)
    save(out / "local.sha256.json", {"sha256": digest(out / "local.json")})
    lines = ["# RBel experiment", "", trial["hypothesis"], "",
             f"Baseline `{trial['base']}`, candidate `{trial['commit']}`.", "",
             "| Primary | Floor | Screen | Confirmation | Median saving |",
             "| --- | ---: | ---: | ---: | ---: |"]
    for key, threshold in trial.get("thresholds", {}).items():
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
    lines.append(f"| **Total elapsed** | **{sum(trial['stage_seconds'].values()):.1f}** |")
    if trial.get("task_seconds"):
        lines += ["", f"Up to {trial['jobs']} jobs ran before timing. Individual task durations overlap.",
                  "", "| Parallel task | Seconds |", "| --- | ---: |"]
        lines.extend(f"| {name} | {seconds:.1f} |" for name, seconds in sorted(trial["task_seconds"].items()))
    if "comparison" in trial:
        if "seconds" in trial["correctness"]:
            lines += ["", f"One full correctness run took {trial['correctness']['seconds']:.2f} s."]
        lines += ["", "## Full suite", "", "See `suite.txt` for all medians and ranges.",
                  "See `local.json` for slower workloads and paired rechecks."]
    if trial.get("policy"):
        lines += ["", f"Regression policy `{trial['policy']}`. Frozen reference `{trial['frozen_commit']}`."]
        checks = []
        if "precheck" in trial:
            checks.append(("Precheck", trial["precheck"]))
        if "precheck_frozen" in trial:
            checks.append(("Frozen precheck", trial["precheck_frozen"]))
        if "comparison" in trial:
            checks.extend((label, check) for label, _, _, check in policy.comparisons(trial))
        for label, check in checks:
            for row in check["findings"]:
                decision = "block" if row["material"] else "review caller impact"
                lines.append(f"- {label} · `{row['key']}` · {row['slowdown_pct']:.2f}% slower · "
                             f"{row['added_ns']:.3f} ns/op added · {decision}")
        if "comparison" in trial and policy.needs_review(trial):
            lines += ["", "Check affected callers before certification. Measured JSON callers"]
            for doc in FOCUS[1:4]:
                for name, row in trial["secondary"][str(doc)].items():
                    lines.append(f"- `{name}` · {row['gain_pct']:.2f}% paired gain")
    lines += ["", "Local checks passed. CI verification is separate." if not blockers
              else "Do not merge. " + ", ".join(blockers)]
    (out / "report.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines), flush=True)
    return trial
