#!/usr/bin/env python3
"""Run from the repo root inside direnv. Measurements are serial and never push or merge."""
import argparse
from contextlib import contextmanager, nullcontext
import fcntl
import os
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True

from pipeline.common import MICRO, check_power, require, save
from pipeline.accept import local_run
from pipeline import caller_precheck, callers
from pipeline.checks import rust_preflight
from pipeline.ci import certify
from pipeline.pairs import measure_pairs, workloads
from pipeline.refresh import refresh


@contextmanager
def measurement_lock():
    # The lock is shared by all checkouts using the same home on this machine.
    lock = Path.home() / ".cache" / "coworker-protocol" / "rbel-measure.lock"
    lock.parent.mkdir(parents=True, exist_ok=True)
    with lock.open("a") as stream:
        try:
            fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as exc:
            raise RuntimeError("Another RBel measurement is running") from exc
        yield


def probe(args):
    """Explore two same-host builds. This result is never valid for certification."""
    require(len(set(args.primary)) == len(args.primary) and set(args.primary) <= workloads(args.document),
            "Select distinct primary IDs from the benchmark document")
    args.out.mkdir(parents=True)
    check_power()
    noise = measure_pairs(args.base_binary, args.base_binary, args.document, args.out / "noise")
    floors = {key: max(10, 2 * noise[key]["variation_pct"]) for key in args.primary}
    save(args.out / "thresholds.json", floors)
    paired = measure_pairs(args.base_binary, args.candidate_binary, args.document, args.out / "trial")
    check_power()
    advance = True
    for key, floor in floors.items():
        row = paired[key]
        advance &= row["wins"] >= 4 and row["gain_pct"] >= floor
        print(f"{key}: {row['gain_pct']:.2f}% gain, {row['wins']}/5 wins, {floor:.2f}% discovery threshold")
    save(args.out / "discovery.json", {"primaries": args.primary, "advance": advance})
    print("Explore further" if advance else "Below discovery threshold")


def main():
    os.environ.pop("RBEL_PLANNER_STATS", None)
    parser = argparse.ArgumentParser(description=__doc__)
    cmds = parser.add_subparsers(dest="action", required=True)
    baseline = cmds.add_parser("refresh", help="Build and measure clean merged main")
    baseline.add_argument("--verified", type=Path, help="Successful pre-merge run directory")
    baseline.add_argument("--out", type=Path, required=True)
    baseline.add_argument("--previous", type=Path, help="Check drift against the verified build and this prior main")
    decode = cmds.add_parser("decode-report", help="Show the original JSON decoding targets offline")
    decode.add_argument("baseline", type=Path, help="One completed refresh directory")
    drift = cmds.add_parser("drift", help="Check saved clean main and drift evidence without measuring")
    for name in ("--source", "--verified", "--previous", "--out"):
        drift.add_argument(name, type=Path, required=True)
    drift.add_argument("--accepted-pairs", type=Path, help="Existing same-tree repeat directory")
    drift.add_argument("--previous-pairs", type=Path, help="Existing previous-main repeat directory")
    for cmd in (baseline, drift):
        cmd.add_argument("--repeat-all", action="store_true", help="Include all documents for both references")
    verify = cmds.add_parser("verify", help="Build and evaluate one committed candidate against main")
    preflight = cmds.add_parser("preflight", help="Run targeted Rust tests without timing or certification")
    preflight.add_argument("--out", type=Path, required=True)
    preflight.add_argument("--tests", type=Path, help="Existing test executable for discovery only")
    for cmd in (verify, preflight):
        cmd.add_argument("--rust-filter", action="append", required=cmd is preflight,
                         help="Run matching Rust tests first and require a match for each filter")
    for cmd in (verify, baseline):
        cmd.add_argument("--jobs", type=int, choices=(1, 2, 3), default=1,
                         help="Maximum concurrent preparation jobs. Timings always run alone")
    verify.add_argument("--baseline", type=Path, required=True)
    verify.add_argument("--frozen", type=Path, help="Pinned #213 baseline (default sibling base213)")
    verify.add_argument("--retry-of", type=Path, help="Precheck the prior revision's flagged cases")
    replay = cmds.add_parser("reassess", help="Reassess a complete legacy #213-based run into a new directory")
    for flag in ("--source", "--baseline", "--out"):
        replay.add_argument(flag, type=Path, required=True)
    explore = cmds.add_parser("probe", help="Screen two prebuilt executables for discovery only")
    explore.add_argument("--base-binary", type=Path, required=True)
    explore.add_argument("--candidate-binary", type=Path, required=True)
    for cmd in (verify, explore):
        cmd.add_argument("--out", type=Path, required=True)
        cmd.add_argument("--document", type=Path, default=MICRO)
        cmd.add_argument("--primary", action="append", required=True, help="Repeat for co-primary IDs")
    verify.add_argument("--group-size", type=int, default=3)
    verify.add_argument("--hypothesis", required=True)
    verify.add_argument("--pr", type=int, help="Wait for GitHub after local checks")
    finish = cmds.add_parser("certify", help="Check CI for an existing successful local run")
    finish.add_argument("--out", type=Path, required=True, help="Existing verification run directory")
    finish.add_argument("--pr", type=int, required=True)
    early = cmds.add_parser("caller-precheck", help="Diagnostic callers before verification")
    modes = early.add_subparsers(dest="mode", required=True)
    capture = modes.add_parser("capture", help="Use a prebuilt candidate under the measurement lock")
    capture.add_argument("--source", type=Path, required=True, help="Directory containing native")
    capture.add_argument("--commit", required=True, help="Full commit from the candidate build")
    capture.add_argument("--native-sha256", required=True, help="Candidate SHA-256 from the build")
    for name in ("--baseline", "--frozen", "--out"):
        capture.add_argument(name, type=Path, required=True)
    capture.add_argument("--family", choices=callers.FAMILIES, action="append", required=True)
    saved = modes.add_parser("replay", help="Reconstruct saved diagnostics without measuring")
    saved.add_argument("--saved", type=Path, required=True)
    saved.add_argument("--sha256", required=True, help="Diagnostic digest recorded at capture")

    review = cmds.add_parser("callers", help="Measure supplementary callers or check their saved pairs")
    review.add_argument("--source", type=Path, required=True, help="Local verification directory")
    review.add_argument("--baseline", type=Path, required=True)
    review.add_argument("--frozen", type=Path, help="Pinned #213 baseline (default sibling base213)")
    review.add_argument("--family", choices=callers.FAMILIES, action="append", help="Repeat to select families")
    review.add_argument("--saved", type=Path, help="Read existing caller runs here without measuring")
    review.add_argument("--out", type=Path, required=True)
    for cmd in (verify, finish):
        cmd.add_argument("--caller-review", help="Evidence that advisory findings do not harm affected callers")
    args = parser.parse_args()
    require(Path("areas/performance/projects/rbel-performance").is_dir(), "Run from the repository root")
    if args.action == "reassess":
        from pipeline.reassess import reassess
        return 0 if reassess(args.source, args.baseline, args.out)["local_passed"] else 1
    if args.action == "certify":
        certify(args.out, args.pr, args.caller_review)
        return 0
    if args.action == "caller-precheck":
        if args.mode == "replay":
            results = caller_precheck.replay(args.saved, args.sha256)
        else:
            with measurement_lock():
                results = caller_precheck.capture(args)
        caller_precheck.display(results)
        return 0
    if args.action == "callers":
        with nullcontext() if args.saved else measurement_lock():
            callers.replay(args.source, args.baseline, args.out, frozen=args.frozen,
                           families=args.family, saved=args.saved)
        return 0
    if args.action == "decode-report":
        from pipeline.decode_report import report
        print(report(args.baseline))
        return 0
    if args.action == "drift":
        from pipeline.drift import diagnose
        ok = diagnose(args.source, args.verified, args.previous, args.out, repeat_all=args.repeat_all,
                      accepted_pairs=args.accepted_pairs, previous_pairs=args.previous_pairs)
        return 0 if ok else 1
    with measurement_lock():
        if args.action == "preflight":
            args.out.mkdir(parents=True)
            result = rust_preflight(args.out, args.rust_filter, args.tests)
            print(f"{result['passed']} targeted tests passed. Discovery only.")
            return 0
        if args.action == "probe":
            probe(args)
            return 0
        if args.action == "refresh":
            result = refresh(args.out, args.verified, jobs=args.jobs,
                             previous=args.previous, repeat_all=args.repeat_all)
            print(f"Baseline {result['commit']} ready in {args.out}")
            return 0
        result = local_run(args.baseline, args.out, args.document, args.primary,
                           args.group_size, args.hypothesis, frozen=args.frozen,
                           retry_of=args.retry_of, jobs=args.jobs, rust_filters=args.rust_filter or ())
    if not result["local_passed"]:
        return 1
    if args.pr is not None:
        certify(args.out, args.pr, args.caller_review)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, RuntimeError, ValueError, KeyError, subprocess.SubprocessError) as exc:
        print(f"Experiment stopped. {exc}", file=sys.stderr)
        sys.exit(2)
