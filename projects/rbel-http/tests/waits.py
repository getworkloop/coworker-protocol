"""Check shared state, isolated timings, reversed replies and disconnects."""

import os

import http.client
import json
import socket
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

os.environ["RBEL_TEST_GATE"] = "1"
root = Path(sys.argv[1]).resolve()
source = """```rbel code
(namespace demo)
(set shared "empty" cleaned "")
(define-function status (request) (http/server/text cleaned))
(define-function home (request)
  (set shared "seen")
  (http/server/text "Hello, world!"))
(define-function hold (request)
  (let key (record/get request 'query)
    (set shared "held")
    (http/server/measure key
      (function ()
        (let answer (after (http/server/await "test/wait" key) (set cleaned (append cleaned key)))
          (http/server/text (append answer shared)))))))
(define-function early (request next)
  (if (= (record/get request 'path) "/early") (http/server/text "early") (next)))
(http/server/use early)
(http/server/use http/server/timing)
(http/server/get "/" home)
(http/server/get "/hold" hold)
(http/server/get "/fail" (function (request) (bel/err 'oops)))
(http/server/get "/status" status)
(http/server/get "/hello-wait" (function (request)
  (http/server/await "test/wait" "a") (home request)))
(http/server/listen 0)
```
"""
with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(4) as pool:
    d = Path(folder)
    doc = d / "test.rbel.md"
    doc.write_text(source)
    lib = root / "http-server.rbel.md"
    p = subprocess.Popen(
        [root / "rbel-http", "0", lib, doc], cwd=d, stdout=subprocess.PIPE, text=True
    )
    try:
        port = int(p.stdout.readline().split(":")[-1])
        start = time.monotonic()
        print("origin_us", time.time_ns() // 1000, flush=True)

        def now():
            return round(1000 * (time.monotonic() - start), 3)

        def get(path):
            c = http.client.HTTPConnection("127.0.0.1", port, timeout=6)
            t = now()
            c.request("GET", path)
            r = c.getresponse()
            body = r.read().decode()
            row = [path, t, now(), r.status, body, r.getheader("Server-Timing")]
            print(json.dumps(row), flush=True)
            return row

        def wait(key):
            end = time.monotonic() + 4
            while not (d / (key + ".entered")).exists():
                assert time.monotonic() < end and p.poll() is None
                time.sleep(0.001)
            print(key, "entered", now(), flush=True)

        def release(key):
            print(key, "released", now(), flush=True)
            (d / (key + ".release")).touch()

        a = pool.submit(get, "/hold?a")
        wait("a")
        try:
            br = get("/")
            assert not a.done()
            assert get("/status")[4] == ""
            assert get("/early")[3:] == [200, "early", None]
        finally:
            release("a")
        ar = a.result()
        assert br[3:5] == [200, "Hello, world!"] and ar[3:5] == [200, "aseen"]
        assert "a;dur=" in ar[5] and "a;dur=" not in br[5]
        assert get("/status")[4] == "a"

        def reset(key):
            for suffix in ["entered", "release"]:
                (d / (key + "." + suffix)).unlink(missing_ok=True)

        reset("a")
        x = pool.submit(get, "/hold?b")
        wait("b")
        y = pool.submit(get, "/hold?a")
        wait("a")
        try:
            assert get("/fail")[3:] == [500, "", None]
            assert get("/")[4] == "Hello, world!"
            release("a")
            yr = y.result(1)
            assert yr[4] == "aseen" and "a;dur=" in yr[5] and "b;dur=" not in yr[5]
            assert not x.done()
        finally:
            release("b")
        xr = x.result(1)
        assert xr[4] == "bseen" and "b;dur=" in xr[5] and "a;dur=" not in xr[5]
        assert get("/status")[4] == "aab"
        c = socket.create_connection(("127.0.0.1", port))
        c.sendall(b"GET /hold?c HTTP/1.1\r\nHost: localhost\r\n\r\n")
        wait("c")
        c.close()
        z = pool.submit(get, "/hold?d")
        wait("d")
        try:
            time.sleep(0.05)
            assert get("/")[4] == "Hello, world!"
            assert get("/status")[4] == "aabc"
            release("c")
            time.sleep(0.05)
            assert not z.done()
            assert get("/")[4] == "Hello, world!"
        finally:
            release("d")
        assert z.result(1)[4] == "dseen"
        assert get("/status")[4] == "aabcd"
        reset("a")
        hello = pool.submit(get, "/hello-wait")
        wait("a")
        try:
            assert get("/status")[4] == "aabcd"
        finally:
            release("a")
        assert hello.result(1)[3:5] == [200, "Hello, world!"]
    finally:
        for key in "abcd":
            (d / (key + ".release")).touch()
        p.terminate()
        p.wait()
