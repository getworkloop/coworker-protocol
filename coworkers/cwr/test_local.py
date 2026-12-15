"""Exercise local graph persistence with independent CLI processes and no live provider."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CWR = ROOT / "tmp/cwr"
HISTORY = ("conversation", "history")
SEND = ("conversation", "send", "--text")


class LocalCLI(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.home = Path(temp.name)
        self.cache = self.home / "cache"
        self.data = self.home / "data"
        self.graphs = self.data / "coworker-protocol/cwr/graphs"
        self.bundle = self.home / "ChatGPT bundle" / "codex"
        self.checkout = self.project("first")
        # Even an unexpected permission regression must not invoke real Codex.
        self.env = dict(os.environ, XDG_DATA_HOME=str(self.data),
                        XDG_CACHE_HOME=str(self.cache), PATH=str(self.home))

    def project(self, name):
        path = self.home / name
        path.mkdir()
        shutil.copyfile(ROOT / "cwr.rbel.md", path / "cwr.rbel.md")
        shutil.copytree(ROOT / "areas/cwr", path / "areas/cwr")
        # Keep the macOS fallback isolated from the installed ChatGPT app.
        adapter = path / "areas/cwr/adapters/codex-app-server.rbel.md"
        source = adapter.read_text()
        bundled = "/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex"
        self.assertIn(bundled, source)
        adapter.write_text(source.replace(bundled, str(self.bundle)))
        return path

    def call(self, *args, cwd=None, error=None):
        result = subprocess.run([CWR, *args], cwd=cwd or self.checkout,
                                env=self.env, timeout=60, text=True, capture_output=True)
        if error:
            self.assertNotEqual(result.returncode, 0, result)
            self.assertIn(error, result.stderr)
            return
        self.assertEqual(result.returncode, 0, result)
        return result.stdout.strip()

    def read(self, *args, cwd=None):
        return json.loads(self.call("--json", *args, cwd=cwd))


class LocalGraph(LocalCLI):
    def test_concurrent_first_posts(self):
        # The same request ID belongs to two different actors.
        posts = [("you", 'line one\n"quoted" 🥝'), ("assistant", "(err 'example)")]

        def post(pair):
            actor, text = pair
            return self.read("--as", actor, *SEND, text, "--request-id", "first")

        with ThreadPoolExecutor(max_workers=2) as workers:
            receipts = list(workers.map(post, posts))
        self.assertEqual(len(list(self.graphs.glob("*/graph.sqlite"))), 1)
        self.assertEqual([(r["author"], r["text"]) for r in receipts], posts)
        self.assertNotEqual(receipts[0]["ref"], receipts[1]["ref"])
        history = self.read(*HISTORY)
        self.assertCountEqual(history, receipts)
        self.assertEqual(post(posts[0]), receipts[0])
        self.call(*SEND, "changed", "--request-id", "first", error="conflict")
        self.assertEqual(self.read("--as", "assistant", *HISTORY), history)

    def test_local_help(self):
        commands = self.read("--as", "assistant", "--help")
        self.assertEqual({entry["coworker"] for entry in commands}, {"conversation", "graph"})
        self.assertFalse(self.graphs.exists())

    def test_private_resource_after_restart(self):
        self.read(*SEND, "one")
        # Require access to the existing private assistant inbox in this fixture.
        adapter = self.checkout / "areas/cwr/adapters/local-chat.rbel.md"
        source = adapter.read_text()
        read_thread = "(let thread (cwr/read--resource active-session hello/conversation)"
        self.assertEqual(source.count(read_thread), 1)
        read_inbox = "(cwr/read--resource active-session (cwr/get--graph-resource-ref hello/graph 'assistant-inbox))"
        adapter.write_text(source.replace(read_thread, f"{read_inbox}\n  {read_thread}"))
        with ThreadPoolExecutor(max_workers=2) as clients:
            allowed = clients.submit(self.read, "--as", "assistant", *HISTORY)
            denied = clients.submit(self.call, "--as", "you", *HISTORY, error="resource-unavailable")
            self.assertEqual(allowed.result()[0]["text"], "one")
            denied.result()

    def test_permission_checks(self):
        self.read(*SEND, "hello")
        self.call("--as", "unknown", *HISTORY, error="invalid-session-binding")
        self.call("--as", "assistant", "assistant", "say", "--text", "hello",
                  error="permission-denied")
        self.assertEqual([m["text"] for m in self.read(*HISTORY)], ["hello"])

    def test_external_binding(self):
        self.call("--help")
        self.assertFalse(self.graphs.exists())
        original = self.read(*SEND, "original")
        graph_id = self.call("graph", "status")
        self.assertTrue((self.graphs / graph_id / "graph.sqlite").is_file())
        other = self.project("other")
        isolated = self.read(*SEND, "separate", cwd=other)
        self.assertNotEqual(self.call("graph", "status", cwd=other), graph_id)
        self.assertEqual(self.read(*HISTORY, cwd=other), [isolated])

        if self.cache.exists():
            shutil.rmtree(self.cache)
        shutil.rmtree(self.checkout)
        replacement = self.project("replacement")
        self.call("graph", "bind", "--id", graph_id, cwd=replacement)
        self.assertEqual(self.read(*HISTORY, cwd=replacement), [original])

    def test_missing_database(self):
        self.read(*SEND, "keep me")
        graph_id = self.call("graph", "status")
        database, = self.graphs.glob("*/graph.sqlite")
        self.assertEqual(database.parent.name, graph_id)
        database.rename(database.with_suffix(".backup"))
        self.call(*SEND, "new", error="missing")
        self.assertFalse(list(self.graphs.glob("*/graph.sqlite")))


if __name__ == "__main__":
    unittest.main()
