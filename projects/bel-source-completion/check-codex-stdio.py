"""Check Codex app-server over live pipes and measure RBel's line transport."""
import argparse
from contextlib import ExitStack, contextmanager
import json
import os
import select
import statistics
import subprocess
import sys
import time

SIZES = (64, 256, 1024)
SAMPLES = 3
PROMPT = "Reply with exactly RBel stdio ready. Do not use tools."
INITIALIZE = {
    "clientInfo": {"name": "rbel_stdio_smoke", "title": "Hello from RBel", "version": "0.1.0"},
}
RELAY = r"""(do
  (def relay ()
    (let line (rbel/read-line rbel/stdin)
      (if line (do (rbel/write-text line rbel/stdout) (relay)))))
  START
  (relay))"""


@contextmanager
def process(command, **kwargs):
    with subprocess.Popen(command, bufsize=0, **kwargs) as child:
        try:
            yield child
        finally:
            if child.poll() is None:
                child.kill()


class Lines:
    def __init__(self, stream):
        self.stream = stream
        self.buffer = bytearray()

    def read(self, deadline):
        while True:
            end = self.buffer.find(b"\n")
            if end >= 0:
                line = bytes(self.buffer[:end + 1])
                del self.buffer[:end + 1]
                return line
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not select.select([self.stream], [], [], remaining)[0]:
                raise TimeoutError("timed out waiting for a complete stdout line")
            data = os.read(self.stream.fileno(), 65536)
            if not data:
                raise EOFError(f"stdout closed with {len(self.buffer)} unread bytes")
            self.buffer.extend(data)


def send(stream, message):
    stream.write(json.dumps(message, separators=(",", ":")).encode() + b"\n")


def request(stream, number, method, params):
    send(stream, {"id": number, "method": method, "params": params})


def response(lines, number, deadline):
    while True:
        message = json.loads(lines.read(deadline))
        if message.get("id") == number:
            assert "result" in message, message
            return message["result"]


def check_codex(options):
    started = time.monotonic()
    with ExitStack() as stack:
        server = stack.enter_context(process([options.codex, "app-server", "--listen", "stdio://"],
                                             stdin=subprocess.PIPE, stdout=subprocess.PIPE))
        if options.direct:
            lines = Lines(server.stdout)
            request(server.stdin, 1, "initialize", INITIALIZE)
        else:
            initial = json.dumps({"id": 1, "method": "initialize", "params": INITIALIZE},
                                 separators=(",", ":"))
            # Write the request and its newline in one frame.
            start = f"(rbel/write-text (append {json.dumps(initial)} (list \\lf)) rbel/stdout)"
            relay = stack.enter_context(process([options.rbel, "--eval", RELAY.replace("START", start)],
                                                stdin=server.stdout, stdout=subprocess.PIPE))
            server.stdout.close()
            lines = Lines(relay.stdout)
            outbound = lines.read(started + 30)
            assert json.loads(outbound) == json.loads(initial), outbound
            server.stdin.write(outbound)
        result = response(lines, 1, started + 30)
        assert result["userAgent"]
        print(f"Codex initialize {(time.monotonic() - started) * 1000:.1f} ms", flush=True)
        send(server.stdin, {"method": "initialized"})
        if not options.turn:
            return

        request(server.stdin, 4, "model/list", {})
        models = response(lines, 4, time.monotonic() + 30)["data"]
        model = next(item["model"] for item in models if item["isDefault"])
        thread_started = time.monotonic()
        request(server.stdin, 2, "thread/start", {
            "cwd": os.getcwd(), "approvalPolicy": "never", "sandbox": "read-only",
            "ephemeral": True, "model": model,
        })
        thread = response(lines, 2, thread_started + 30)["thread"]["id"]
        started = time.monotonic()
        request(server.stdin, 3, "turn/start", {
            "threadId": thread, "input": [{"type": "text", "text": PROMPT, "text_elements": []}],
        })
        deadline = started + 120
        turn = None
        first_text = None
        deltas = []
        while True:
            message = json.loads(lines.read(deadline))
            arrived = time.monotonic()
            if message.get("id") == 3:
                assert "result" in message, message
                turn = message["result"]["turn"]["id"]
            params = message.get("params", {})
            if params.get("threadId") != thread:
                continue
            if message.get("method") == "item/agentMessage/delta" and params.get("delta"):
                if first_text is None:
                    first_text = arrived
                deltas.append(params["delta"])
            if message.get("method") == "turn/completed":
                result = params["turn"]
                assert result["status"] == "completed" and (turn is None or result["id"] == turn), result
                assert first_text is not None and "".join(deltas).strip() == "RBel stdio ready.", deltas
                print(f"First text {(first_text - started) * 1000:.1f} ms ({model})")
                print(f"Turn completed {(arrived - started) * 1000:.1f} ms")
                return


def benchmark(binary):
    start = r'(rbel/write-text (list \r \e \a \d \y \lf) rbel/stdout)'
    python_relay = "import sys\nfor line in sys.stdin.buffer:\n sys.stdout.buffer.write(line); sys.stdout.buffer.flush()"
    commands = {
        "RBel": [binary, "--eval", RELAY.replace("START", start)],
        "Python": [sys.executable, "-u", "-c", "print('ready', flush=True)\n" + python_relay],
    }
    for name, command in commands.items():
        with process(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as relay:
            lines = Lines(relay.stdout)
            assert lines.read(time.monotonic() + 30) == b"ready\n"
            for size in SIZES:
                prefix = b'{"data":"'
                suffix = b'"}\n'
                frame = prefix + b"a" * (size - len(prefix) - len(suffix)) + suffix
                samples = []
                for _ in range(SAMPLES):
                    started = time.monotonic()
                    relay.stdin.write(frame)
                    assert lines.read(started + 60) == frame
                    samples.append((time.monotonic() - started) * 1000)
                print(f"{name:6} {size:4} bytes  {statistics.median(samples):7.3f} ms median "
                      f"({min(samples):.3f}–{max(samples):.3f} ms)", flush=True)
            relay.stdin.close()
            if name == "RBel":
                assert lines.read(time.monotonic() + 30) == b"nil\n"
            assert relay.wait(timeout=30) == 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--codex", default="codex", help="Codex CLI executable")
    parser.add_argument("--direct", action="store_true", help="connect directly to Codex")
    parser.add_argument("--turn", action="store_true", help="run one fixed-prompt Codex turn")
    parser.add_argument("--benchmark", action="store_true", help="measure the transport without Codex")
    parser.add_argument("rbel", nargs="?", help="native RBel executable")
    options = parser.parse_args()
    if not options.rbel and (not options.direct or options.benchmark):
        parser.error("supply a native RBel executable")
    if options.benchmark:
        benchmark(options.rbel)
    else:
        check_codex(options)


if __name__ == "__main__":
    main()
