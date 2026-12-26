"""Run with the shared RBel lock from the repo root. Synthetic inputs only."""

from pathlib import Path
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

host = Path(sys.argv[1]).resolve()
mode = sys.argv[2]
meter = "heap" in sys.argv
os.environ["DYLD_LIBRARY_PATH"] = str(host.parent)


def expired(*_):
    raise TimeoutError


signal.signal(signal.SIGALRM, expired)


def mark(kind):
    return f'(rbel/capability "meter" "{kind}")' if meter else ""


def doc(op, x):
    ops = {
        "noop": "x",
        "div": "(/ x 2)",
        "mod": "(mod x 7)",
        "add-counts": "(+ (length payload) (length payload))",
        "sub-counts": "(- (length payload) (length payload))",
        "le-counts": "(if (<= (length payload) (length payload)) 1 0)",
        "ge-counts": "(if (>= (length payload) (length payload)) 1 0)",
        "repeat-only": "(do (repeat 32 (set x x)) x)",
        "unrolled": "(do " + "(set x (+ x 1)) " * 32 + "x)",
        "counter": "(do (repeat 32 (set x (+ x 1))) x)",
        "datum": '(rbel/capability "read-datum" digits)',
        "wire": '(rbel/capability "read-value" digits)',
        "wire-json": '(json/decode (std/json/encode (as-integer (rbel/capability "read-value" digits)) (list (std/json/schema/types/integer))))',
        "json": "(json/decode digits)",
        "decimal": "(rbel/integer/from-text digits)",
        "log-codec": "(log/decode--entry (log/encode--entry x))",
        "sqlite": '(let old pos (set pos (log/append "log" pos x)) (let (p v) (log/read "log" old) (unless (= p pos) (error \'wrong-position)) v))',
        "count": "(length payload)",
        "count-next": "(+ 1 (length payload))",
        "discard": '(do (repeat 8 (set recent-value (rbel/capability "read-value" digits))) recent-value)',
        "keep": '(do (repeat 8 (set recent-value (rbel/capability "read-value" digits) history (prepend history recent-value))) recent-value)',
        "clear": "(do (set history nil recent-value nil) x)",
    }
    payload = (
        "x" * x
        if (op.startswith("count-") or op == "count" or op.endswith("-counts"))
        else "x"
    )
    expression = ops[op]
    if mode == "retention":
        copies = 1 if x >= 65535 else 8
        expression = expression.replace("(repeat 8 ", f"(repeat {copies} ")
        expected_length = 17 * copies if op == "keep" else 0
        ops["clear"] = (
            f"(do (unless (= (length history) {expected_length}) (error 'retention-count)) (set history nil recent-value nil) x)"
        )
        expression = f"""(if (= line (append "clear" (list \\lf))) {ops["clear"]} {expression})"""
    return f'''@@@rbel code
(namespace nil)
(define-function as-integer (v) (if (integer? v) v (rbel/integer/from-text (second v))))
(define-function emit-line (v)
  (rbel/write-text v rbel/stdout)
  (rbel/write-text (list \\lf) rbel/stdout))
(bel/with (digits "{x}" x (rbel/integer/from-text "{x}") pos 0 history nil recent-value nil payload "{payload}")
(emit-line "ready")
{mark("begin") if mode == "retention" else ""}
(bel/whilet line (rbel/read-line rbel/stdin)
    {mark("begin") if mode != "retention" else ""}
    (let result {expression}
      {mark("end") if mode != "retention" else ""}
      (emit-line (rbel/integer/to-text (as-integer result))))
    {mark("end") if mode == "retention" else ""}
    {mark("begin") if mode == "retention" else ""}))
@@@
'''.replace("@@@", chr(96) * 3)


def cases():
    if mode == "retention":
        return [
            (o, x)
            for x in (128, 4096, 65535, 65536)
            for o in ("noop", "discard", "keep")
        ]
    if mode == "inputs":
        return [
            (o, x)
            for x in (999, 1000, 4096, 65535, 65536, 9007199254740993)
            for o in ("datum", "wire", "json")
        ]
    if mode == "scalar":
        return (
            [
                (o, x)
                for o in ("add-counts", "sub-counts", "le-counts", "ge-counts")
                for x in (32, 2047, 2048, 2049, 3100)
            ]
            + [("div", x) for x in (32, 512, 998, 1000)]
            + [("mod", x) for x in (128, 129, 998, 1000)]
            + [("wire", x) for x in (-65536, -65535, -1, 0)]
        )
    if mode == "controls":
        return [(op, x) for x in (0, 65536) for op in ("repeat-only", "unrolled")]
    if mode == "loops":
        return [("counter", x) for x in (0, 960, 3072, 4070, 65504, 65536, 100000)]
    if mode == "smoke":
        return [
            (o, 32)
            for o in (
                "noop",
                "wire",
                "wire-json",
                "json",
                "decimal",
                "log-codec",
                "sqlite",
                "count",
                "count-next",
                "counter",
            )
        ]
    if mode != "grid":
        raise ValueError(mode)
    return [
        (o, x)
        for x in (
            32,
            128,
            129,
            998,
            999,
            1000,
            2048,
            3100,
            4095,
            4096,
            4097,
            32768,
            65534,
            65535,
            65536,
            65537,
            100000,
            9007199254740993,
        )
        for o in ("noop", "wire", "wire-json", "json", "decimal", "log-codec", "sqlite")
    ] + [
        (o, x)
        for x in (128, 1776, 2048, 4093, 4094, 4096, 4097)
        for o in ("count", "count-next")
    ]


def run(i, case):
    op, x = case
    with tempfile.TemporaryDirectory(dir="tmp") as d:
        src = Path(d) / "probe.rbel.md"
        src.write_text(doc(op, x))
        db = Path(d) / "probe.db" if op == "sqlite" else ":memory:"
        with subprocess.Popen(
            [host, db, src],
            text=True,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as p:
            try:
                signal.alarm(12)
                if p.stdout.readline().strip() != "ready":
                    raise RuntimeError(p.stderr.readline())
                count = {
                    "loops": 32,
                    "controls": 32,
                    "retention": 18,
                    "grid": 2,
                    "scalar": 1,
                    "inputs": 2,
                    "smoke": 1,
                }[mode]
                for batch in range(1, count + 1):
                    clear = mode == "retention" and batch == count
                    expected = (
                        x
                        + (op == "count-next")
                        + (32 * batch if op in ("counter", "unrolled") else 0)
                    )
                    expected = {
                        "div": x // 2,
                        "mod": x % 7,
                        "add-counts": 2 * x,
                        "sub-counts": 0,
                        "le-counts": 1,
                        "ge-counts": 1,
                    }.get(op, expected)
                    signal.setitimer(signal.ITIMER_REAL, 1)
                    t = time.monotonic()
                    print("clear" if clear else "go", file=p.stdin, flush=True)
                    got = p.stdout.readline().strip()
                    ms = round((time.monotonic() - t) * 1000, 3)
                    if got != str(expected):
                        # A live host may be waiting for another request with
                        # stderr open. Reading it here can mask a bad reply.
                        raise RuntimeError((case, batch, "expected", expected, "got", got))
                    calls = requested = live = "-"
                    if meter:
                        report = p.stderr.readline()
                        m = re.fullmatch(
                            r"heap-interval calls=(\d+) requested_bytes=(\d+) live_delta=(-?\d+)\n",
                            report,
                        )
                        if not m:
                            raise RuntimeError(report)
                        calls, requested, live = m.groups()
                    print(
                        i,
                        op,
                        x,
                        "clear" if clear else batch,
                        ms if not meter else "-",
                        calls,
                        requested,
                        live,
                        "ok",
                        sep="\t",
                        flush=True,
                    )
            except TimeoutError:
                if "batch" not in locals():
                    raise
                print(
                    i, op, x, batch, "-", "-", "-", "-", "timeout", sep="\t", flush=True
                )
            finally:
                signal.alarm(0)
                p.kill()
                p.wait()


if mode == "inputs":
    subprocess.run(
        [host, ":memory:", Path(__file__).with_name("wire.rbel.md")],
        check=True,
        timeout=12,
        stdout=subprocess.DEVNULL,
    )


print(
    "pass", "op", "x", "batch", "ms", "calls", "requested", "live", "status", sep="\t"
)
rows = cases()
for i in [1] if mode == "smoke" else [1, 2, 3]:
    for case in rows if i != 2 else reversed(rows):
        run(i, case)
