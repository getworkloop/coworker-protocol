"""Score isolated regressions against the same catalog and policy as a PR."""
import argparse
import json
import os
from pathlib import Path

from prepare import candidate_catalog
from shadow import MODEL, decide, predict, select


def fixtures(catalog):
    native = {}
    for case in catalog:
        line = case["example"].splitlines()[0]
        if line.startswith('(rust/test "'):
            native[line.split('"')[1]] = case["ref"]
    rows = []
    seen = set()
    for line in Path(__file__).with_name("regressions.jsonl").read_text().splitlines():
        item = json.loads(line)
        witness = native[item["witness"]]
        if witness in seen or not item["diff"].startswith("diff --git "):
            raise ValueError("Expected distinct regression witnesses and Git diffs")
        seen.add(witness)
        rows.append((item["case"], item["diff"], witness))
    if len(rows) != 30 or len({name for name, _, _ in rows}) != len(rows):
        raise ValueError("Expected 30 different regressions")
    return rows


def evaluate(catalog, diff, witness, send):
    refs = sorted(case["ref"] for case in catalog)
    plan = predict(diff, refs, send, catalog)
    selected = select(refs, plan)
    if plan["fallback"] or len(plan["choices"]) != len(refs):
        outcome = "fallback"
    elif len(selected) == len(refs):
        outcome = "full"
    elif witness in selected:
        outcome = "kept"
    else:
        outcome = "skipped"
    return dict(outcome=outcome, selected=len(selected), cost=plan["cost"],
                seconds=plan["seconds"], witness=witness)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--live", action="store_true")
    args = parser.parse_args()
    catalog = candidate_catalog("HEAD")
    cases = fixtures(catalog)
    print(f"{MODEL}, {len(catalog)} tests, {len(cases)} regression cases")
    if not args.live:
        print("Validated fixtures offline. No predictions requested.")
        return
    if not os.getenv("OPENROUTER_API_KEY"):
        raise SystemExit("Live scoring unavailable")
    counts = dict(kept=0, skipped=0, full=0, fallback=0)
    for name, diff, witness in cases:
        row = evaluate(catalog, diff, witness, decide)
        print("JEV_BENCHMARK", json.dumps(dict(case=name, **row)), flush=True)
        counts[row["outcome"]] += 1
    message = "Known failing tests in synthetic changes — " + ", ".join(
        f"{count} {key}" for key, count in counts.items())
    print(message)
    if os.getenv("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as f:
            print(message, file=f)
    if counts["fallback"]:
        raise SystemExit("Incomplete benchmark. Fallback is excluded from accuracy.")


if __name__ == "__main__":
    main()
