"""Supplementary caller measurements. Only the reviewer can assess caller impact."""
import json
from pathlib import Path

from . import regressions as policy
from .accept import frozen_base, validate_base
from .ci import validate_local
from .common import PROJECT, check_build, check_power, checkout, digest, require, save
from .pairs import _summarize, measure_pairs, read_pairs, workloads

# These checked documents are identical in the #225 and #226 runs.
EXAMPLES = PROJECT / "results/json-segments-225/verified-225"
FAMILIES = ("callers", "choicecall", "sortcall", "textcall", "lengthcall", "somecall", "pushcall")
STAGES = {"control": 5, "screen": 5, "repeat": 10}

# Work inside ONE invocation of a consumer, independent of benchmark repetition.
CONSUMERS = {
    "repeat-loaded-sequential-writes": "two field lookups and writes",
    "repeat-public-map-one": "public map, one callback",
    "repeat-public-map-eight": "public map, eight callbacks",
    "repeat-runtime-map-one": "prepared map, one callback",
    "repeat-runtime-map-eight": "prepared map, eight callbacks",
    "repeat-foldl-eight": "left fold, eight items",
    "repeat-foldr-eight": "right fold, eight items",
    "repeat-set-8": "map with eight assignments",
    "repeat-push-1": "map with one push",
    **{f"repeat-push-{n}": f"map with {n} pushes" for n in (2, 4, 8)},
}


def read(path):
    return json.loads(path.read_text())


def references(source, baseline, frozen, live):
    trial = validate_local(source)
    require(trial.get("policy") == policy.POLICY, "Expected a material-v1 verification run")
    if live:
        require(checkout() == {k: trial[k] for k in ("commit", "tree")}, "Use the measured checkout")
        current = validate_base(baseline, trial)
    else:
        current = read(baseline / "baseline.json")
    check_build(source, trial, current["toolchain"])
    check_build(baseline, current, trial["toolchain"])
    inputs = read(source / "primary/inputs.json")
    require(trial["base"] == current["commit"] and inputs == dict(
        base=current["native_sha256"], candidate=trial["native_sha256"],
        document=digest(Path(trial["document"]))), "Current reference or primary inputs changed")
    refs = {"current": (baseline, current)}
    anchor, pinned = frozen_base(baseline, current, frozen)
    if current["commit"] != policy.FROZEN:
        require(all(trial["cumulative"][key] == pinned[key] for key in ("suite_sha256", "native_sha256")),
                "Frozen reference differs from the verification run")
        refs["frozen"] = (anchor, pinned)
    return trial, refs


def design(family, document, base, trial):
    # The harness reports seconds per call. Check the loop multiplier against
    # the actual fence as well as the previously reviewed input and count list.
    original = read(EXAMPLES / family / "base213/design.json")
    calls = original["calls"]
    require(digest(document) == original["document"] and calls.keys() == workloads(document),
            f"Caller document changed for {family}")
    for line in document.read_text().splitlines():
        words = line.split()
        if words[:1] == ["```rbel"] and "example" in words and "pending" not in words:
            key, = (w[3:] for w in words if w.startswith("id="))
            count = calls[key]
            require(type(count) is int and count > 0 and
                    [w for w in words if w.startswith("calls=")] == [f"calls={count}"],
                    f"Wrong call count for {key}")
    return dict(baseline=base["commit"], candidate=trial["commit"], document=original["document"],
                calls=calls, stages=STAGES)


def totals(summary, calls):
    result = {}
    for key, count in calls.items():
        row = summary[key]
        change = -row["saving_seconds"]
        pct = -row["gain_pct"]
        # Preserve the original repeat-totals units and paired medians. Only
        # multiply within one measured loop. Never sum cases or infer traffic.
        result[key] = dict(call_count=count, main_ms=row["baseline"]["median"] * 1000 * count,
                           trial_ms=row["candidate"]["median"] * 1000 * count,
                           paired_delta_pct=pct, paired_delta_ns_per_call=change * 1e9,
                           paired_delta_ns=change * count * 1e9, slower_pairs=row["losses"],
                           material=pct > 10 and policy.number(change) * count * 10**9 >= 500)
    return result


def collect(root, plan, base, trial, document, live):
    base_path, before = base
    if live:
        root.mkdir(parents=True)
        save(root / "design.json", plan)
    saved = read(root / "design.json")
    require(all(saved[k] == v for k, v in plan.items()), f"Different caller design in {root}")
    stages = {}
    for stage, count in STAGES.items():
        folder = root / stage
        other, target = base if stage == "control" else trial
        if live:
            check_power()
            measure_pairs(base_path / "native", other / "native", document, folder,
                          count=count, reverse=stage == "repeat")
            check_power()
        inputs = read(folder / "inputs.json")
        require(inputs == dict(base=before["native_sha256"], candidate=target["native_sha256"],
                               document=plan["document"]), f"Changed inputs in {folder}")
        log = folder / "pairs.jsonl"
        rows = read_pairs(log, plan["calls"].keys(), count)
        summary = {key: _summarize(rows, key, 1) for key in plan["calls"]}
        require(summary == read(folder / "summary.json"), f"Raw samples disagree with {folder}")
        results = totals(summary, plan["calls"])
        path = root / f"{stage}-totals.json"
        if live:
            save(path, results)
        require(results == read(path), f"Caller totals disagree with {path}")
        stages[stage] = dict(inputs=inputs, pairs_sha256=digest(log), results=results)
    require(digest(document) == plan["document"], f"Caller document changed in {root}")
    return stages


def report(trial, runs):
    lines = ["# Caller review", "", f"Candidate `{trial['commit']}` · {trial['policy']}", "",
             "Positive changes mean slower. Control compares two baseline copies. "
             "The repeat swaps paths. Each percentage and time change is a paired median.",
             "", "Calls are benchmark repetitions. Loop totals estimate the timed batch from "
             "seconds per call. Production frequencies are unknown. Consumer counts describe "
             "one invocation. Other rows are stress or component checks.",
             "", "Review every signal, lost target, application budget and coverage gap. "
             "A loop flag marks >10% and ≥500 ns per batch. An operation flag meets both "
             "thresholds per call. This report cannot approve a change or replace caller review."]
    for label, run in runs.items():
        lines += ["", f"## {label.title()} reference `{run['commit']}`", ""]
        check = trial if label == "current" else trial["cumulative"]
        prior = "precheck" if label == "current" else "precheck_frozen"
        for stage, result in (("Retry precheck", trial.get(prior, {})), ("Verification", check["recheck"])):
            for row in result.get("findings", []):
                lines.append(f"- {stage} flagged `{row['key']}` at +{row['slowdown_pct']:.2f}% "
                             f"and +{row['added_ns']:.1f} ns/op.")
        for family, stages in run["families"].items():
            lines += ["", f"### {family}", "",
                      "| Case | Work per call | Calls | A/A (5) | Screen (5) | Repeat (10) | Δ ns/call | Δ µs/loop | Slower | Flag |",
                      "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |"]
            for key, row in stages["repeat"]["results"].items():
                control, screen, repeat = (stages[s]["results"][key]["paired_delta_pct"] for s in STAGES)
                ns = row["paired_delta_ns_per_call"]
                flag = ""
                if row["material"]:
                    flag = "operation" if ns >= 500 else "loop"
                lines.append(f"| `{key}` | {CONSUMERS.get(key, 'stress / component')} | {row['call_count']} "
                             f"| {control:+.2f}% | {screen:+.2f}% | {repeat:+.2f}% | {ns:+.2f} "
                             f"| {row['paired_delta_ns']/1000:+.3f} | {row['slower_pairs']}/10 | {flag} |")
    return "\n".join(lines) + "\n"


def replay(source, baseline, out, *, frozen=None, families=None, saved=None):
    live = saved is None
    selected = families or FAMILIES
    require(len(set(selected)) == len(selected) and set(selected) <= set(FAMILIES),
            "Select distinct caller families")
    trial, refs = references(source, baseline, frozen, live)
    for root in (source, saved, *(p for p, _ in refs.values())):
        require(root is None or not out.resolve().is_relative_to(root.resolve()),
                "Write outside the source evidence")
    out.mkdir(parents=True)
    runs = {}
    for label, reference in refs.items():
        base, record = reference
        results = {}
        for family in selected:
            doc = EXAMPLES / family / "workloads.rbel.md"
            plan = design(family, doc, record, trial)
            root = (saved or out) / family / label
            if saved and not root.exists():
                # Original caller-check.py and arch-*.py used sibling directories.
                root = saved / f"{source.name}-{family}-{base.name}"
            print("Checking callers", label, family, flush=True)
            results[family] = collect(root, plan, reference, (source, trial), doc, live)
        runs[label] = dict(commit=record["commit"], families=results)
    require(references(source, baseline, frozen, live) == (trial, refs), "Caller inputs changed")
    save(out / "summary.json", dict(candidate=trial["commit"], references=runs))
    (out / "report.md").write_text(report(trial, runs))
    print(f"Review caller impact in {out / 'report.md'}")
