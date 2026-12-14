"""Exercise the same RBel view as the local browser without touching a real round."""
import json
import tempfile
import unittest
from pathlib import Path

import room


class Round(unittest.TestCase):
    def setUp(self):
        self.state = json.loads((room.HERE / "demo.json").read_text())
        self.state.update(marks=[], decisions=[])
        for sample in self.state["samples"]:
            sample["text"] = "⛴️ 🛟\n" + sample["text"]

    def test_comparison(self):
        state = self.state
        for i in range(3):
            text = state["samples"][i]["text"]
            room.apply(state, {"mark": [i, 5, 15, text[5:15], -1 if i == 2 else 1,
                                        "" if i else "Try <this>", "Opening"]})
        page = room.render(state).decode()
        self.assertIn("Contrasting marks", page)
        self.assertIn("Try &lt;this&gt;", page)
        self.assertNotIn("Original", page)
        self.assertEqual(page.count("<template>"), 6)
        for choice in ("try", "skip"):
            room.apply(state, {"decision": ["Opening", "A specific question?", choice]})
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "round.json"
            room.save(path, state)
            restored = json.loads(path.read_text())
            self.assertEqual(restored, state)
            page = room.render(restored).decode()
            self.assertIn("Declined", page)
            self.assertIn("A specific question?", page)
            self.assertNotIn("Selected", page)

    def test_wrong_passage(self):
        with self.assertRaises(ValueError):
            room.apply(self.state, {"mark": [0, 1, 4, "bad", 1, "", "Ending"]})
        self.assertEqual(self.state["marks"], [])


if __name__ == "__main__":
    unittest.main()
