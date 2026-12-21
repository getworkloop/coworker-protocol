"""Run with python3 config/test_ci.py after building the CLI with --no-pgo."""
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("RBEL_TEST_BINARY", ROOT / "tmp/rbel")).resolve()
NAMES = Path("infra/github/ci.json")
NATIVE = Path(".github/workflows/rbel-tests.yml")
JEV = Path(".github/workflows/jev-shadow.yml")
LINK = Path(".github/workflows/link-stack.yml")
OWNERS = Path(".github/CODEOWNERS")
RULES = Path("infra/github/rulesets.tf.json")
TIMING = Path(".github/workflows/rbel-timing.yml")
OUTPUTS = (NAMES, NATIVE, JEV, LINK, TIMING, OWNERS, RULES)


class DocumentArguments(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.binary = self.root / "Randall's CLI with spaces"
        self.binary.symlink_to(BINARY)

    def invoke(self, *args, status=0):
        timeout = 90 if args and args[0] in ("config/ci.rbel.md", "config/all.rbel.md") else 10
        result = subprocess.run([self.binary, *args], cwd=self.root, capture_output=True,
                                text=True, timeout=timeout)
        self.assertEqual(result.returncode, status, result.stderr)
        return result

    def test_arguments(self):
        path = self.root / "args.rbel.md"
        path.write_text('''```rbel code
rbel/args
(= rbel/args '("--check" "" "two words"))
```
''')
        self.assertEqual(self.invoke(path).stdout, "nil\nnil\n")
        self.assertEqual(self.invoke(path, "--check", "", "two words").stdout,
                         '("--check" nil "two words")\nt\n')

    def test_discovery_and_live_edits(self):
        root = self.root / "areas/rbel"
        root.mkdir(parents=True)
        path = root / "test-live.rbel.md"
        source = 'A "λ" check.\n\n```rbel example=live\n"λ"\n=> "λ"\n```\n'
        path.write_text(source)
        (root / "unrelated.rbel.md").write_text(source)
        self.assertEqual(self.invoke("test", "--list").stdout, "~@/areas/rbel/test-live.rbel.md#live\n")
        case, = json.loads(self.invoke("test", "--catalog").stdout)
        self.assertEqual(case["description"], 'A "λ" check.')
        self.assertIn('=> "λ"', case["example"])
        self.assertEqual(case["line"], 3)
        self.assertEqual(case["path"], "~@/areas/rbel/test-live.rbel.md")
        self.assertIn("1 passed", self.invoke("test").stdout)
        path.write_text(source.replace('=> "λ"', '=> nil') +
                        '\n```rbel example=next\nt\n=> t\n```\n')
        self.assertIn("1 passed", self.invoke("test", "next").stdout)
        self.invoke("test", "missing", status=1)
        failed = self.invoke("test", status=1)
        self.assertIn("test ~@/areas/rbel/test-live.rbel.md#live ... FAILED", failed.stdout)
        self.assertIn("test ~@/areas/rbel/test-live.rbel.md#next ... ok", failed.stdout)
        self.assertIn(" ms)", failed.stdout)
        self.assertIn("test-live.rbel.md:3", failed.stderr)

    def test_rooted_example(self):
        root = self.root / "areas/rbel"
        root.mkdir(parents=True)
        source = "```rbel example=same\nt\n=> t\n```\n"
        (root / "test-a.rbel.md").write_text(source + source.replace("same", "other"))
        (root / "test-b.rbel.md").write_text(source.replace("=> t", "=> nil"))
        refs = self.invoke("test", "--list").stdout.splitlines()
        catalog = json.loads(self.invoke("test", "--catalog").stdout)
        self.assertEqual(refs, [case["ref"] for case in catalog])
        self.assertIn("ambiguous", self.invoke("test", "same", status=1).stderr)
        self.assertIn("2 passed, 1 failed", self.invoke("test", status=1).stdout)
        ref = "~@/areas/rbel/test-a.rbel.md#same"
        self.assertIn(ref, refs)
        self.assertIn("1 passed, 0 failed", self.invoke("test", "--dir", "areas/rbel", ref).stdout)
        (root / "test-b.rbel.md").write_text("malformed")
        self.assertIn("1 passed, 0 failed", self.invoke("test", ref).stdout)
        for bad in [ref[:-4], ref + "x", ref[3:], ref.replace("areas", "areas/../areas")]:
            self.invoke("test", bad, status=1)

    def test_example_isolation_and_invalid_suites(self):
        def run(*args, status=1):
            return self.invoke("test", "--dir", ".", *args, status=status)

        run()
        path = self.root / "test-only.rbel.md"
        path.write_text("```rbel example=a\n(set + (fn args 0))\n```\n")
        run()
        source = "```rbel example=a\n(do (set + (fn args 0)) (+ 1 1))\n=> 0\n```\n"
        path.write_text(source + "```rbel example=b\n(+ 1 1)\n=> 2\n```\n")
        self.assertIn("2 passed", run(status=0).stdout)
        for invalid in ["", "a#b"]:
            path.write_text(source.replace("example=a", "example=" + invalid))
            self.assertIn("nonempty example name", run("--list").stderr)
        path.write_text(source * 2)
        self.assertIn("duplicate", run("--list").stderr)
        path.write_text(source.replace("example=a", "example"))
        run()
        path.write_text(source.rstrip()[:-3])
        run()

    def test_mixed_selection_and_registry_drift(self):
        from unittest.mock import patch
        root = self.root / "areas/rbel"
        root.mkdir(parents=True)
        (root / "test-a.rbel.md").write_text("```rbel example=live\nt\n=> t\n```\n")
        suite = self.root / "test binary"
        suite.write_text("""#!/bin/sh
if [ "$1" = --list ]; then
  printf 'a::one_test: test\\na::two: test\\n\\n2 tests, 0 benchmarks\\n'
  exit
fi
[ "$RUST_TEST_THREADS" = 2 ] || exit 1
echo "$@" >> calls
case "$*" in
  *a::two*) echo 'test a::two ... FAILED'
    echo 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out;'
    exit 101 ;;
  *) printf '\\377test a::one_test ... ok\\n'
    echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out;' ;;
esac
""")
        suite.chmod(0o755)
        with patch.dict(os.environ, RBEL_NATIVE_TESTS=str(suite), RUST_TEST_THREADS="1"):
            registry = root / "test-native.rbel.md"
            doc = self.invoke("test", "--register-native").stdout
            registry.write_text(doc)
            catalog = json.loads(self.invoke("test", "--catalog").stdout)
            self.assertEqual(len(catalog), 3)
            refs = {case["name"]: case["ref"] for case in catalog}
            self.invoke("test", "native-one-test", "missing", status=1)
            self.invoke("test", "native-one-test", refs["native-one-test"], status=1)
            self.assertFalse((self.root / "calls").exists())
            result = self.invoke("test", "live", refs["native-one-test"])
            self.assertIn("2 passed, 0 failed", result.stdout)
            self.assertEqual((self.root / "calls").read_text().splitlines(),
                             ["--exact --color never --format pretty a::one_test"])
            result = self.invoke("test", "native-two", "live", status=1)
            self.assertIn("1 passed, 1 failed", result.stdout)
            self.assertIn("incomplete", self.invoke("test", status=1).stderr)
            registry.write_text(doc.replace("a::one_test", "a::missing"))
            self.assertIn("regenerate", self.invoke("test", status=1).stderr)

    def test_manual_timing(self):
        from unittest.mock import patch
        tools = self.root / "tmp/timing"
        tools.mkdir(parents=True)
        (tools / "rbel").symlink_to(self.binary)
        (tools / "build.json").write_text('{"started":0,"finished":1}')
        suite = tools / "rbel-tests"
        suite.write_text("""#!/bin/sh
if [ "$1" = --list ]; then
  printf 'a::one: test\\n\\n1 test, 0 benchmarks\\n'
  exit
fi
echo 'test a::one ... ok <1.234s>'
echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;'
""")
        suite.chmod(0o755)
        root = self.root / "areas/rbel"
        root.mkdir(parents=True)
        (root / "test-live.rbel.md").write_text("```rbel example=live\nt\n=> t\n```\n")
        with patch.dict(os.environ, RBEL_NATIVE_TESTS=str(suite)):
            doc = self.invoke("test", "--register-native").stdout
        (root / "test-native.rbel.md").write_text(doc)

        def timing(label):
            return subprocess.run([ROOT / "config/time_suite.py", label], cwd=self.root,
                                  text=True, capture_output=True, timeout=10)

        for label in ("full-1", "full-2", "full-3", "split-1", "split-2", "report"):
            result = timing(label)
            self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("2 tests passed exactly once", result.stdout)
        self.assertIn("1.234s", result.stdout)
        shutil.copyfile(tools / "split-1.json", tools / "split-2.json")
        self.assertIn("duplicate or unexpected", timing("report").stderr)

    def prepare_ci(self):
        shutil.copytree(ROOT / "config", self.root / "config")
        for path in OUTPUTS:
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(b"local edits")
        return self.root / "config/ci.rbel.md"

    def snapshot(self):
        def state(path):
            if not path.exists():
                return None
            stat = path.stat()
            return path.read_bytes(), stat.st_ino, stat.st_mtime_ns
        return [state(self.root / path) for path in OUTPUTS]

    def test_output_validation(self):
        document = self.prepare_ci()
        before = self.snapshot()
        pair = '("infra/github/ci.json" "updated")'
        for outputs, expected in [
            ('()', "Expected a list of output files"),
            (f'({pair} ("missing text"))', "Expected a nonempty output path and text"),
            (f'({pair} {pair})', "Duplicate output path: infra/github/ci.json"),
        ]:
            document.write_text(f"""```rbel code
(set generator (require "generate.rbel.md"))
(set result (config/run "config/ci.rbel.md" (fn () '{outputs})))
```
""")
            for args in [(), ("--check",)]:
                with self.subTest(outputs=outputs, args=args):
                    failure = self.invoke("config/ci.rbel.md", *args, status=1)
                    self.assertIn(expected, failure.stderr)
                    self.assertEqual(self.snapshot(), before)

    def test_invalid_configuration(self):
        document = self.prepare_ci()
        source = document.read_text()
        before = self.snapshot()
        for old, new, expected in [
            ('"native-tests"', '"bad id"', ("Invalid job ID 'bad id'", "Missing job ID 'native-tests'")),
            ('"native-tests"', '""', ("Invalid job ID ''",)),
            ('"native-tests"', '"workflow"', ("Invalid job ID 'workflow'",)),
            ('"native-tests"', '42', ("Invalid job ID", "42")),
            ('"native-tests"', '"terraform"', ("Duplicate job ID: terraform",)),
            ('"Bel reference behavior"', '', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '"one" "two"', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '42', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '"   "', ("Invalid job name", "reference-behavior", "'   '")),
            ('"Bel reference behavior"', '"${{ x }}"', ("Invalid job name", "reference-behavior")),
            ('"Bel reference behavior"', '"GitHub Terraform configuration"',
             ("Duplicate job name", "GitHub Terraform configuration", "terraform", "reference-behavior")),
        ]:
            document.write_text(source.replace(old, new, 1))
            for args in [(), ("--check",)]:
                with self.subTest(value=new, args=args):
                    result = self.invoke("config/ci.rbel.md", *args, status=1)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("config/ci.rbel.md", result.stderr)
                    for message in expected:
                        self.assertIn(message, result.stderr)
                    self.assertEqual(self.snapshot(), before)

    def test_review_policy(self):
        rules = json.loads((ROOT / RULES).read_text())["resource"]["github_repository_ruleset"]
        review = rules["code_owners"]
        self.assertEqual(review["conditions"]["ref_name"]["include"], ["refs/heads/main"])
        self.assertEqual(review["bypass_actors"], {
            "actor_id": "20937381", "actor_type": "Team", "bypass_mode": "pull_request"})
        pr = review["rules"]["pull_request"]
        self.assertTrue(pr["require_code_owner_review"])
        self.assertEqual(pr["required_approving_review_count"], 0)
        self.assertTrue(rules["linear_all_branches"]["rules"]["required_linear_history"])
        checks = rules["native_tests"]["rules"]["required_status_checks"]
        self.assertIn('jobs["native-tests"]', checks["required_check"]["context"])
        paths = {}
        for line in (ROOT / OWNERS).read_text().splitlines():
            if line and not line.startswith("#"):
                pattern, *owners = line.split()
                paths[pattern] = " ".join(owners)
        for path in ("/.github/CODEOWNERS", "/.github/workflows/", "/config/ci.rbel.md",
                     "/infra/github/", "/coworkers/test-selection/", "INTENT.protected.rbel.md"):
            self.assertEqual(paths[path], "@getworkloop/production-controls")
        self.assertNotIn("INTENT.md", paths)
        vm = "/coworkers/rbel-bootstrap/**/*.rs"
        self.assertEqual(paths[vm], "@getworkloop/production-controls")
        for path in ("/coworkers/rbel-bootstrap/planner/**/*.rs",
                     "/coworkers/rbel-bootstrap/planner_stats.rs"):
            self.assertEqual(paths[path], "")
            self.assertGreater(list(paths).index(path), list(paths).index(vm))

    def test_jev_follows_workflow_rename(self):
        document = self.prepare_ci()
        document.write_text(document.read_text().replace("RBel tests", "Native checks", 1))
        self.invoke("config/ci.rbel.md")
        self.assertEqual(json.loads((self.root / NAMES).read_text())["workflow"], "Native checks")
        self.assertIn('"name": "Native checks"', (self.root / NATIVE).read_text())
        self.assertIn('"workflows":\n      - "Native checks"', (self.root / JEV).read_text())

    def test_unicode_names(self):
        document = self.prepare_ci()
        label = "Cafe\u0301 ✈️"
        document.write_text(document.read_text().replace("Bel reference behavior", label))
        self.invoke("config/ci.rbel.md")
        for path in (NAMES, NATIVE):
            self.assertIn(label, (self.root / path).read_text())

    def test_required_job_cannot_be_renamed_in_both_tables(self):
        document = self.prepare_ci()
        document.write_text(document.read_text().replace('"native-tests"', '"renamed"', 2))
        before = self.snapshot()
        failure = self.invoke("config/ci.rbel.md", status=1)
        self.assertIn("Missing job ID 'native-tests'", failure.stderr)
        self.assertEqual(self.snapshot(), before)

    def test_unwritable_destination(self):
        self.prepare_ci()
        first, second = self.root / NAMES, self.root / NATIVE
        second.unlink()
        second.mkdir()
        result = self.invoke("config/ci.rbel.md", status=1)
        self.assertIn(str(NATIVE), result.stderr)
        self.assertEqual(first.read_bytes(), b"local edits")
        self.assertTrue(second.is_dir())

    def test_symlink_destination(self):
        self.prepare_ci()
        first, second = self.root / NAMES, self.root / NATIVE
        second.unlink()
        second.symlink_to(first)
        before = self.snapshot()
        for args in [(), ("--check",)]:
            result = self.invoke("config/ci.rbel.md", *args, status=1)
            self.assertIn(str(NATIVE), result.stderr)
            self.assertTrue(second.is_symlink())
            self.assertEqual(self.snapshot(), before)

    def test_wrangler(self):
        shutil.copytree(ROOT / "config", self.root / "config")
        document = "config/wrangler.rbel.md"
        path = Path("experiments/async-host/wrangler.toml")
        target = self.root / path
        target.parent.mkdir(parents=True)
        target.write_bytes(b"local edits")
        stale = self.invoke(document, "--check", status=1)
        self.assertIn(f"Stale: {path}", stale.stderr)
        self.assertIn(document, stale.stderr)
        self.assertEqual(target.read_bytes(), b"local edits")
        self.assertEqual(self.invoke(document).stdout, "")
        self.assertEqual(target.read_bytes(), (ROOT / path).read_bytes())
        self.assertEqual(self.invoke(document, "--check").stdout, "")

    def test_all(self):
        self.prepare_ci()
        document = "config/all.rbel.md"
        worker = Path("experiments/async-host/wrangler.toml")
        site = Path("site/site.json")
        wasm = Path("areas/rbel/integrations/typescript/build-wasm.sh")
        source = wasm.with_suffix(".rbel.md")
        paths = (*OUTPUTS, worker, site, wasm)
        for path in (worker, site, wasm):
            (self.root / path.parent).mkdir(parents=True)
        shutil.copyfile(ROOT / "site/site.rbel.md", self.root / "site/site.rbel.md")
        shutil.copyfile(ROOT / source, self.root / source)
        before = self.snapshot()
        failure = self.invoke(document, "--check", status=1)
        self.assertIn("Stale: " + ", ".join(map(str, paths)), failure.stderr)
        self.assertIn("Regenerate from the repository root: cwr config generate", failure.stderr)
        self.invoke(document, "--unknown", status=1)
        self.assertEqual(self.snapshot(), before)
        for path in (worker, site, wasm):
            self.assertFalse((self.root / path).exists())
        self.invoke(document)
        for path in paths:
            self.assertEqual((self.root / path).read_bytes(), (ROOT / path).read_bytes())
        self.invoke(document, "--check")

    def test_ci(self):
        shutil.copytree(ROOT / "config", self.root / "config")
        for path in OUTPUTS:
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        document = "config/ci.rbel.md"
        self.invoke(document)
        for path in OUTPUTS:
            self.assertEqual((self.root / path).read_bytes(), (ROOT / path).read_bytes())
        self.invoke(document, "--check")
        stale, missing = self.root / NAMES, self.root / NATIVE
        (self.root / JEV).write_bytes(b"stale")
        (self.root / LINK).unlink()
        (self.root / TIMING).unlink()
        (self.root / OWNERS).unlink()
        (self.root / RULES).write_bytes(b"stale")
        stale.write_bytes(b"stale")
        missing.unlink()
        before = self.snapshot()
        for args in [("--check",), ("--unknown",), ("--check", "--unknown"), ("--check", ""), ("",)]:
            failure = self.invoke(document, *args, status=1)
            self.assertIn("Stale:" if args == ("--check",) else "Usage:", failure.stderr)
            self.assertEqual(failure.stdout, "")
            if args == ("--check",):
                self.assertIn("Stale: " + ", ".join(map(str, OUTPUTS)), failure.stderr)
                command = failure.stderr.split("Regenerate from the repository root: ")[1].splitlines()[0]
                self.assertEqual(shlex.split(command), [str(self.binary), document])
            self.assertEqual(self.snapshot(), before)
        subprocess.run(shlex.split(command), cwd=self.root, check=True, timeout=90)
        self.assertEqual(self.invoke(document, "--check").stderr, "")
        for path in OUTPUTS:
            self.assertEqual((self.root / path).read_bytes(), (ROOT / path).read_bytes())


if __name__ == "__main__":
    unittest.main()
