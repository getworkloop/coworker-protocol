"""Desktop gets only the visible source position, live and after reconnect."""
import json
from pathlib import Path
import tempfile
import unittest

from test_coworkers import client, running


class DesktopIntent(unittest.TestCase):
    def test_change_and_resume(self):
        with tempfile.TemporaryDirectory() as tmp:
            room = Path(tmp) / "room"
            with running(room) as port, client(room, port, "dan") as (_, send, _, writer):
                with client(room, port, "randall") as (_, listen, _, reader):
                    for request in (send, listen):
                        self.assertEqual(json.loads(request("subscribe-intents\nlist-coworkers"))[0], "coworkers")
                    notice = send(["save", "conversation-intent", [1, 0, [[0, "Purpose", "Private body"]]]])
                    self.assertEqual(notice[0], "intent_changed")
                    self.assertEqual(json.loads(reader.readline()), notice)
                    saved = json.loads(writer.readline())
                    self.assertEqual(saved[:3], ["conversation-intent", "save", 1])
                    self.assertEqual(notice[1], [1, saved[3], "dan"])
                    self.assertEqual(send(["read", "conversation-intent", [1, 0]])[0], "conversation-intent")
                    cleared = send(["clear", "conversation-intent", [1, saved[3], []]])
                    self.assertEqual(json.loads(reader.readline()), cleared)
                    self.assertGreater(cleared[1][1], saved[3])
                    self.assertEqual(json.loads(writer.readline())[1], "clear")
                with client(room, port, "randall", resume=True) as (_, listen, history, _):
                    self.assertEqual(json.loads(listen("subscribe-intents")), cleared)
                    self.assertEqual(listen()[0], "coworkers")
                    self.assertFalse(any(frame[0] == "message" for frame in history))
