"""Exchange an initialize request and response between RBel and Codex over live pipes."""
import argparse
import json
import select
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--codex", default="codex", help="Codex CLI executable")
parser.add_argument("rbel", help="native RBel executable")
options = parser.parse_args()

request = {
    "id": 1,
    "method": "initialize",
    "params": {"clientInfo": {
        "name": "rbel_stdio_smoke",
        "title": "Hello from RBel",
        "version": "0.1.0",
    }},
}
request_line = json.dumps(request, separators=(",", ":"))
program = r'''(do
  (def collect-line (reversed)
    (let ch (rdc)
      (if (id ch \lf) (rev reversed)
          (no ch) (err 'missing-codex-response)
          (collect-line (join ch reversed)))))
  (rbel/write-text (append REQUEST (list \lf)) rbel/stdout)
  (rbel/write-text (append (collect-line nil) (list \lf)) rbel/stdout))'''.replace(
      "REQUEST", json.dumps(request_line))


def read_line(stream):
    deadline = time.monotonic() + 15
    line = bytearray()
    while not line.endswith(b"\n"):
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([stream], [], [], remaining)[0]:
            raise TimeoutError("timed out waiting for an RBel output line")
        byte = stream.read(1)
        if not byte:
            raise EOFError("RBel closed stdout before emitting a complete line")
        line.extend(byte)
    return bytes(line)


with subprocess.Popen([options.codex, "app-server", "--listen", "stdio://"],
                      stdin=subprocess.PIPE, stdout=subprocess.PIPE) as server:
    with subprocess.Popen([options.rbel, "--eval", program], stdin=server.stdout,
                          stdout=subprocess.PIPE, bufsize=0) as bel:
        server.stdout.close()
        try:
            started = time.monotonic()
            outbound = read_line(bel.stdout)
            assert json.loads(outbound) == request, outbound
            server.stdin.write(outbound)
            server.stdin.flush()

            # Codex stdout goes directly into RBel stdin. Wait for the response
            # before closing Codex stdin so both processes use live pipes.
            response = json.loads(read_line(bel.stdout))
            assert response.get("id") == request["id"], response
            user_agent = response.get("result", {}).get("userAgent")
            assert user_agent, response
            # The normal --eval result is local to the CLI and stays off the wire.
            assert read_line(bel.stdout) == b"nil\n"
            assert bel.wait(timeout=5) == 0
            print(f"Codex initialize round trip through RBel in {time.monotonic() - started:.3f}s")
            print(user_agent)
        finally:
            if bel.poll() is None:
                bel.kill()
            if server.poll() is None:
                server.kill()
