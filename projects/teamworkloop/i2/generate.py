"""Embed both outputs in their existing host documents for native and OCI builds."""
from pathlib import Path
import argparse
import subprocess

here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("--compiler", default=here / "target/debug/isograph-test-plugin")
parser.add_argument("--check", action="store_true")
args = parser.parse_args()
try:
    subprocess.run([args.compiler, "compile"], check=True, cwd=here)
finally:
    subprocess.run([args.compiler, "stop"], check=True, cwd=here)
for document, module in [("chat", "request"), ("cwr", "threadSource")]:
    target = here.parent / (document + ".rbel.md")
    original = target.read_text()
    start = "; Begin generated thread source\n"
    end = "; End generated thread source"
    assert original.count(start) == original.count(end) == 1
    code = (here / "src/__isograph" / (module + ".rbel")).read_text().strip()
    new = original.split(start)[0] + start + code + "\n" + end + original.split(end)[1]
    if new != original:
        if args.check:
            raise SystemExit(f"{target.name} is stale")
        target.write_text(new)
