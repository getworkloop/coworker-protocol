"""Generate code from this program's literal call sites and a compiler-owned library."""

import gzip
import json
import os
from pathlib import Path
import subprocess

from emit import generate
from shapes import Dotted, unpack_pairs
from sites import literal_sites

HERE = Path(__file__).resolve().parent


def compile_closed_calls(reader, work):
    settings = json.loads((HERE / "closed-settings.json").read_text())
    package = Path(settings["package"])
    reference = HERE / "library-reference.json.gz"
    roots = json.loads(gzip.decompress(reference.read_bytes()))["roots"]
    sites = literal_sites(reader, roots, unpack_pairs, Dotted)
    plans = {"results": []}
    if sites:
        input_path, plan_path = work / "sites.json", work / "plans.json"
        input_path.write_text(json.dumps(sites))
        subprocess.run(["node", HERE / "partial.mjs", package, HERE / "oracle.wasm",
                        input_path, reference, plan_path, str(settings["depth"]),
                        str(settings["budget"])], check=True)
        plans = json.loads(plan_path.read_text())
    generate(plans, work / "partial.inc")
    # Optional diagnostics live with the caller. Avoid leaking program data into
    # the target module or overwriting a report from an independent compilation.
    report = os.environ.get("RBEL_CLOSED_REPORT")
    if report:
        with Path(report).open("x") as output:
            json.dump({"sites": len(sites), "trials": plans.get("trials", 0),
                       "compiled": [{"name": r["name"], **r["compile"],
                                     "branches": len(r["decisions"]), "outputs": len(r["leaves"])}
                                    for r in plans["results"] if r["leaves"] and r["decisions"]],
                       "skipped": plans.get("skipped", [])}, output, indent=2)
            output.write("\n")
