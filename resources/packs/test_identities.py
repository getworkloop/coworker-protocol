"""Check allocation history without changing a checkout."""
import unittest
from pathlib import Path
from uuid import UUID

from identities import FILE, generate, parse, render


class Allocations(unittest.TestCase):
    def test_preserved(self):
        folder = Path(__file__).parent / "workloop"
        source = (folder / "pack.rbel.md").read_text()
        prior = (folder / FILE).read_text()
        self.assertEqual(prior, generate(source, prior, prior))
        ids, history = parse("workloop", prior)
        for damaged in [dict(ids, **{"~conversation": ids["~person"]}),
                        {k: v for k, v in ids.items() if k != "~conversation"}]:
            with self.assertRaises(ValueError):
                generate(source, render("workloop", damaged, history), prior, ["~conversation"])
        with self.assertRaises(ValueError):
            generate(source, render("workloop", ids, {}), prior)

    def test_lifecycle(self):
        source = """(namespace teamworkloop)
```rbel code bind=organization
'(~org "Team" ~one)
```
```rbel code bind=people
'((~one "One"))
```
```rbel code bind=conversations
'()
```
```rbel code bind=permissions
'()
```"""
        ids = {name: f"01940000-0000-7000-8000-{i:012d}"
               for i, name in enumerate(["~teamworkloop", "~org", "~one"])}
        old = render("teamworkloop", ids, {})
        renamed = source.replace("~one", "~first")
        new = generate(renamed, old, old, renames=[("~one", "~first")])
        self.assertEqual(parse("teamworkloop", new)[0]["~first"], ids["~one"])
        for name in ("~one", "~first"):
            with self.assertRaises(ValueError):
                generate(renamed.replace('(~first "One")',
                         f'(~first "One") ({name} "Other")'), new, old, [name])
        more = renamed.replace('(~first "One")', '(~first "One") (~two "Two")')
        added = generate(more, new, new, ["~two"])
        value = parse("teamworkloop", added)[0]["~two"]
        self.assertEqual(UUID(value).version, 7)
        self.assertNotIn(value, ids.values())
        self.assertEqual(generate(more, added, added), added)


if __name__ == "__main__":
    unittest.main()
