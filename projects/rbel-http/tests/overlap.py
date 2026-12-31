"""A marks the middle of live work using a synchronous test-only callback."""

import http.client
import os
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(sys.argv[1]).resolve()
mode = sys.argv[2] if len(sys.argv) > 2 else "open"
marker = '(rbel/capability "test/mark" "started")'
work = (
    "(do " + marker + " " + "(unit) " * 36 + '(rbel/capability "test/mark" "inside"))'
)
if mode == "atomic":
    work = "(bel/atomic " + work + ")"
if mode == "lock":
    work = "(dyn lock t " + work + ")"
doc = """```rbel code
(namespace demo)
(set writes "" events "")
(define-function unit () (http/server/text "bounded") (set writes (append writes "!")))
(define-function event (s) (set events (append events s)))
(define-function work ()
  (unit)
  (after (do WORK (event "F"))
         (event "C"))
  (rbel/capability "test/mark" "done")
  (http/server/text (append writes events)))
(define-function cpu (request)
  (event "A")
  (http/server/measure "cpu" work))
(define-function home (request)
  (event "B")
  (http/server/text "Hello, world!"))
(http/server/use http/server/timing)
(http/server/get "/" home)
(http/server/get "/cpu" cpu)
(http/server/get "/state" (function (request) (http/server/text events)))
(http/server/listen 0)
```
""".replace("WORK", work)
if mode == "two":
    doc = doc.replace(
        '(event "B")',
        '(event "B") (http/server/measure "peer" (function () '
        + '(http/server/text "peer") ' * 18
        + '(event "D")))',
    )
if mode == "failure":
    doc = doc.replace('(event "B")', '(event "B") (bel/err \'intentional)')
if mode == "locked-wait":
    doc = doc.replace(
        '(event "B")', '(event "B") (bel/atomic (http/server/await "test/wait" "a"))'
    )
with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(2) as pool:
    d = Path(folder)
    program = d / "app.rbel.md"
    program.write_text(doc)
    log = d / "host"
    with log.open("w") as stderr:
        proc = subprocess.Popen(
            [root / "rbel-http", "0", root / "http-server.rbel.md", program],
            cwd=d,
            stdout=subprocess.PIPE,
            stderr=stderr,
            env=dict(os.environ, RBEL_TEST_GATE="1"),
            text=True,
        )
        try:
            port = int(proc.stdout.readline().split(":")[-1])
            start = time.perf_counter()

            def now():
                return round((time.perf_counter() - start) * 1000, 3)

            def get(path):
                c = http.client.HTTPConnection("127.0.0.1", port, timeout=6)
                t = now()
                c.request("GET", path)
                r = c.getresponse()
                body = r.read().decode()
                row = (t, now(), r.status, body, r.getheader("Server-Timing"))
                print(path, row, flush=True)
                return row

            a = pool.submit(get, "/cpu")
            while not (d / "started").exists():
                assert not a.done() and now() < 4000
                time.sleep(0.0002)
            print("started", now(), flush=True)
            assert not (d / "inside").exists()
            b = get("/")
            done = (d / "done").exists()
            if mode == "flood":
                completed = 1
                while not a.done() and completed < 60:
                    assert get("/")[2:4] == (200, "Hello, world!")
                    completed += 1
                assert a.done()
                print("Hello count", completed)
            ar = a.result()
            state = get("/state")
            assert ar[2] == 200 and "cpu;dur=" in ar[4]
            if mode in ["failure", "locked-wait"]:
                assert b[2:] == (500, "", None)
                assert not (d / "a.entered").exists()
            else:
                assert b[2:4] == (200, "Hello, world!") and "cpu;dur=" not in b[4]
                for row in [ar, b]:
                    assert all(
                        row[4].count(k + ";dur=") == 1
                        for k in ["queue", "handler", "decode", "dispatch", "encode"]
                    )
            assert ar[3].startswith("!" * 37) and ar[3].count("!") == 37
            assert sorted(state[3]) == sorted(
                "ACF"
                + (
                    "B" * completed
                    if mode == "flood"
                    else "BD"
                    if mode == "two"
                    else "B"
                )
            )
            host = log.read_text().splitlines()
            assert (
                host.count("mark started")
                == host.count("mark inside")
                == host.count("mark done")
                == 1
            )
            if mode == "two":
                assert (
                    host.count("exchange") >= 2
                    and "peer;dur=" in b[4]
                    and "peer;dur=" not in ar[4]
                )
            elif mode in ["failure", "locked-wait", "flood"]:
                assert not done and b[1] < ar[1] and "poll hit" in host
            elif mode == "open":
                assert not done and b[1] < ar[1] and ar[3] == "!" * 37 + "ABFC"
                assert host.index("RBel response 1 status=200 OK") < host.index(
                    "mark inside"
                )
            else:
                assert "poll hit" not in host[: host.index("mark inside")]
                assert mode in ("lock", "atomic")
            print("PASS", mode)
        finally:
            proc.terminate()
            proc.wait()
            print(log.read_text()[:1800])
