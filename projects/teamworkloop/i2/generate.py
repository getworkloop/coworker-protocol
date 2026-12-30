"""Embed generated outputs in their existing host documents for native and OCI builds."""
from pathlib import Path
import argparse
import json
import subprocess

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("--compiler", default=here / "target/debug/isograph-test-plugin")
parser.add_argument("--rbel", type=Path, default=here.parents[2] / "coworkers/bin/rbel")
parser.add_argument("--check", action="store_true")
args = parser.parse_args()


def compile_project(project):
    try:
        subprocess.run([args.compiler, "compile"], check=True, cwd=project)
    finally:
        subprocess.run([args.compiler, "stop"], check=True, cwd=project)


def derive(project, managed):
    # The RBel printer quotes strings but keeps literal newlines.
    expression = f"""(do
      (require "projects/teamworkloop/i2/schema.rbel.md")
      (require "projects/cwp-launch/examples/projects/pack.rbel.md")
      (i2/describe--schema
        (record/get (cwp/compose--pack (planning/define--pack {managed})) 'entity_schema)))"""
    sources = subprocess.check_output(
        [args.rbel.resolve(), "--eval", expression], cwd=here.parents[2], text=True
    ).strip()
    decoder = json.JSONDecoder(strict=False)
    assert sources.startswith("(")
    remaining = sources[1:]
    for name in ("graph.iso", "roots.ts"):
        code, end = decoder.raw_decode(remaining)
        (project / "src" / name).write_text(code)
        remaining = remaining[end:].lstrip()
    assert remaining == ")"


def embed(target, name, code):
    original = target.read_text()
    start = f"; Begin generated {name}\n"
    end = f"; End generated {name}"
    assert original.count(start) == original.count(end) == 1
    new = original.split(start)[0] + start + code + "\n" + end + original.split(end)[1]
    if new != original:
        if args.check:
            raise SystemExit(f"{target.name} is stale")
        target.write_text(new)


for name, managed, variable in [("planning", "nil", "query"), ("managed", "t", "operations")]:
    project = here / name
    derive(project, managed)
    compile_project(project)
    value = (project / "src/__isograph/query.rbel").read_text().strip()
    embed(here / "planning/operations.rbel.md", variable, f"(set {variable} '{value})")

for project, name in [(here, "thread source"), (here / "page", "history page"), (here / "sidebar", "sidebar")]:
    compile_project(project)
    for document, module in [("chat", "request"), ("cwr", "response")]:
        code = (project / "src/__isograph" / (module + ".rbel")).read_text().strip()
        embed(here.parent / (document + ".rbel.md"), name, code)
