"""Compile a Bel source bundle to standalone Wasm with guarded native call chains."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from library import generate as generate_library
from link import link
from shapes import generate
from reference import generate as generate_reference

HERE = Path(__file__).resolve().parent
PACKAGE = HERE.parent.parent


def tool(name, override=None, directory=None):
    if override and os.environ.get(override):
        located = shutil.which(os.environ[override])
        if not located:
            raise ValueError(f"{override} does not identify an executable")
        return Path(located)
    if directory and (directory / name).is_file():
        return directory / name
    located = shutil.which(name)
    if located:
        return Path(located)
    raise ValueError(f"cannot find {name}. Supply its path or add it to PATH")


def wasm_linker():
    if os.environ.get("WASM_LD") or shutil.which("wasm-ld"):
        return tool("wasm-ld", "WASM_LD")
    rustc = shutil.which("rustc")
    if rustc:
        sysroot = subprocess.check_output([rustc, "--print", "sysroot"], text=True).strip()
        version = subprocess.check_output([rustc, "-vV"], text=True).splitlines()
        host = next(line.removeprefix("host: ") for line in version if line.startswith("host: "))
        return tool("wasm-ld", directory=Path(sysroot) / "lib/rustlib" / host / "bin/gcc-ld")
    raise ValueError("set WASM_LD to wasm-ld, or include rustc in PATH")


def compile_runtime(reader, work, wabt, compiler, sources):
    generate_reference(work / "reference.inc")
    definitions = generate_library(compiler, sources, work / "library.inc")
    generate(json.loads(reader), work / "bodies.inc")
    obj, native, native_wat = work / "runtime.o", work / "runtime.wasm", work / "runtime.wat"
    subprocess.run([tool("clang", "CLANG"), "--target=wasm32-unknown-unknown", "-O2",
                    "-ffreestanding", "-fno-builtin", "-fno-strict-aliasing", "-I", work,
                    "-c", HERE / "runtime.c", "-o", obj], check=True)
    subprocess.run([wasm_linker(), "--no-entry", "--allow-undefined", "--export=region_run",
                    "--export=notify_write", "--export=local_write", "--export=note_new",
                    "--export=num_public", "--export=num_write", "--export=num_reset",
                    "--export=note_effect", "--export=on_task", "-z", "stack-size=524288",
                    obj, "-o", native], check=True)
    subprocess.run([tool("wasm2wat", "WASM2WAT", wabt), "--generate-names", native, "-o", native_wat],
                   check=True)
    return native_wat.read_text(), definitions


def build(source, output, compiler, sources):
    bundle = compiler.resolve().parent.parent
    if output.suffix != ".wasm" or output == source or output.is_relative_to(bundle):
        raise ValueError("choose a .wasm output outside the compiler bundle")
    wabt = Path(os.environ.get("WABT_BIN", PACKAGE / "target/bel-wasm-tools/node_modules/wabt/bin"))
    assembler = tool("wat2wasm", "WAT2WASM", wabt)
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="rbel-call-chains-", dir=output.parent) as tmp:
        work = Path(tmp)
        wat, wasm = work / "program.wat", work / "program.wasm"
        subprocess.run([compiler, "emit", source, "-o", wat], check=True)
        program = wat.read_text()
        if "(func $step-u-bf-step " in program:
            reader = subprocess.check_output([compiler, "read", source])
            wat.write_text(link(program, *compile_runtime(reader, work, wabt, compiler, sources)))
        subprocess.run([assembler, "--enable-multi-memory", wat, "-o", wasm], check=True)
        os.replace(wasm, output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("-o", "--output", type=Path, required=True)
    parser.add_argument("--rbel", type=Path, default=PACKAGE / "target/rbel-wasm-bootstrap/bin/rbel")
    parser.add_argument("--kernel-sources", type=Path, default=PACKAGE / "implementation/native/wasm/command",
                        help="Bel sources compiled into the bootstrap evaluator")
    args = parser.parse_args()
    # The reader encodes the top-level list as a nested JSON pair spine.
    sys.setrecursionlimit(10000)
    try:
        build(args.source.resolve(strict=True), args.output.resolve(), args.rbel.resolve(strict=True),
              args.kernel_sources.resolve(strict=True))
    except (OSError, ValueError, IndexError, RecursionError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"{parser.prog}: {error}\n")


if __name__ == "__main__":
    main()
