"""Build a native heap diagnostic from an archived revision without changing any checkout."""

import argparse
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo", type=Path)
    parser.add_argument("revision")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    with tempfile.TemporaryDirectory() as tmp, tempfile.TemporaryFile() as archive:
        subprocess.run(["git", "archive", args.revision], cwd=args.repo, stdout=archive, check=True)
        archive.seek(0)
        with tarfile.open(fileobj=archive, mode="r:") as tar:
            tar.extractall(tmp, filter="data")
        source = Path(tmp) / "coworkers/rbel-bootstrap"
        bootstrap = source / "bootstrap.rs"
        bootstrap.write_text("mod heap_probe;\n" + bootstrap.read_text())
        (source / "heap_probe.rs").write_bytes(Path(__file__).with_name("heap_probe.rs").read_bytes())
        benchmark = source / "benchmark.rs"
        instrumented, count = re.subn(r"^( *)let start = Instant::now\(\);",
                                      r"\1let _heap_interval = crate::heap_probe::Interval::start();\n\g<0>",
                                      benchmark.read_text(), flags=re.MULTILINE)
        if count != 7:
            raise ValueError("benchmark timing boundaries changed")
        benchmark.write_text(instrumented)
        subprocess.run(["sh", source / "build.sh", out], cwd=tmp, check=True)


if __name__ == "__main__":
    main()
