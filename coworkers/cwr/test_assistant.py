"""A local Codex app-server fixture for testing restart and in-flight replies."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import shlex
import sys
import time
import unittest

from test_local import HISTORY, SEND, LocalCLI

ASK = ("assistant", "say", "--text")


def serve():
    def send(**data):
        print(json.dumps(data), flush=True)

    for raw in sys.stdin:
        request = json.loads(raw)
        method = request["method"]
        if method == "initialized":
            continue
        if method == "initialize":
            send(id=request["id"], result={"userAgent": "test"})
        elif method == "thread/start":
            send(id=request["id"], result={"thread": {"id": "thread"}})
        elif method == "turn/start":
            prompt = request["params"]["input"][0]["text"]
            with Path("prompts").open("a") as log:
                print(json.dumps(prompt), file=log)
            send(id=request["id"], result={"turn": {"id": "turn"}})
            # The parent posts another message while the model is thinking.
            deadline = time.monotonic() + 30
            while not Path("release").exists():
                if time.monotonic() > deadline:
                    raise TimeoutError("model was never released")
                time.sleep(0.05)
            send(method="item/completed", params={
                "threadId": "thread", "turnId": "turn",
                "item": {"type": "agentMessage", "text": "Recorded."}})
            send(method="turn/completed", params={
                "threadId": "thread", "turn": {"id": "turn", "status": "completed"}})
        else:
            raise ValueError(method)


class Assistant(LocalCLI):
    def install_fixture(self, codex):
        codex.parent.mkdir(exist_ok=True)
        command = shlex.join([sys.executable, "-B", str(Path(__file__).resolve())])
        codex.write_text(f'#!/bin/sh\nexec {command} "$@"\n')
        codex.chmod(0o700)

    def test_bundled_codex_without_path_entry(self):
        self.install_fixture(self.bundle)
        (self.checkout / "release").touch()
        self.assertEqual(self.read(*ASK, "Hello")["text"], "Recorded.")

    def test_interleaved_reply_and_restart(self):
        self.install_fixture(self.home / "codex")
        self.bundle.parent.mkdir()
        self.bundle.write_text("#!/bin/sh\nexit 1\n")
        self.bundle.chmod(0o700)
        log = self.checkout / "prompts"
        ask = (*ASK, "Remember kelp.", "--request-id", "one")
        with ThreadPoolExecutor(max_workers=1) as pool:
            pending = pool.submit(self.read, *ask)
            try:
                deadline = time.monotonic() + 30
                while not log.exists():
                    if pending.done():
                        self.fail(f"Assistant exited early: {pending.result()}")
                    if time.monotonic() > deadline:
                        self.fail("No model prompt received")
                    time.sleep(0.05)
                intervening = self.read(*SEND, "Another message.")
                self.assertFalse(pending.done())
            finally:
                (self.checkout / "release").touch()
            reply = pending.result()

        source, other, answer = self.read(*HISTORY)
        self.assertEqual(source["text"], "Remember kelp.")
        self.assertEqual(other, intervening)
        self.assertEqual(answer, reply)
        self.assertEqual(reply["author"], "assistant")
        self.assertEqual(reply["reply_to"], source["ref"])
        self.assertEqual(self.read(*ask), reply)
        self.read(*ASK, "What was it?", "--request-id", "two")
        first, second = map(json.loads, log.read_text().splitlines())
        self.assertNotIn(other["text"], first)
        for text in (source["text"], other["text"], reply["text"], "What was it?"):
            self.assertIn(text, second)
        messages = self.read(*HISTORY)
        self.assertEqual(len(messages), 5)
        self.assertEqual(messages[-1]["reply_to"], messages[-2]["ref"])


if __name__ == "__main__":
    if sys.argv[1:] == ["app-server"]:
        serve()
    else:
        unittest.main()
