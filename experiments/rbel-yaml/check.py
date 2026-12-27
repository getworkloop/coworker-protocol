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

from input_values import expression

HERE = Path(__file__).resolve().parent
CLI = Path("tmp/rbel").resolve()


def parse(data):
    return YAML(typ="safe", pure=True).load(data)


def run(document):
    return subprocess.check_output([CLI, document])


def encode(data):
    with tempfile.TemporaryDirectory() as directory:
        doc = Path(directory) / "input.rbel.md"
        doc.write_text(f"""```rbel code
(set input {expression(data)})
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
        scripts = (step.get("run", "") for job in self.original["jobs"].values()
                   for step in job.get("steps", []))
        self.assertEqual(result.count(b'"run": |2+'), sum(s.endswith("\n") for s in scripts))
        lint(result)

    def test_required_configuration_check(self):
        jobs = self.original["jobs"]
        step, = [s for s in jobs["configuration"]["steps"] if s.get("id") == "config"]
        self.assertEqual(step["run"], "coworkers/bin/cwr config check")
        for key in ("documents", "actions", "reference-behavior"):
            with self.subTest(job=key):
                self.assertEqual(jobs[key]["needs"], ["configuration"])
                self.assertIn(key, jobs["release"]["needs"])
        self.assertEqual(jobs["native-tests"]["needs"],
                         ["native-suite", "default-build", "configuration"])
        gate = jobs["native-tests"]["steps"][0]["run"]
        self.assertIn("test '${{ needs.configuration.result }}' = success", gate)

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
        steps = [
            {
                "uses": "actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803",
                "with": {"persist-credentials": False},
            },
            {
                "name": "Check published Bel source",
                "run": (
                    "python3 projects/bel-source-completion/check-source.py\n"
                    "python3 -m unittest discover -s projects/bel-source-completion "
                    "-p 'test_compare*.py'\n"
                ),
            },
        ]
        for key, runner, name in [
            ("linux", "ubuntu-latest", "true"),
            ("mac", "macos-latest", 'Build: "native"'),
        ]:
            self.assertEqual(
                jobs[key],
                {"name": name, "runs-on": runner, "steps": steps},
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

    def test_ambiguous_rows(self):
        for rows in [[["a", "b"], ["c", "d"]], [["a", "b", "c"]]]:
            with self.assertRaisesRegex(ValueError, "mapping"):
                expression({"rows": rows})

    def test_scripts(self):
        self.check_types(
            [
                {"script": ("  echo café\n\n" * 128) + "done\n"},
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

    def test_integer_representations(self):
        numbers = """(list (rbel/integer/from-text "12345678901234567890")
                                 (+ (rbel/decimal/from-text "1.0") 1)
                                 (rbel/decimal/from-text "-2.0"))"""
        expression = f"(rbel/write-text (std/yaml/encode {numbers}) rbel/stdout)"
        output = subprocess.check_output([CLI, "--eval", expression])
        self.assertEqual(
            output.splitlines()[:3], [b"- 12345678901234567890", b"- 2", b"- -2"]
        )

    def test_unpaired_surrogate(self):
        # Check the length so printing the result cannot trigger the error.
        expression = r"""(let ch (rbel/char-from-codepoint (rbel/integer/from-text "55296"))
                            (length (std/yaml/encode (list ch \lf))))"""
        result = subprocess.run(
            [CLI, "--eval", expression], check=False, capture_output=True
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"unpaired surrogate", result.stderr)

    def test_invalid(self):
        for value, error in [
            ("""'(("x" "") ("x" 2))""", "duplicate-yaml-key"),
            ("'((\"key\" 1) (1 2))", "invalid-yaml-field"),
            ("""'(("x" 1 2))""", "invalid-yaml-field"),
            ("'(unknown)", "unsupported-yaml-value"),
            ('(rbel/decimal/from-text "0.5")', "unsupported-yaml-value"),
            ("(list (rbel/char-from-codepoint 133))", "unsupported-yaml-character"),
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
