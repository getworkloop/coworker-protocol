"""Compare clean main with its exact accepted tree and the previous clean build."""
import json
from pathlib import Path

from . import refresh
from .common import (FOCUS, MICRO, NOTIFICATION, PLAIN, SCHEMA, check_build, check_power,
                     digest, require, save)
from .pairs import _Trial, _summarize, read_pairs, workloads
from .regressions import number


def lost_target(doc, before, after):
    # The micro bucket is strict. No buffer can preserve a met target.
    if doc == MICRO:
        return before < 0.001 <= after
    return doc in (NOTIFICATION, SCHEMA) and before <= 0.001 < after


def accepted_samples(verified, trial, prior, doc):
    primary = str(doc) == trial["document"]
    root = verified / "primary" if primary else verified / "secondary" / doc.stem
    inputs = json.loads((root / "inputs.json").read_text())
    require(inputs == dict(base=prior["native_sha256"], candidate=trial["native_sha256"],
                           document=digest(doc)), f"Wrong acceptance inputs for {doc}")
    size = trial["group_size"] if primary else 1
    raw = root / ("confirm.jsonl" if primary else "pairs.jsonl")
    names = workloads(doc)
    rows = read_pairs(raw, names, 10 * size if primary else 5)
    samples = {k: _summarize(rows, k, size) for k in names}
    require(samples == trial["secondary"][str(doc)], f"Acceptance readings changed for {doc}")
    if primary:
        require(all(samples[k] == trial["confirmation"][k] for k in trial["primaries"]),
                "Confirmation changed")
    return samples


def references(verified, previous, trial):
    """Catch stale or missing builds and samples before spending time on refresh."""
    prior = json.loads((previous / "baseline.json").read_text())
    require(prior["commit"] == trial["base"], "Previous clean build differs from the measured base")
    check_build(verified, trial, prior["toolchain"])
    check_build(previous, prior, trial["toolchain"])
    docs = set(FOCUS) | {Path(trial["document"])}
    require(len({d.stem for d in docs}) == len(docs), "Ambiguous focus document names")
    samples = {}
    for doc in sorted(docs):
        path = str(doc)
        old = {}
        if doc in FOCUS or path in prior["focus_seconds"]:
            old = refresh.read_focus(previous, doc)
            require(old == prior["focus_seconds"][path], f"Previous samples changed for {doc}")
        samples[path] = (accepted_samples(verified, trial, prior, doc), old)
    return prior, samples


def initial(source, verified, previous, clean):
    trial = refresh.reuse_suite(verified, clean["tree"], clean["toolchain"])
    require(trial and clean["reused_suite_from"] == trial["commit"]
            and clean["suite_sha256"] == trial["suite_sha256"], "Need exact verified suite reuse")
    check_build(source, clean, trial["toolchain"])
    prior, samples = references(verified, previous, trial)
    require(clean["focus_seconds"].keys() == samples.keys(), "Unexpected clean focus documents")
    cases = {}
    for path, (accepted, old) in samples.items():
        doc = Path(path)
        current = refresh.read_focus(source, doc)
        require(current == clean["focus_seconds"][path], f"Clean samples changed for {doc}")
        cases[path] = {}
        for key, stats in sorted(current.items()):
            row = {"clean": stats}
            for name, reference in (("accepted", accepted[key]["candidate"]), ("previous", old.get(key))):
                if reference is None:  # An additional primary can be new to focused refreshes.
                    continue
                a, b = reference["median"], stats["median"]
                change = 100 * (number(b) - number(a)) / number(a)
                lost = lost_target(doc, a, b)
                row[name] = dict(median=a, change_pct=float(change), lost_target=lost,
                                 flagged=change > 10 or lost)
            cases[path][key] = row
    return trial, prior, cases


def select(cases, repeat_all):
    # Check a suspected rebuild effect across the entire focused set. Against
    # previous main the change is intentional, so repeat the affected documents.
    selected = {"accepted": [], "previous": []}
    for label in selected:
        for path, rows in cases.items():
            if repeat_all or any(row.get(label, {}).get("flagged") for row in rows.values()):
                selected[label].append(path)
    if selected["accepted"]:
        selected["accepted"] = list(cases)
    return selected


def compare(root, doc, reference, clean, *, binaries=None):
    """Keep A/A separate. Only combine the same two builds on the same input."""
    names = workloads(doc)
    if binaries:
        trial = _Trial(*binaries, doc, root)
    inputs = json.loads((root / "inputs.json").read_text())
    require(inputs == dict(base=reference["native_sha256"], candidate=clean["native_sha256"],
                           document=digest(doc)), f"Wrong drift inputs in {root}")
    stages = {}
    combined = []
    for stage, count in (("control", 5), ("direct", 10), ("swapped", 10), ("combined", 20)):
        path = root / ("combined.json" if stage == "combined" else stage + "-totals.json")
        if stage == "combined":
            rows = combined
        else:
            if binaries:
                check_power()
                measured = trial.sample(stage, count, 1, noise=stage == "control", reverse=stage == "swapped")
                save(path, measured)
                check_power()
            rows = read_pairs(root / f"{stage}.jsonl", names, count)
            if stage != "control":
                combined.extend(rows)
        result = {key: _summarize(rows, key, 1) for key in names}
        if binaries and stage == "combined":
            save(path, result)
        require(result == json.loads(path.read_text()), f"Inconsistent drift results in {path}")
        stages[stage] = result
    return stages


def review(cases, comparisons):
    issues = []
    for path, rows in cases.items():
        for key, row in rows.items():
            for label in comparisons:
                if row.get(label, {}).get("lost_target"):
                    issues.append(f"{label} / {path} / {key} lost its target in the five fresh samples")
    for label, documents in comparisons.items():
        for path, stages in documents.items():
            for stage in ("direct", "swapped", "combined"):
                for key, row in stages[stage].items():
                    lost = lost_target(Path(path), row["baseline"]["median"], row["candidate"]["median"])
                    if row["gain_pct"] < -10 or lost:
                        reason = "lost target" if lost else "slowdown over 10%"
                        issues.append(f"{label} / {path} / {key} needs investigation ({stage}) "
                                      f"· {reason} · {-row['gain_pct']:+.3f}%")
    return issues


def report(plan, comparisons, issues):
    lines = ["# Clean main drift review", "",
             f"Clean `{plan['clean']}` and accepted `{plan['accepted']}` share tree `{plan['tree']}`. "
             f"Previous main was `{plan['previous']}`.",
             "", "The original five clean samples remain separate. Positive changes mean slower. "
             "Paired changes use ten pairs per placement. The combined column excludes A/A.",
             "", "Manual repeat of all documents requested." if plan["repeat_all"] else "Automatic selection."]
    if plan["additional"]:
        lines.append("Included additional saved checks for " + ", ".join(plan["additional"]) + ".")
    for label, docs in comparisons.items():
        rows = [(path, key, row) for path, cases in plan["cases"].items() for key, row in cases.items()
                if label in row]
        name = "accepted candidate" if label == "accepted" else "previous clean main"
        lines += ["", f"## Against the {name}", "",
                  f"{sum(r[label]['change_pct'] > 0 for _, _, r in rows)} of {len(rows)} medians increased. "
                  f"{sum(r[label]['flagged'] for _, _, r in rows)} triggered investigation. "
                  f"Repeated {len(docs)} document{'s' if len(docs) != 1 else ''}.", "",
                  "| Case | Clean ms | Initial | A/A variation | Direct | Swapped | Combined |",
                  "| --- | ---: | ---: | ---: | ---: | ---: | ---: |"]
        for path, key, row in rows:
            if (not row[label]["flagged"] and key not in plan["primaries"]
                    and Path(path) not in (NOTIFICATION, SCHEMA, PLAIN)):
                continue
            paired = ["—"] * 4
            if path in docs:
                paired = [f"{docs[path]['control'][key]['variation_pct']:.2f}%"]
                paired += [f"{-docs[path][s][key]['gain_pct']:+.2f}%" for s in ("direct", "swapped", "combined")]
            lines.append(f"| `{key}` | {row['clean']['median']*1000:.6f} | "
                         f"{row[label]['change_pct']:+.2f}% | " + " | ".join(paired) + " |")
    lines += ["", "See `initial.json` and `summary.json` for all documents, ranges and sibling cases.", ""]
    if issues:
        lines += ["Investigate before using this baseline. Run a full refresh without suite reuse.", ""]
        lines.extend(f"- {issue}" for issue in issues)
    elif any(comparisons.values()):
        lines.append("No target loss or repeat slowdown over 10% detected. Review A/A variation and both placements.")
    else:
        lines.append("No target loss or slowdown over 10% detected. No paired follow-up was needed.")
    return "\n".join(lines) + "\n"


def diagnose(source, verified, previous, out, *, clean=None, repeat_all=False,
             accepted_pairs=None, previous_pairs=None):
    """Only refresh supplies a fresh build under the measurement lock. Otherwise read saved files."""
    live = clean is not None
    if not live:
        for folder in (source, verified, previous, accepted_pairs, previous_pairs):
            require(folder is None or not out.resolve().is_relative_to(folder.resolve()),
                    "Write diagnostics outside the original evidence")
        clean = json.loads((source / "baseline.json").read_text())
        saved_plan = source / "drift/initial.json"
        if saved_plan.exists():
            repeat_all = repeat_all or json.loads(saved_plan.read_text())["repeat_all"]
    trial, prior, cases = initial(source, verified, previous, clean)
    selected = select(cases, repeat_all)
    additional = []
    if not live:
        # Include additional manual checks even if the initial sample was quiet.
        for label, saved in (("accepted", accepted_pairs), ("previous", previous_pairs)):
            folder = saved or source / "drift" / label
            found = [p for p in cases if (folder / Path(p).stem).is_dir()]
            require(not saved or found, f"No saved {label} comparisons in {folder}")
            for path in found:
                if path not in selected[label]:
                    additional.append(f"{label} / {path}")
                    selected[label].append(path)
    plan = dict(clean=clean["commit"], tree=clean["tree"], accepted=trial["commit"], previous=prior["commit"],
                suite_sha256=clean["suite_sha256"], primaries=trial["primaries"], repeat_all=repeat_all,
                cases=cases, selected=selected, additional=additional)
    out.mkdir(parents=True)
    save(out / "initial.json", plan)
    comparisons = {"accepted": {}, "previous": {}}
    for label, folder, record, saved in (("accepted", verified, trial, accepted_pairs),
                                         ("previous", previous, prior, previous_pairs)):
        root = out / label if live else saved or source / "drift" / label
        for path in selected[label]:
            doc = Path(path)
            print("Checking clean main against", label, doc, flush=True)
            binaries = (folder / "native", source / "native") if live else None
            comparisons[label][path] = compare(root / doc.stem, doc, record, clean, binaries=binaries)
    require(initial(source, verified, previous, clean) == (trial, prior, cases),
            "Drift inputs changed during comparison")
    issues = review(cases, comparisons)
    save(out / "summary.json", dict(comparisons=comparisons, issues=issues))
    (out / "report.md").write_text(report(plan, comparisons, issues))
    print("Review clean main measurements in", out / "report.md", flush=True)
    return not issues
