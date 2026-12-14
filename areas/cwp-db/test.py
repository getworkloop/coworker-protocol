"""Run two independent RBel clients against a temporary graph, then reopen it."""
import json
from contextlib import contextmanager
from pathlib import Path
from select import select
import subprocess
import tempfile
from time import perf_counter
import unittest

HOST = Path(__file__).resolve().parents[2] / "tmp/cwp-db"
ROOT = "cwp://example.org/conversation"
EDGES = dict(op="edges", ref=ROOT, kind="message")
CLIENT = r'''```rbel code=client
(namespace nil)
(while (set line (rbel/read-line rbel/stdin))
  (let result (rbel/capability "cwp-db" (rbel/json (list 'decode line)))
    (rbel/write-text (rbel/json (list 'encode result)) rbel/stdout)
    (rbel/write-text (list \lf) rbel/stdout)))
```
'''


def append_message(i):
    message = dict(ref=f"{ROOT}/m/{i}", kind="message", props={"text": f"Hello {i}!"})
    edge = dict(ref=f"{ROOT}/e/{i}", kind="message", source=ROOT,
                target=message["ref"], position=i)
    return dict(op="batch", records=[message, edge])


@contextmanager
def client(command):
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True) as process:
        try:
            yield process
            process.stdin.close()
            if process.wait(timeout=10):
                raise RuntimeError(f"client exited with {process.returncode}")
        finally:
            if process.poll() is None:
                process.kill()


def exchange(*requests):
    # Dispatch to both clients before waiting for either response.
    for process, request in requests:
        process.stdin.write(json.dumps(request) + "\n")
        process.stdin.flush()
    results = []
    for process, _ in requests:
        if not select([process.stdout], [], [], 30)[0]:
            raise TimeoutError("RBel client did not respond")
        line = process.stdout.readline()
        if not line:
            raise RuntimeError("RBel client stopped before replying")
        results.append(json.loads(line))
    return results


class SharedGraph(unittest.TestCase):
    def test_concurrent_clients(self):
        with tempfile.TemporaryDirectory() as directory:
            database = Path(directory) / "graph.sqlite"
            document = Path(directory) / "client.rbel.md"
            document.write_text(CLIENT)
            command = [HOST, database, document]
            first = []
            count = 0
            root = dict(ref=ROOT, kind="conversation")
            for size in (10, 100, 1000):
                with client(command) as a, client(command) as b:
                    # Both clients must be open before either starts posting.
                    self.assertEqual(exchange((a, EDGES), (b, EDGES)), [first, first])
                    if count == 0:
                        self.assertEqual(exchange((a, dict(op="batch", records=[root]))), [[1]])
                    start = perf_counter()
                    for i in range(count, size, 2):
                        replies = exchange((a, append_message(i + 1)), (b, append_message(i)))
                        self.assertEqual(replies, [[1, 1], [1, 1]])
                    written = perf_counter()
                    first, second = exchange((a, EDGES), (b, EDGES))
                    elapsed = perf_counter() - written
                    self.assertEqual(first, second)
                    self.assertEqual([e["position"] for e in first], list(range(size)))
                print(f"{size} messages | {size - count} commits in {written - start:.3f}s | "
                      f"two full traversals in {elapsed:.3f}s | "
                      f"{database.stat().st_size} bytes after close")
                count = size

            # A stale conditional write must undo the preceding insert.
            bad = dict(op="batch", records=[dict(ref=ROOT + "/temp", kind="temporary"),
                                            dict(root, expected=99)])
            failed = subprocess.run(command, input=json.dumps(bad) + "\n", capture_output=True,
                                    text=True, timeout=30)
            self.assertNotEqual(failed.returncode, 0)
            self.assertIn("revision-conflict", failed.stderr)

            with client(command) as a, client(command) as b:
                nodes = dict(op="nodes", kind="message")
                edges, messages = exchange((a, EDGES), (b, nodes))
                self.assertEqual(edges, first)
                self.assertEqual([e["target"] for e in edges], [f"{ROOT}/m/{i}" for i in range(count)])
                self.assertEqual({m["ref"]: m["props"]["text"] for m in messages},
                                 {f"{ROOT}/m/{i}": f"Hello {i}!" for i in range(count)})
                reverse = dict(EDGES, ref=edges[-1]["target"], incoming=True)
                missing = dict(op="get", ref=ROOT + "/temp")
                self.assertEqual(exchange((a, reverse), (b, missing)), [[edges[-1]], None])


if __name__ == "__main__":
    unittest.main()
