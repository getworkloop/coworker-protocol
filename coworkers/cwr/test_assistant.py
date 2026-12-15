"""A local Codex app-server fixture for testing restart and in-flight replies."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import select
import shlex
import signal
import subprocess
import sys
import time
import unittest

from test_local import CWR, HISTORY, SEND, LocalCLI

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
            send(method="item/agentMessage/delta", params={
                "threadId": "other", "turnId": "turn", "delta": "Wrong thread"})
            send(method="item/agentMessage/delta", params={
                "threadId": "thread", "turnId": "turn", "delta": "Rec"})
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

    def chat(self, lines=""):
        result = subprocess.run([CWR, "assistant", "chat"], input=lines, text=True,
                                cwd=self.checkout, env=self.env, timeout=40, capture_output=True)
        self.assertEqual(result.returncode, 0, result)
        return result

    def test_interrupt_and_recover(self):
        self.install_fixture(self.home / "codex")
        command = [CWR, "assistant", "chat"]
        with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, cwd=self.checkout, env=self.env) as proc:
            try:
                proc.stdin.write(b"Remember kelp.\n")
                proc.stdin.flush()
                self.assertTrue(select.select([proc.stdout], [], [], 15)[0])
                self.assertEqual(proc.stdout.read(3), b"Rec")
                pending = self.chat().stdout
                retry = re.search(r"/retry [0-9]+", pending).group()
                self.assertIn("response-in-progress", self.chat(retry + "\n").stderr)
                proc.send_signal(signal.SIGINT)
                out, err = proc.communicate(b"/history\n/quit\n", timeout=15)
                self.assertIn(b"Interrupted", err)
                self.assertIn(retry.encode(), out)
            finally:
                if proc.poll() is None:
                    proc.kill()
        (self.checkout / "release").touch()
        recovered = self.chat(f"{retry}\n{retry}\n")
        self.assertEqual(recovered.stdout.count("Recorded."), 1, recovered)
        self.assertIn("response-not-pending", recovered.stderr)
        source, reply = self.read(*HISTORY)
        self.assertEqual(reply["reply_to"], source["ref"])
        self.assertEqual(reply["text"], "Recorded.")
        self.assertNotIn("/retry", self.chat().stdout)
        self.assertEqual(len((self.checkout / "prompts").read_text().splitlines()), 2)

    def test_chat_reopens_and_streams(self):
        self.install_fixture(self.home / "codex")
        (self.checkout / "release").touch()
        self.assertEqual(self.chat("Remember kelp.\n/quit\n").stdout, "Recorded.\n")
        result = self.chat("What was it?\n")
        self.assertEqual(result.stdout, "you: Remember kelp.\nassistant: Recorded.\nRecorded.\n")
        prompts = (self.checkout / "prompts").read_text().splitlines()
        self.assertIn("Remember kelp.", prompts[1])
        self.call("--as", "assistant", "assistant", "chat", error="permission-denied")
        self.call("--json", "assistant", "chat", error="assistant say")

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
