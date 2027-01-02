"""Check the JSON decoder and evaluator from the repo root using prebuilt binaries."""
import errno
import fcntl
import json
import math
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import sys
import termios
import time

from .common import BOOTSTRAP, PROJECT, digest, require, run, save

RESULTS = PROJECT / "results"
PARAMETERS = RESULTS / "json-parallel/parameters"
REFERENCE = Path("projects/bel-source-completion")
FOCUSED = {
    "dispatch_tail": 3,
    "literal_dispatch_probe_tests": 3,
    "compiled_plain_closure_binding_tests": 5,
    "evaluator_helpers_are_reached_with_checked_results": 1,
    "closure_regions::tests": 41,
    "library::tests": 13,
}
DISABLED = {
    "trailing_optionals_preserve_order_identity_and_fallback": 1,
    "trailing_optionals_leave_pending_threads_in_control": 1,
    "trailing_optionals_observe_live_defaults_and_argument_count": 1,
    "leading_type_handoff_preserves_errors_and_predicate_effects": 1,
}
EXAMPLES = {
    "json-decode-2026-12-10/correctness": 16,
    "json-binding-fix-2026-12-10/regression": 2,
    "json-callbacks/callbacks": 5,
    "integer-hill-climb/optional-binding-checks": 6,
}
PROMPT = re.compile(rb"\x1b\[(?:J|2K)rbel (?:example|code|md)> \Z")
ANSI = re.compile(rb"\x1b\[[0-9;?<>]*[A-Za-z~]")


def rust_count(log, filters):
    tests = re.findall(r"^test (\S+) \.\.\. ok$", log, re.M)
    summary = re.search(r"^test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured;", log, re.M)
    require(summary and int(summary[1]) == len(tests) == len(set(tests)), "Incomplete Rust test output")
    for pattern, minimum in filters.items():
        require(sum(pattern in test for test in tests) >= minimum, f"Missing tests for {pattern}")
    return len(tests)


def rust_preflight(out, filters, tests=None):
    """Fail before native and Wasm compilation if a targeted regression is still present."""
    require(filters and all(re.fullmatch(r"[\w:]+", name) for name in filters),
            "Expected Rust test names or module filters")
    if tests is None:
        tests = out / "tests"
        run(out / "test-build.log", BOOTSTRAP / "build.sh", tests, "--test")
    before = digest(tests)
    text = capture(out / "preflight.log", tests.absolute(), *filters)
    count = rust_count(text, dict.fromkeys(filters, 1))
    require(digest(tests) == before, "Test binary changed during preflight")
    result = dict(filters=filters, passed=count, tests_sha256=before)
    save(out / "preflight.json", result)
    return result


def capture(path, *argv):
    print("Running", *argv, flush=True)
    with path.open("x") as log, path.with_suffix(".err").open("x") as errors:
        subprocess.run(argv, stdout=log, stderr=errors, check=True)
    return path.read_text()


def check_examples(doc, text, count):
    ids = re.findall(r"^```rbel\b(?=[^\n]*\bexample\b)[^\n]*\bid=(\S+)", doc, re.M)
    require(len(ids) == len(set(ids)) == count, f"Expected {count} checked example IDs")
    seen = []
    for line in text.splitlines():
        name, value = line.split()
        seconds = float(value)
        require(math.isfinite(seconds) and seconds > 0, f"Invalid result {line}")
        seen.append(name)
    require(seen == ids, f"Unexpected checked examples {seen}, expected {ids}")


def ci_checks(candidate, out):
    # check-streams.py uses assertions, and check-library.py can be filtered.
    require(not os.getenv("PYTHONOPTIMIZE") and "RBEL_CHECK_CASE" not in os.environ,
            "Run CI with Python assertions enabled and all reference cases selected")
    for name, directory, pattern, minimum in [
        ("compiler", BOOTSTRAP, "test_compile_bel.py", 6),
        ("compare", REFERENCE, "test_compare*.py", 10),
    ]:
        log = out / f"{name}.log"
        run(log, sys.executable, "-B", "-m", "unittest", "discover", "-s", directory, "-p", pattern)
        result = re.search(r"Ran (\d+) tests in .*\n\nOK\s*\Z", log.read_text())
        require(result and int(result[1]) >= minimum, f"Missing unit tests in {log}")
    for name, evidence in [
        ("source", "matches its recorded digest"),
        ("public-bindings", "Checked 94 defaults, 295 Bel names and 249 retired spellings."),
        ("library", "queue-complex"),
        ("streams", "Passed bit and stream lifecycle checks"),
    ]:
        log = out / f"check-{name}.log"
        args = [] if name == "source" else [candidate]
        run(log, sys.executable, "-B", REFERENCE / f"check-{name}.py", *args)
        text = log.read_text()
        require(evidence in text, f"Incomplete reference check in {log}")
        if name == "source":
            require("353 of 353 original forms" in text, "Incomplete reference source check")
        if name == "library":
            require(len(set(text.splitlines())) >= 61, "Missing reference library cases")


def check_parity(actual, expected, count):
    rows = [json.loads(line) for line in actual.splitlines()]
    reference = [json.loads(line) for line in expected.splitlines()]
    require(len(rows) == len({row["expression"] for row in rows}) == count,
            f"Expected {count} distinct CLI cases, saw {len(rows)} rows")
    require(rows == reference, "CLI results differ from the checked expressions and outputs")
    return len(rows)


def parity(out, script, name, count, *binaries):
    # Use the original per-expression timeouts and isolation, then check the full
    # record so even an identical regression in all executables is visible.
    path = out / f"{name}.jsonl"
    actual = capture(path, sys.executable, "-B", script / "parity.py", *binaries)
    return check_parity(actual, (PARAMETERS / path.name).read_text(), count)


def read_terminal(master, log, *, drain=False):
    """Read to a complete prompt, or through EOF after Ctrl-D, including on Linux."""
    deadline = time.monotonic() + (10 if drain else 40)
    data = bytearray()
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([master], [], [], remaining)[0]:
            raise TimeoutError(f"REPL stalled near {data[-300:]!r}")
        try:
            part = os.read(master, 65536)
        except OSError as exc:
            if exc.errno != errno.EIO:
                raise
            part = b""
        if not part:
            require(drain, f"REPL exited before a complete prompt near {data[-300:]!r}")
            break
        log.write(part)
        data.extend(part)
        if not drain and PROMPT.search(data):
            break
    # The REPL erases its temporary progress prompt before writing the result.
    data = data.replace(b"?> \r\x1b[2K", b"")
    return ANSI.sub(b"", data).decode().replace("\r", "")


def check_rendered(text, expected):
    lines = text.splitlines()
    results = [line for line in lines if line.startswith("=> ")]
    require(results == [expected] and lines[-2:-1] == [expected] and "err> " not in text,
            f"Expected exactly {expected!r}, got {text[-400:]!r}")


def terminal_session(binary, cases, path):
    with path.open("xb") as log:
        master, slave = pty.openpty()
        proc = None
        try:
            with os.fdopen(slave, "r+b", buffering=0) as child_tty:
                fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
                proc = subprocess.Popen([binary], stdin=child_tty, stdout=child_tty, stderr=child_tty,
                                        start_new_session=True)
            read_terminal(master, log)
            transcript = []
            for expression, expected in cases:
                data = b"\x1b[200~" + expression.encode() + b"\n\x1b[201~\r"
                require(os.write(master, data) == len(data), "Incomplete REPL submission")
                text = read_terminal(master, log)
                check_rendered(text, expected)
                transcript.append(text)
            os.write(master, b"\x04")
            tail = read_terminal(master, log, drain=True)
            require(proc.wait(timeout=2) == 0 and "err> " not in tail and "=> " not in tail,
                    f"Unexpected REPL exit in {path}")
            return transcript, tail
        finally:
            if proc is not None and proc.poll() is None:
                proc.kill()
                proc.wait()
            os.close(master)


def terminal_checks(base, candidate, out):
    fixture = (PARAMETERS / "repl.txt").read_text()
    lines = fixture.splitlines()
    cases = list(zip(lines[::2], lines[1::2]))
    require(len(lines) == 22 and len(set(lines[::2])) == 11 and
            all(expr and expected.startswith("=> ") for expr, expected in cases),
            "Expected eleven checked terminal submissions")
    # Some stty versions emit a diagnostic on restoring a disposable PTY.
    # Compare the shutdown output too, separate from the submitted results.
    before, base_tail = terminal_session(base, cases, out / "base.pty")
    after, trial_tail = terminal_session(candidate, cases, out / "candidate.pty")
    require(len(after) == len(cases) and before == after and base_tail == trial_tail,
            f"Terminal transcripts differ in {out}")
    with (out / "repl.txt").open("x") as log:
        for (expr, _), reply in zip(cases, after):
            print(expr, reply.splitlines()[-2], sep="\n", file=log)
    return len(after)


def rust_checks(tests: Path, out: Path) -> dict:
    require("RBEL_AOT_DISABLE" not in os.environ, "Native checks require default AOT")
    tests = tests.absolute()
    out.mkdir(parents=True)
    # A diagnostic can arrive between libtest's "ok" and its newline.
    focused = rust_count(capture(out / "focus.log", tests, *FOCUSED), FOCUSED)
    text = capture(out / "disabled.log", "env", "RBEL_AOT_DISABLE=1", tests, *DISABLED)
    disabled = rust_count(text, DISABLED)
    return dict(focused=focused, disabled=disabled)


def native_checks(base: Path, candidate: Path, out: Path) -> dict:
    base, candidate = base.absolute(), candidate.absolute()
    out.mkdir(parents=True)
    for spec, count in EXAMPLES.items():
        doc = RESULTS / f"{spec}.rbel.md"
        text = capture(out / f"{doc.parent.name}.out", candidate, "--benchmark", doc)
        check_examples(doc.read_text(), text, count)
    cli = parity(out, PARAMETERS, "dispatch-checks", 35, base, candidate)
    submissions = terminal_checks(base, candidate, out)
    ci_checks(candidate, out)
    return dict(examples=sum(EXAMPLES.values()), cli=cli, pty=submissions, ci=6)


def wasm_checks(base: Path, candidate: Path, wasm: Path, out: Path) -> dict:
    require("RBEL_AOT_DISABLE" not in os.environ, "Parity checks require default AOT")
    out.mkdir(parents=True)
    binaries = (base.absolute(), candidate.absolute(), wasm.absolute())
    groups = {
        "json": parity(out, RESULTS / "json-regions", "json-parity", 12, *binaries),
        "arithmetic": parity(out, RESULTS / "json-unary", "behavior", 18, *binaries),
        "dispatch": parity(out, PARAMETERS, "dispatch-checks", 35, *binaries),
    }
    return {"cli": sum(groups.values()), **groups}
