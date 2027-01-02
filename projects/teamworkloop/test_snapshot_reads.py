"""Run on synthetic graphs only. See test_coworkers for the Desktop protocol."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import json
import os
from pathlib import Path
import select
import shlex
import subprocess
import tempfile
import time
import unittest
import uuid
from unittest.mock import patch

from store_wire import command, read_call
from test_coworkers import APP, client, running, store_session

BIN = APP.parent / "rbel-log/target/debug/rbel-log"


@contextmanager
def reader(db):
    with subprocess.Popen([BIN, "--project-reader", APP, db, "coordinate-assistant"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as child:
        def request(*args):
            child.stdin.write(command(args) + "\n")
            child.stdin.flush()
            return read_call(child.stdout.readline())

        try:
            assert read_call(child.stdout.readline()) == ["ready"]
            yield request
        finally:
            child.stdin.close()
            child.wait(timeout=30)


class SnapshotReads(unittest.TestCase):
    def test_position_snapshots_follow_actor_and_checkpoint(self):
        with tempfile.TemporaryDirectory() as tmp:
            with store_session(Path(tmp) / "room.sqlite", "launch") as writer:
                message = writer("send", "dan", "one", "first", 1, 1)[1][1][3][2]
                writer("desktop-catalog", "dan")
                self.assertEqual(writer("positions", "dan"), ["positions", [1, 0]])
                writer("read-through", dict(member="dan", conversation=1, message=message))
                position = writer("log-position")
                for member in ("dan", "randall", "dan"):
                    self.assertEqual(writer("positions", member),
                                     ["positions", [1, message if member == "dan" else 0]])
                self.assertEqual(writer("log-position"), position)
                room = writer("create-channel", "dan", "empty", "#empty", 0, 0)[1]
                self.assertEqual(writer("positions", "dan"), ["positions", [1, message], [room, 0]])

    def test_sidebar_matches_member_reads_at_pin(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "room.sqlite"
            with store_session(db, "coordinate-assistant") as writer:
                writer("send", "dan", "one", "first", 1, 1)
                writer("create-channel", "dan", "empty", "#empty", 0, 0)

                def expected(member):
                    _, caps, rows = writer("desktop-catalog", member)
                    index = writer("history-index", member)[1:]

                    def batches(frames):
                        return [frames[i:i+32] for i in range(0, len(frames), 32)]

                    return ["i2-sidebar", caps, [r[0] for r in rows],
                            [r[0] for r in rows if r[4] == "open"],
                            batches([["conversation", r, None] for r in rows]),
                            batches([["history-index", r] for r in index])]

                with reader(db) as read:
                    read("pin")
                    for member in ("dan", "randall", "dan", "randall"):
                        self.assertEqual(read("pin")[1], writer("log-position")[1])
                        self.assertEqual(read("i2-sidebar", member), expected(member))
                    original = expected("dan")
                    writer("send", "dan", "two", "second", 1, 2)
                    self.assertEqual(read("i2-sidebar", "dan"), original)
                    read("pin")
                    self.assertNotEqual(expected("dan"), original)
                    for member in ("dan", "randall"):
                        self.assertEqual(read("i2-sidebar", member), expected(member))

    def test_pinned_until_refreshed(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "room.sqlite"
            page = ("history-page", dict(member="dan", conversation=1, offset=0))
            with store_session(db, "coordinate-assistant") as writer:
                writer("send", "dan", "one", "first", 1, 1)
                empty = writer("create-channel", "dan", "empty", "#empty", 0, 0)[1]
                batch = ("history-pages", dict(member="dan", conversations=[empty, 1],
                                               offset=0, limit=32))
                with reader(db) as read:
                    self.assertEqual(read("pin")[1], writer("log-position")[1])
                    original = writer(*page)
                    pinned = writer(*batch)
                    self.assertEqual(read(*batch), pinned)
                    turn = dict(member="dan", conversations=[empty, 1], offset=0, mode="normal")
                    self.assertEqual(read("history-turn", turn), ["history-turn", [[], 0], *pinned[1:]])
                    self.assertEqual(read(*page), original)
                    writer("send", "dan", "two", "second", 1, 2)
                    self.assertEqual(read(*page), original)
                    self.assertEqual(read(*batch), pinned)
                    self.assertEqual(read("pin")[1], writer("log-position")[1])
                    self.assertEqual(read(*page), writer(*page))
                    self.assertEqual(read(*batch), writer(*batch))
                    self.assertNotEqual(read(*batch), pinned)
                    self.assertEqual(read(*page)[-1][1], "second")
                with self.assertRaises(ValueError):
                    with reader(db) as read:
                        read("send", "dan", "bad", "forbidden", 1, 3)
                self.assertEqual(writer(*page)[-1][1], "second")

    def test_sibling_turns_share_a_position_and_keep_private_cursors(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / "room.sqlite"
            with store_session(db, "coordinate-assistant") as writer:
                empty = writer("create-channel", "dan", "empty", "#empty", 0, 0)[1]
                for i in range(9):
                    writer("send", "dan", str(i), str(i), 1, i + 1)
                with reader(db) as left, reader(db) as right:
                    position = writer("log-position")[1]
                    for worker in (left, right):
                        self.assertEqual(worker("pin")[1], position)
                    task = dict(member="dan", conversations=[1, empty], offset=0, mode="busy")
                    _, cursor, first = left("history-turn", task)
                    self.assertEqual(cursor, [[1, empty], 8])
                    self.assertEqual(len(first[2:]), 8)
                    writer("send", "dan", "later", "later", empty, 10)
                    sibling = dict(task, conversations=[empty], mode="normal")
                    self.assertEqual(right("history-turn", sibling),
                                     ["history-turn", [[], 0], [empty, 0]])
                    _, cursor, last, end = left("history-turn", dict(task, offset=8))
                    self.assertEqual(cursor, [[], 0])
                    self.assertEqual(last[2][1], "8")
                    self.assertEqual(end, [empty, 0])

    def test_send_during_pinned_replay(self):
        # Hold the first task. The next task should request page two but
        # wait for release before page three. Dan's new post must be
        # acknowledged during the stall and delivered once before ready.
        with tempfile.TemporaryDirectory() as tmp, tempfile.NamedTemporaryFile(
                dir=APP, suffix=".ts", mode="w") as script:
            root = Path(tmp)
            folder = root / "room"
            fake = root / "codex"
            fake.write_text("#!/bin/sh\nexec deno run -A " +
                            shlex.quote(str(APP / "fake_codex.ts")) + ' "$@"\n')
            fake.chmod(0o700)
            with patch.dict(os.environ, PATH=tmp + os.pathsep + os.environ["PATH"]):
                with running(folder):
                    pass
            with store_session(folder / "launch.sqlite", "coordinate-assistant") as seed:
                for i in range(8):
                    last = seed("create-channel", "dan", str(i), f"#room-{i}", 0, 0)[1]
                tail = [f"last task {i}" for i in range(65)]
                for i, text in enumerate(tail):
                    seed("send", "dan", f"tail-{i}", text, last, i + 1)
            source = (APP / "io.ts").read_text()
            hook = 'const reply = await call("read", store);'
            self.assertIn(hook, source)
            source = source.replace(hook, """
              if (store !== watched && member === "randall") {
                if (startOffset === 32) Deno.writeTextFileSync("ahead", "");
                if (startOffset === 64 && !(await Deno.stat("release").catch(() => null))) {
                  throw Error("Unbounded history read-ahead");
                }
                if (conversations.includes(1)) {
                  Deno.writeTextFileSync("held", "");
                  while (!(await Deno.stat("release").catch(() => null))) {
                    await new Promise(resolve => setTimeout(resolve, 10));
                  }
                }
              }
            """ + hook)
            # Fail the first startup, then kill one idle reader. Both slots
            # must recover before the pinned replay can make progress.
            source = source.replace("const readerRetryMs = 30_000;",
                                    "const readerRetryMs = 50; let attempts = 0;")
            hook = 'if (await read(id, readerStartupMs) !== "(ready)")'
            self.assertIn(hook, source)
            source = source.replace(hook, """
              if (readerStartupMs !== 1_200_000) throw Error("short reader deadline");
              if (++attempts === 1) throw Error("synthetic startup failure");
            """ + hook)
            source = source.replace("availableReaders.push(id);", """
              {
                availableReaders.push(id);
                if (availableReaders.length === 2) {
                  if (attempts === 3) child.kill();
                  else if (attempts === 4) Deno.writeTextFileSync("warm", "");
                }
              }
            """, 1)
            hook = 'if (kind !== operation) throw Error("Invalid subscription snapshot");'
            self.assertIn(hook, source)
            source = source.replace(hook, hook + """
              Deno.writeTextFileSync(operation, "");
              while (!(await Deno.stat("publish-" + operation).catch(() => null))) {
                await new Promise(resolve => setTimeout(resolve, 10));
              }
            """)
            script.write(source)
            script.flush()

            def wait_for(file):
                deadline = time.monotonic() + 90
                while not (root / file).exists():
                    self.assertLess(time.monotonic(), deadline, file)
                    time.sleep(0.05)

            def replay():
                with client(folder, port, "randall") as (_, _, history, _):
                    return [frame[3] for frame in history if frame[0] == "message"]

            with subprocess.Popen(
                    ["deno", "run", "-A", script.name, "chat", "host", folder, "--port", "0", "--assistant"],
                    cwd=root, stdout=subprocess.PIPE, text=True,
                    env={**os.environ, "PATH": tmp + os.pathsep + os.environ["PATH"],
                         "TEAMWORKLOOP_CODEX_HOME": tmp,
                         "TEAMWORKLOOP_SNAPSHOT_READS": "1", "TEAMWORKLOOP_SNAPSHOT_READERS": "2"}) as host:
                try:
                    self.assertTrue(select.select([host.stdout], [], [], 120)[0])
                    port = int(host.stdout.readline().split()[-1])
                    wait_for("warm")
                    with client(folder, port, "dan") as (_, send, _, _), ThreadPoolExecutor(1) as pool:
                        first = send(["one", "before", 1])[1][2]
                        result = pool.submit(replay)
                        try:
                            wait_for("held")
                            wait_for("ahead")
                            second = send(["two", "during", 1])[1][2]
                        finally:
                            (root / "release").touch()
                        self.assertEqual(result.result(timeout=30), ["before", *tail, "during"])
                        for message in (first, second):
                            self.assertEqual(send([str(message), "reactions", [1, message, "add", "👍"]])[0],
                                             "reacted")
                        # Hold the pinned reaction result. A live removal must
                        # reach the subscriber first and suppress the old row.
                        with client(folder, port, "randall", resume=True) as (_, request, _, lines):
                            receipt = str(uuid.uuid4())
                            pending = pool.submit(request, "subscribe-reactions\nsubscribe-attention\n"
                                                  f"history-page-v1 {receipt} 000000001000000000")
                            try:
                                wait_for("reaction-history")
                                wait_for("history-attention")
                                self.assertEqual(json.loads(pending.result(timeout=10))[:3],
                                                 ["history-page-v1", receipt, "ok"])
                                self.assertEqual(send(["remove", "reactions", [1, first, "remove", "👍"]])[0],
                                                 "reacted")
                                self.assertEqual(json.loads(lines.readline()),
                                                 ["reaction-state", 1, first, []])
                                (root / "publish-reaction-history").touch()
                                self.assertEqual(json.loads(lines.readline()),
                                                 ["reaction-state", 1, second, [["dan", "👍"]]])
                            finally:
                                for op in ("reaction-history", "history-attention"):
                                    (root / ("publish-" + op)).touch()
                            self.assertEqual(json.loads(lines.readline())[0], "history-attention")
                finally:
                    host.terminate()


if __name__ == "__main__":
    unittest.main()
