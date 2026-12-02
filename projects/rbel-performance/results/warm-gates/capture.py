import pathlib
import re
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent
source = (root / "areas/rbel/benchmark.rbel.md").read_text()
names = {
    "bel-list-allocation": 900,
    "bel-two-parameter-call": 1200,
    "bel-list-traversal-32": 23,
    "bel-append-eight": 10,
}
blocks = re.findall(r"^```rbel [^\n]+\n.*?^```$", source, flags=re.M | re.S)
for name, calls in names.items():
    fixture = root / f"{name}.rbel.md"
    setup = [block for block in blocks if block.startswith("```rbel code\n")]
    body, = [block for block in blocks if block.startswith(f"```rbel id={name} ")]
    header, contents = body.split("\n", 1)
    header = re.sub(r" calls=\d+", "", header)
    fixture.write_text("\n\n".join([*setup, f"{header} calls={calls}\n{contents}"]) + "\n")
    target = root / (name + ".sample.txt")
    with subprocess.Popen([str(root / "rbel-profile"), "--benchmark", str(fixture)],
                          cwd=root, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as process:
        begin = process.stderr.readline().strip()
        assert begin == f"PROFILE_BEGIN calls={calls}", begin
        sample = subprocess.run(["/usr/bin/sample", str(process.pid), "3", "2", "-file", str(target)],
                                cwd=root, capture_output=True, text=True)
        ended_early = process.poll() is not None
        out, err = process.communicate()
        print(name, "sample status", sample.returncode, "ended early", ended_early, out, err,
              sample.stderr, sep="\n", flush=True)
        if sample.returncode or ended_early or process.returncode or "PROFILE_END" not in err:
            sys.exit(1)
