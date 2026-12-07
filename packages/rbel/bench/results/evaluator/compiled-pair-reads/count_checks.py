"""Count guest pair validations during the first public call using separate Wasm binaries."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("measurements", type=Path)
    args = parser.parse_args()
    pkg, folder = args.package.resolve(), args.measurements.resolve()
    tools = Path(os.environ.get("WABT_BIN", pkg / "target/bel-wasm-tools/node_modules/wabt/bin"))
    counts = {}
    with tempfile.TemporaryDirectory() as work:
        wat, wasm = Path(work) / "count.wat", Path(work) / "count.wasm"
        for name in ("swap", "power"):
            counts[name] = {}
            for label in ("baseline", "candidate"):
                src = folder / f"{name}-{label}.wasm"
                subprocess.run([tools / "wasm2wat", "--generate-names", "--enable-multi-memory",
                                src, "-o", wat], check=True)
                code = wat.read_text()
                target = re.search(r'\(export "pair_valid" \(func (\$[^)]+)\)\)', code)[1]
                pos = re.search(r"^  \(func " + re.escape(target) + r" [^\n]*\n(?=    local.get)",
                                code, re.M).end()
                code = code[:pos] + ("    global.get $count-pairs\n    i32.const 1\n"
                                     "    i32.add\n    global.set $count-pairs\n") + code[pos:]
                code = code.replace("(module\n", '(module\n  (global $count-pairs (export "pair_checks") '
                                    '(mut i32) (i32.const 0))\n', 1)
                wat.write_text(code)
                subprocess.run([tools / "wat2wasm", "--enable-multi-memory", wat, "-o", wasm], check=True)
                row = json.loads(subprocess.check_output(["node", HERE / "first.mjs", pkg, wasm, name]))
                counts[name][label] = row["checks"]
    print(json.dumps(counts, indent=2))


if __name__ == "__main__":
    main()
