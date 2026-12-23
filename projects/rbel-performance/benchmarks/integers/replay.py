"""Saved-thread replay with a scripted provider. Run via regression.py."""

import json
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

import re
import tempfile

host = Path(sys.argv[1]).resolve()
meter = "heap" in sys.argv
adapter = Path("areas/cwr/adapters/codex-hosted.rbel.md")
work = tempfile.TemporaryDirectory(dir="tmp")
if meter:
    text = adapter.read_text()
    old = '(emit "result" (serve-delivery (rbel/capability "read-value" line)))'
    assert text.count(old) == 1
    adapter = Path(work.name) / "meter.rbel.md"
    adapter.write_text(
        text.replace(
            old,
            """(do
    (rbel/capability "meter" "begin")
    (let delivery (rbel/capability "read-value" line)
      (rbel/capability "meter" "end")
      (rbel/capability "meter" "begin")
      (let reply (serve-delivery delivery)
        (rbel/capability "meter" "end")
        (emit "result" reply))))""",
        )
    )

clock = time.monotonic


def alarm(*_):
    raise TimeoutError


signal.signal(signal.SIGALRM, alarm)


def run(i, x, y, n=0):

    def label(j):
        return f"row-{j - x + n:03}"

    messages = " ".join(
        f'("alice" "{label(j)}" "" ("room" "message" {j}) null 0 ())'
        for j in range(x - n, x)
    )
    injected = cursor = 0
    assert x > y > 0
    checkpoint = f'("fixture" {y} "cwr" "saved")'
    line = f'(object ("checkpoint" {checkpoint}) ("cwd" "/tmp") ("writable" false) ("model" "") ("room" 1) ("source" {x}) ("instructions" "hi") ("messages" ({messages})) ("current" ("alice" "hello" "" null null 0 ())) ("parent" ()) ("actions" false))'
    start = clock()
    p = subprocess.Popen(
        [host, ":memory:", adapter],
        env=dict(os.environ, DYLD_LIBRARY_PATH=str(host.parent)),
        text=True,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    turns = saves = 0
    counters = []
    replies = []
    status = "ok"
    event = end = None
    signal.alarm(12)
    try:
        print(line, file=p.stdin, flush=True)
        for msg in p.stdout:
            msg = msg.strip()
            if msg.startswith("(write "):
                req = json.loads(json.loads(msg[7:-1]))
                if "method" not in req or "id" not in req:
                    continue
                if req["method"] == "thread/inject_items":
                    assert n and injected == 0 and not turns
                    items = req["params"]["items"]
                    assert len(items) == n and req["params"]["threadId"] == "fixture"
                    for j, item in enumerate(items, x - n):
                        assert (
                            item["role"] == "user"
                            and f'"{label(j)}"' in item["content"][0]["text"]
                        )
                    injected += 1
                if req["method"] == "turn/start":
                    assert cursor == injected == int(n > 0)
                    event = clock()
                    turns += 1
                    replies.extend(
                        [
                            dict(id=req["id"], result=dict(turn=dict(id="one"))),
                            dict(
                                method="item/completed",
                                params=dict(
                                    threadId="fixture",
                                    turnId="one",
                                    item=dict(
                                        type="agentMessage",
                                        phase="final_answer",
                                        text="done",
                                    ),
                                ),
                            ),
                            dict(
                                method="turn/completed",
                                params=dict(
                                    threadId="fixture",
                                    turn=dict(id="one", status="completed"),
                                ),
                            ),
                        ]
                    )
                else:
                    replies.append(
                        dict(id=req["id"], result=dict(thread=dict(id="fixture")))
                    )
            elif msg.startswith("(interrupt "):
                assert turns == 1
            elif msg == "(read)":
                print(json.dumps(replies.pop(0)), file=p.stdin, flush=True)
            elif msg.startswith("(save "):
                if n and msg == f'(save "fixture" {x - 1} "cwr")':
                    assert injected == 1 and not turns
                    cursor += 1
                    continue
                assert msg == f'(save "fixture" {x} "cwr" "done")', msg
                saves += 1
                assert turns == 1
            elif msg.startswith("(result "):
                assert turns == saves == 1 and msg == '(result "done")', msg
                end = clock()
                if meter:
                    for _ in range(2):
                        report = p.stderr.readline()
                        m = re.fullmatch(
                            r"heap-interval calls=(\d+) requested_bytes=(\d+) live_delta=(-?\d+)\n",
                            report,
                        )
                        if not m:
                            raise RuntimeError(report)
                        counters.extend(m.groups())
                break
            else:
                raise ValueError(msg[:100])
        else:
            raise RuntimeError(p.stderr.read()[:200] or "missing result")
    except TimeoutError:
        status = "timeout"
    except Exception as e:
        print("saved", x, y, repr(e)[:200], file=sys.stderr, flush=True)
        status = "error"
    finally:
        signal.alarm(0)
        try:
            os.kill(p.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        _, code, usage = os.wait4(p.pid, 0)
        p.returncode = os.waitstatus_to_exitcode(code)

    def ms(t):
        return round((t - start) * 1000, 2) if t and not meter else "-"

    if status != "ok":
        raise RuntimeError((status, x, y, n))
    rss = usage.ru_maxrss / (2**20 if sys.platform == "darwin" else 1024)
    print(
        i,
        x,
        y,
        n,
        ms(event),
        ms(end),
        round(rss, 2),
        *(counters or ["-"] * 6),
        sep="\t",
        flush=True,
    )


print(
    "pass",
    "source",
    "checkpoint",
    "rows",
    "turn_ms",
    "result_ms",
    "peak_MiB",
    "read_calls",
    "read_requested",
    "read_live",
    "serve_calls",
    "serve_requested",
    "serve_live",
    sep="\t",
)
cases = [(x, 65406, n) for n in (0, 16) for x in (65536, 65544, 65552)]
for i in [1, 2, 3]:
    for case in cases if i != 2 else reversed(cases):
        run(i, *case)
work.cleanup()
