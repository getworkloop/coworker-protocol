"""Render the checked-in CI files or check them without writing."""
import argparse
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
TEMPLATE = ROOT / "config/rbel-tests.yml.in"


def render(raw):
    names = json.loads(raw)
    jobs = names["jobs"]
    labels = {"workflow": names["workflow"], **jobs}
    template = TEMPLATE.read_text()
    slots = re.findall(r"@([a-z-]+)@", template)
    if (sorted(slots) != sorted(labels) or "native-tests" not in jobs
            or "workflow" in jobs or "name: @workflow@" not in template
            or any(f"  {key}:\n    name: @{key}@" not in template for key in jobs)):
        raise SystemExit("Match config/ci.rbel.md job IDs to config/rbel-tests.yml.in")
    if len(set(jobs.values())) != len(jobs):
        raise SystemExit("Duplicate job name in config/ci.rbel.md")
    for name in labels.values():
        if not name.strip() or not name.isprintable() or "${{" in name:
            raise SystemExit(f"Invalid literal CI name in config/ci.rbel.md: {name!r}")
    workflow = re.sub(r"@([a-z-]+)@", lambda m: json.dumps(labels[m[1]], ensure_ascii=False), template)
    return {"infra/github/ci.json": raw, ".github/workflows/rbel-tests.yml": workflow.encode()}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("generate", "check"))
    parser.add_argument("names")
    args = parser.parse_args()
    stale = []
    for path, content in render((args.names + "\n").encode()).items():
        output = ROOT / path
        if args.mode == "generate":
            output.write_bytes(content)
        elif not output.exists() or output.read_bytes() != content:
            stale.append(path)
    if stale:
        raise SystemExit("Stale: " + ", ".join(stale) +
                         ". See config/ci.rbel.md and rerun without --check.")
