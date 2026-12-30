"""Embed generated outputs in their existing host documents for native and OCI builds."""
from pathlib import Path
import argparse
import subprocess

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("--compiler", default=here / "target/debug/isograph-test-plugin")
parser.add_argument("--check", action="store_true")
args = parser.parse_args()
for project, name in [(here, "thread source"), (here / "page", "history page"), (here / "sidebar", "sidebar")]:
    try:
        subprocess.run([args.compiler, "compile"], check=True, cwd=project)
    finally:
        subprocess.run([args.compiler, "stop"], check=True, cwd=project)
    for document, module in [("chat", "request"), ("cwr", "response")]:
        target = here.parent / (document + ".rbel.md")
        original = target.read_text()
        start = f"; Begin generated {name}\n"
        end = f"; End generated {name}"
        assert original.count(start) == original.count(end) == 1
        code = (project / "src/__isograph" / (module + ".rbel")).read_text().strip()
        new = original.split(start)[0] + start + code + "\n" + end + original.split(end)[1]
        if new != original:
            if args.check:
                raise SystemExit(f"{target.name} is stale")
            target.write_text(new)
