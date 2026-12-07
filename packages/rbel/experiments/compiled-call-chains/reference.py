"""Generate exact graph comparisons for the published Bel library used by the numeric compiler."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
REFERENCE = HERE / "library-reference.json.gz"
DIGEST = "45873a0f9da26bc4c603167258e14fd7336e4145d1d7010a4a00c472848aa4f2"
SYMBOLS = {
    "virfns": "VIRFNS",
    "xar": "XAR", "d": "LOC_D", "coin": "COIN", "xdr": "XDR", "<=": "LE", ">=": "GE",
    "let": "LET", "with": "WITH", "withs": "WITHS", "fn": "FN", "do": "DO",
    "scope": "SCOPE", "list": "LIST",
    "+": "ADD", "-": "SUB", "*": "MUL", "/": "DIV", "=": "EQ", "<": "LT", ">": "GT",
    "int": "INT", "whole": "WHOLE", "pint": "PINT", "pair": "PAIR", "i1": "ONE",
    "car": "CAR", "cdr": "CDR", "id": "ID", "no": "NO", "vmark": "MARK",
    "num": "NUM", "inc": "INC", "dec": "DEC", "ins": "INS", "outs": "OUTS",
    "lock": "LOCK", "err": "ERR", "bquote": "BQUOTE", "comma": "COMMA",
    "comma-at": "SPLICEAT", "splice": "SPLICE", "spa": "SPA", "spd": "SPD",
    "append": "APPEND", "cons": "CONS",
}


def spelling_hash(text):
    value = 2166136261
    for byte in text.encode("ascii"):
        value = ((value ^ byte) * 16777619) & 0xffffffff
    return value


def generate(destination):
    raw = gzip.decompress(REFERENCE.read_bytes())
    if hashlib.sha256(raw).hexdigest() != DIGEST:
        raise ValueError("the checked library differs from its audited reference")
    graph = json.loads(raw)
    words, roots = graph["symbols"], graph["roots"]
    table = [-1] * 1024
    for index, word in enumerate(words):
        slot = spelling_hash(word) % len(table)
        while table[slot] >= 0:
            slot = (slot + 1) % len(table)
        table[slot] = index
    lines = [f"#define SR_COUNT {len(words)}", f'#define SR_PAIRS {len(graph["pairs"])}',
             f'#define SR_TEMPLATES {len(graph["templates"])}',
             "#define REF_WORLD 2147483647", "#define REF_ABSENT 2147483646"]
    for name, tag in SYMBOLS.items():
        lines.append(f"#define SR_{tag} {words.index(name)}")

    def array(ctype, name, values):
        lines.append(f"static const {ctype} {name}[]={{" + ",".join(values) + "};")

    array("char *const", "sr_names", map(json.dumps, words))
    array("short", "sr_lookup", map(str, table))
    array("V", "sr_roots", (str(roots.get(word, "REF_ABSENT")) for word in words))
    for name, edges in [("sr_edges", graph["pairs"]), ("sr_templates", graph["templates"])]:
        array("RefEdge", name, ("{%s,%s}" % tuple(edge) for edge in edges))
    destination.write_text("\n".join(lines) + "\n")


def verify(package):
    # Rebuild an isolated, ordinary library with no benchmark or optimized backend.
    from link import globals_in
    compiler = package / "target/rbel-wasm-bootstrap/bin/rbel"
    tools = package / "target/bel-wasm-tools/node_modules/wabt/bin"
    assembler = Path(os.environ.get("WABT_BIN", tools)) / "wat2wasm"
    with tempfile.TemporaryDirectory(prefix="rbel-reference-") as directory:
        work = Path(directory)
        (work / "literate").symlink_to(package / "literate", target_is_directory=True)
        source = work / "reference.rbel"
        source.write_text('(import "literate/bel.rbel.md")\n(def read-world () globe)\n')
        wat = work / "reference.wat"
        wasm = work / "reference.wasm"
        subprocess.run([compiler, "emit", source, "-o", wat], check=True)
        program = wat.read_text()
        world = globals_in(program, "bw-instance", r"global.get \$(literal-[^ )]*_u-bw-instance)")[0]
        close = program.rindex(")")
        probe = f'(func (export "guest_context")(result i32)(i32.load(i32.load(global.get ${world}))))'
        wat.write_text(program[:close] + probe + program[close:])
        subprocess.run([assembler, wat, "-o", wasm], check=True)
        return subprocess.check_output(["node", HERE / "capture-reference.mjs", wasm,
                                        package / "literate/wasm-values.mjs"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Compare the recorded graph to an ordinary Bel world.")
    parser.add_argument("--package", type=Path, default=HERE.parents[1])
    args = parser.parse_args()
    captured = verify(args.package.resolve())
    if captured != gzip.decompress(REFERENCE.read_bytes()):
        parser.exit(1, "the live library graph differs from the recorded graph\n")
    print(f"Matched all {len(json.loads(captured)['pairs'])} reference pairs.")
