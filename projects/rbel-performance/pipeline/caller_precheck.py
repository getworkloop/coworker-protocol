"""Early caller diagnostics on a prebuilt candidate. Never a local decision."""
import sys

from . import callers, regressions
from .accept import frozen_base, validate_base, validate_inputs
from .common import FOCUS, PROJECT, check_build, check_power, checkout, digest, require, save
from .refresh import read_focus
from .suite import parse_suite


FORMAT = "diagnostic-caller-precheck-v1"
UNITS = dict(raw="seconds/call", main_ms="ms/loop", trial_ms="ms/loop",
             paired_delta_ns_per_call="ns/call", paired_delta_ns="ns/loop",
             paired_delta_pct="percent slower", call_count="benchmark repetitions")
REFERENCES = ["main", "frozen"]
ORDER = dict(references=REFERENCES, A="reference", stages=[
    dict(stage=k, pairs=["AB" if i % 2 == 0 else "BA" for i in range(n)],
         B="reference" if k == "control" else "candidate", slot_a="B" if k == "repeat" else "A")
    for k, n in callers.STAGES.items()])


def identities(args, paths):
    check_power()
    trial = checkout()
    native = digest(paths["candidate"] / "native")
    require(trial["commit"] == args.commit and native == args.native_sha256,
            "Candidate differs from the supplied build identity")
    main = validate_base(paths["main"], trial)
    _, frozen = frozen_base(paths["main"], main, paths["frozen"])
    require(main["commit"] != frozen["commit"], "Expected distinct main and frozen references")
    refs = {}
    for label, record in (("main", main), ("frozen", frozen)):
        root = paths[label]
        check_build(root, record, main["toolchain"])
        parse_suite((root / "suite.txt").read_text())
        refs[label] = {k: record[k] for k in ("commit", "tree", "native_sha256", "suite_sha256")}
        refs[label]["baseline_sha256"] = digest(root / "baseline.json")
    require({str(d): read_focus(paths["main"], d) for d in FOCUS} == main["focus_seconds"],
            "Main focus evidence changed")
    for family in args.family:
        doc = callers.EXAMPLES / family / "workloads.rbel.md"
        validate_inputs(doc, callers.workloads(doc))
    tools = [PROJECT / "experiment.py", *sorted((PROJECT / "pipeline").glob("*.py"))]
    return dict(format=FORMAT, candidate=dict(**trial, native_sha256=native), references=refs,
                toolchain=main["toolchain"], python=sys.version, tools={str(p): digest(p) for p in tools},
                families=args.family, order=ORDER, units=UNITS)


def matrix(root, inputs, paths=None):
    """Use the same checked documents, A/A, screen and reversed repeat as callers."""
    families = inputs["families"]
    require(families and len(families) == len(set(families)) and set(families) <= set(callers.FAMILIES),
            "Select distinct caller families")
    refs = inputs["references"]
    require(set(refs) == set(REFERENCES) and refs["frozen"]["commit"] == regressions.FROZEN
            and refs["main"]["commit"] != regressions.FROZEN, "Wrong precheck references")
    if not paths:
        require({(p.parent.name, p.name) for p in root.glob("*/*") if p.is_dir()} ==
                {(f, label) for f in families for label in REFERENCES}, "Wrong family or reference set")
    trial = inputs["candidate"]
    results = {}
    for family in families:
        doc = callers.EXAMPLES / family / "workloads.rbel.md"
        for label in REFERENCES:
            base = refs[label]
            plan = callers.design(family, doc, base, trial)
            folder = root / family / label
            args = (folder, plan, (paths[label] if paths else None, base),
                    (paths["candidate"] if paths else None, trial), doc)
            stages = callers.collect(*args, live=bool(paths))
            if paths:
                save(folder / "replay.json", stages)
            else:
                require(callers.read(folder / "design.json") == plan
                        and callers.read(folder / "replay.json") == stages, f"Precheck mismatch in {folder}")
            results[family, label] = stages
    return results


def inventory(root):
    files = {}
    for path in root.rglob("*"):
        require(not path.is_symlink(), f"Unexpected link in {root}")
        if path.is_file() and path != root / "diagnostic.json":
            files[str(path.relative_to(root))] = digest(path)
    return files


def capture(args):
    paths = dict(candidate=args.source, main=args.baseline, frozen=args.frozen)
    require(all(not args.out.resolve().is_relative_to(p.resolve()) for p in paths.values()),
            "Write outside the input directories")
    inputs = identities(args, paths)
    args.out.mkdir(parents=True)
    save(args.out / "inputs.json", inputs)
    results = matrix(args.out / "callers", inputs, paths)
    require(identities(args, paths) == inputs == callers.read(args.out / "inputs.json"),
            "Precheck inputs changed during capture")
    require(matrix(args.out / "callers", inputs) == results, "Precheck results changed during capture")
    manifest = args.out / "diagnostic.json"
    save(manifest, dict(format=FORMAT, files=inventory(args.out)))
    print("Keep this diagnostic SHA-256 separately", digest(manifest))
    return results


def replay(root, sha256):
    manifest = root / "diagnostic.json"
    require(digest(manifest) == sha256, "Wrong diagnostic SHA-256")
    record = callers.read(manifest)
    require(record["format"] == FORMAT and record["files"] == inventory(root),
            "Incomplete or changed diagnostic evidence")
    inputs = callers.read(root / "inputs.json")
    require(inputs["format"] == FORMAT and inputs["units"] == UNITS and inputs["order"] == ORDER,
            "Wrong diagnostic type, units or order")
    return matrix(root / "callers", inputs)


def display(results):
    print("Diagnostic only. Positive changes mean slower. Loop flags refer to the full benchmark batch.")
    for (family, label), stages in results.items():
        for name, row in stages["repeat"]["results"].items():
            work = callers.CONSUMERS.get(name, "stress / component")
            flag = " loop flag" if row["material"] else ""
            print(f"{family} {label} {name} {row['paired_delta_pct']:+.2f}% "
                  f"{row['paired_delta_ns_per_call']:+.2f} ns/call "
                  f"{row['paired_delta_ns']:+.2f} ns/{row['call_count']}-call loop "
                  f"{row['slower_pairs']}/{callers.STAGES['repeat']} slower{flag} ({work})")
