# /// script
# dependencies = ["ruamel.yaml==0.19.1"]
# ///
"""From the repo root, run uv run experiments/rbel-yaml/check.py tmp/rbel with actionlint on PATH."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from ruamel.yaml import YAML

HERE = Path(__file__).resolve().parent
CLI = Path("tmp/rbel").resolve()


def parse(data):
    return YAML(typ="safe", pure=True).load(data)


def run(document):
    return subprocess.check_output([CLI, document])


def encode(data):
    # Supply tagged RBel values via the JSON bridge. Only RBel emits YAML.
    literal = json.dumps(json.dumps(data, ensure_ascii=False), ensure_ascii=False)
    with tempfile.TemporaryDirectory() as directory:
        doc = Path(directory) / "input.rbel.md"
        doc.write_text(f"""```rbel code
(set input (rbel/json (list 'decode {literal})))
(set written (rbel/write-text (std/yaml/encode input) rbel/stdout))
```
""")
        return run(doc)


def lint(data):
    subprocess.run(["actionlint", "-"], input=data, check=True)


class TestYaml(unittest.TestCase):
    def setUp(self):
        self.original = parse(
            (HERE.parents[1] / ".github/workflows/rbel-tests.yml").read_bytes()
        )

    def check_types(self, data):
        result = encode(data)
        self.assertTrue(result.endswith(b"\n"))
        # JSON comparison also catches Python's True == 1 and False == 0.
        self.assertEqual(
            json.dumps(parse(result), sort_keys=True), json.dumps(data, sort_keys=True)
        )
        return result

    def test_workflow(self):
        result = self.check_types(self.original)
        self.assertEqual(result, encode(self.original))
        self.assertEqual(result.count(b'"run": |2+'), 2)
        lint(result)

    def test_jobs(self):
        path = HERE / "jobs.rbel.md"
        result = run(path)
        self.assertEqual(result, run(path))
        lint(result)
        workflow = parse(result)
        self.assertEqual(workflow["on"], {"pull_request": None})
        self.assertEqual(workflow["permissions"], {"contents": "read"})
        jobs = workflow["jobs"]
        self.assertEqual(list(jobs), ["linux", "mac"])
        native = self.original["jobs"]["native-tests"]["steps"]
        for key, runner, name in [
            ("linux", "ubuntu-latest", "true"),
            ("mac", "macos-latest", 'Build: "native"'),
        ]:
            self.assertEqual(
                jobs[key],
                {"name": name, "runs-on": runner, "steps": [native[0], native[3]]},
            )

    def test_scalars_and_empty_collections(self):
        self.check_types(
            [
                "",
                "true",
                "off",
                "null",
                "~",
                "00",
                "1e9",
                "2026-12-14",
                " # comment",
                "a: b",
                'quote " and \\',
                "café ☃",
                "👾",
                "a\0b",
                False,
                True,
                None,
                0,
                -42,
                [],
                {},
                {"on": "yes", "": ""},
            ]
        )

    def test_scripts(self):
        self.check_types(
            [
                "a\nb",
                "a\nb\n",
                "\n",
                "\n\n",
                "\n  a\n\nb\n\n",
                "  echo hi\n  ",
                "a\r\nb\n",
                "x\t\ny",
                "---\n...\n",
            ]
        )

    def test_root_values(self):
        for value in ["true", "  leading\nnext", "\n", {}, []]:
            with self.subTest(value=value):
                self.check_types(value)

    def test_invalid(self):
        for value, error in [
            ("""'(object ("x" "") ("x" 2))""", "duplicate-yaml-key"),
            ("'(object (1 2))", "invalid-yaml-field"),
            ("""'(object ("x" 1 2))""", "invalid-yaml-field"),
            ("'(array unknown)", "unsupported-yaml-value"),
            ("(list (car (nth 134 chars)))", "unsupported-yaml-character"),
        ]:
            result = subprocess.run(
                [CLI, "--eval", f"(std/yaml/encode {value})"],
                check=False,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(error, result.stderr)


if __name__ == "__main__":
    CLI = Path(sys.argv.pop(1)).resolve()
    unittest.main()
