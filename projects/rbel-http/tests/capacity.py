"""Fill every parked slot and check backpressure and recovery."""

import http.client
import os
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(sys.argv[1]).resolve()
source = """```rbel code
(define-function pending (request)
  (http/server/await "test/wait" "a")
  (http/server/text (record/get request 'query)))
(http/server/use http/server/timing)
(http/server/get "/hold" pending)
(http/server/get "/" (function (request) (http/server/text "Hello, world!")))
(http/server/listen 0)
```
"""
with tempfile.TemporaryDirectory() as tmp, ThreadPoolExecutor(18) as pool:
    d = Path(tmp)
    doc = d / "capacity.rbel.md"
    doc.write_text(source)
    log = d / "events"
    with log.open("w") as stderr:
        p = subprocess.Popen(
            [root / "rbel-http", "0", root / "http-server.rbel.md", doc],
            cwd=d,
            env=dict(os.environ, RBEL_TEST_GATE="1"),
            stderr=stderr,
            stdout=subprocess.PIPE,
            text=True,
        )
        try:
            port = int(p.stdout.readline().split(":")[-1])

            def fetch(path):
                c = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
                c.request("GET", path)
                r = c.getresponse()
                assert r.status == 200 and r.getheader("Server-Timing")
                return r.read().decode()

            jobs = [pool.submit(fetch, "/hold?" + str(i)) for i in range(16)]
            until = time.monotonic() + 3
            while log.read_text().count("park ") < 16:
                assert time.monotonic() < until
                time.sleep(0.002)
            b = pool.submit(fetch, "/")
            time.sleep(0.08)
            assert not b.done()
            (d / "a.release").touch()
            assert [j.result() for j in jobs] == list(map(str, range(16)))
            assert b.result() == "Hello, world!"
            print(log.read_text(), "16 isolated responses and queued Hello passed")
        finally:
            (d / "a.release").touch()
            p.terminate()
            p.wait()
