#!/usr/bin/env python3
"""Exercise launcher mode and cache behavior without running expensive builds."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


LAUNCHER = Path(__file__).resolve().parent.parent / "bin" / "rbel"


class LauncherModes(unittest.TestCase):
    def test_native_library_scheduling_default(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            build = root / "build.sh"
            shutil.copy2(LAUNCHER.parents[1] / "rbel-bootstrap/build.sh", build)
            (root / "compile_bel.py").write_text("")
            compiler = root / "rustc"
            compiler.write_text("""#!/bin/sh
case " $* " in
    *" rbel_startup_builder "*) cp /usr/bin/true "$RBEL_STARTUP_IMAGES/builder" ;;
    *) printf '%s\\n' "$@" ;;
esac
""")
            compiler.chmod(0o755)
            env = dict(os.environ, PATH=f"{root}:/usr/bin:/bin", RBEL_IMAGE_CACHE="")
            env.pop("RBEL_SCHEDULING", None)

            def enabled(*args):
                flags = subprocess.check_output(
                    [build, root / "output", *args], env=env, text=True).splitlines()
                self.assertIn("rbel_startup_images", flags)
                return 'feature="scheduling"' in flags

            self.assertTrue(enabled("--crate-type", "lib"))
            self.assertTrue(enabled("--crate-type=rlib", "--crate-name=rbel_host"))
            self.assertTrue(enabled("--target", "wasm32-wasip1", "--cfg", "rbel_wasm_embed"))
            self.assertFalse(enabled("--no-pgo"))
            self.assertFalse(enabled("--crate-type=rlib", "--target", "wasm32-wasip1"))
            self.assertFalse(enabled("--target=wasm32-unknown-unknown", "--crate-type", "lib"))
            env["RBEL_SCHEDULING"] = "0"
            self.assertFalse(enabled("--crate-type=rlib"))

    def test_host_build_failure_reports_once(self):
        builder = LAUNCHER.parents[2] / "projects/rbel-log/build.sh"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            # Bound output even if the EXIT trap writes back into its input.
            for name, command in {
                "rustc": "echo test-host",
                "cargo": "echo failed-build >&2; exit 1",
                "cat": 'head -c 1024 "$1"',
            }.items():
                tool = root / name
                tool.write_text("#!/bin/sh\n" + command + "\n")
                tool.chmod(0o755)
            result = subprocess.run(
                [builder, root / "host", "--no-pgo"], text=True, timeout=10,
                env=dict(os.environ, PATH=f"{root}:/usr/bin:/bin", TMPDIR=directory),
                capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(result.stderr, "failed-build\n")
            self.assertFalse(list(root.glob("rbel-log.*")))

    def test_modes_cache_invalidation_and_stdout(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "repo"
            bootstrap = root / "coworkers/rbel-bootstrap"
            pgo = bootstrap / "pgo"
            launcher = root / "coworkers/bin/rbel"
            for path in (launcher.parent, pgo, bootstrap / "scheduling", root / "areas/rbel",
                         root / "projects/cwp-launch/examples/document-edit"):
                path.mkdir(parents=True, exist_ok=True)
            shutil.copy2(LAUNCHER, launcher)
            for path in (bootstrap / "compile_bel.py", bootstrap / "stub.rs",
                         root / "areas/rbel/stub.bel", bootstrap / "scheduling/store.rs",
                         root / "projects/cwp-launch/examples/document-edit/trace.rbel.md"):
                path.write_text("fixture\n")
            fixtures = root / "areas/rbel/benchmark-fixtures"
            fixtures.mkdir()
            for name in ("read-text-one.txt", "read-text-small.txt"):
                (fixtures / name).write_text("fixture")
            for name in ("train.sh", "SHA256SUMS", "training-zero-nano.rbel.md",
                         "training.rbel.md", "training-text.rbel.md"):
                (pgo / name).write_text("fixture\n")
            build = bootstrap / "build.sh"
            build.write_text('''#!/bin/sh
printf '%s\\n' "$2" >> "$RBEL_TEST_BUILDS"
if [ "${2:-}" = --pgo ]; then echo 'training diagnostics'; fi
printf '#!/bin/sh\\necho "$RBEL_BUILD_MODE" > "$RBEL_TEST_MODE"\\n' > "$1"
printf 'printf "t\\\\n"\\n' >> "$1"
chmod +x "$1"
''')
            build.chmod(0o755)
            tools = Path(directory) / "tools"
            tools.mkdir()
            sysroot = Path(directory) / "sysroot"
            profdata = sysroot / "lib/rustlib/test-host/bin/llvm-profdata"
            profdata.parent.mkdir(parents=True)
            profdata.write_text("#!/bin/sh\necho profile-tool-v1\n")
            profdata.chmod(0o755)
            rustc = tools / "rustc"
            rustc.write_text(f'''#!/bin/sh
case "$*" in
  '--print sysroot') echo '{sysroot}' ;;
  '--print host-tuple') echo test-host ;;
  '-vV') echo test-compiler ;;
  *) exit 1 ;;
esac
''')
            rustc.chmod(0o755)
            builds = Path(directory) / "builds"
            env = dict(os.environ, PATH=f"{tools}:/usr/bin:/bin",
                       XDG_CACHE_HOME=str(Path(directory) / "cache"),
                       RBEL_TEST_BUILDS=str(builds), RBEL_TEST_MODE=str(root / "mode"))

            def run(mode):
                run_env = dict(env)
                run_env.pop("RBEL_BUILD_MODE", None)
                if mode is not None:
                    run_env["RBEL_BUILD_MODE"] = mode
                return subprocess.run([str(launcher), "--eval", "t"], cwd=root,
                                      env=run_env,
                                      capture_output=True, text=True, timeout=30)

            def check(mode, expected_builds):
                result = run(mode)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, "t\n")
                self.assertEqual(len(builds.read_text().splitlines()), expected_builds)
                expected = "baseline" if mode == "no-pgo" else mode or "combined"
                self.assertEqual((root / "mode").read_text().strip(), expected)

            supplied = root / "suite binary"
            supplied.write_text("#!/bin/sh\necho supplied\n")
            supplied.chmod(0o755)
            args = [str(launcher), "--benchmark-prebuilt", str(supplied)]
            result = subprocess.run(args, cwd=root, env=env, capture_output=True, text=True, check=True)
            self.assertEqual(result.stdout, "supplied\n")
            supplied.unlink()
            self.assertNotEqual(subprocess.run(args, cwd=root, env=env, capture_output=True).returncode, 0)
            self.assertFalse(builds.exists())
            check(None, 1)
            check("combined", 1)
            check("", 1)
            self.assertEqual(builds.read_text().splitlines(), ["--pgo"])
            example = root / "areas/rbel/test-live.rbel.md"
            example.write_text("first")
            check("pgo", 1)
            example.write_text("edited")
            check("pgo", 1)
            check("no-pgo", 2)
            self.assertEqual(builds.read_text().splitlines()[-1], "--no-pgo")
            check("baseline", 2)
            check("planner", 2)
            check(None, 2)
            (pgo / "training.rbel.md").write_text("changed\n")
            check("pgo", 3)
            (pgo / "train.sh").write_text("changed\n")
            check("pgo", 4)
            profdata.write_text("#!/bin/sh\necho profile-tool-v2\n")
            check("pgo", 5)
            check("no-pgo", 5)
            result = run("invalid")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("RBEL_BUILD_MODE must be baseline, pgo, planner or combined (default)", result.stderr)
            self.assertEqual(len(builds.read_text().splitlines()), 5)

            (root / "areas/rbel/test-native.rbel.md").write_text("registry")
            env.pop("RBEL_NATIVE_TESTS", None)
            for args in (["--catalog"], ["--list"], ["example"]):
                subprocess.run([launcher, "test", *args], cwd=root, env=env, check=True, capture_output=True)
            self.assertEqual(len(builds.read_text().splitlines()), 5)
            cases = [["example", "~@/areas/rbel/test-native.rbel.md#native-one"],
                     ["native-one"], [], ["--dir", "./areas/rbel/"],
                     ["--dir", str(root / "areas/rbel")], ["--dir", "areas/rbel"]]
            for index, args in enumerate(cases, 1):
                example.write_text(f"changed fixture {index}")
                subprocess.run([launcher, "test", *args], cwd=root, env=env, check=True, capture_output=True)
                self.assertEqual(builds.read_text().splitlines()[5:], ["--test"] * index)
            (root / "areas/rbel/test-native.rbel.md").unlink()
            subprocess.run([launcher, "test", "--register-native"], cwd=root, env=env,
                           check=True, capture_output=True)
            self.assertEqual(builds.read_text().splitlines()[5:], ["--test"] * (len(cases) + 1))

            (bootstrap / "scheduling/store.rs").write_text("changed")
            check("planner", 5 + len(cases) + 2)

            # Project runs share the launcher cache, but use their own
            # executable, host inputs, mode and project arguments.
            host = root / "projects/rbel-log"
            project = root / "my project"
            for name in ("Cargo.toml", "Cargo.lock", "src/main.rs",
                         "log.rbel.md", "runner.rbel.md", "../../coworkers/rbel-host/Cargo.toml",
                         "../../coworkers/rbel-host/build.rs", "../../areas/cwr/adapters/graph-log.rbel.md"):
                file = host / name
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text("fixture")
            project.mkdir()
            (project / "cwr.rbel.md").write_text("fixture")
            cargo = tools / "cargo"
            cargo.write_text("#!/bin/sh\necho test-cargo\n")
            cargo.chmod(0o755)
            builder = host / "build.sh"
            builder.write_text("""#!/bin/sh
echo "$2" >> "$RBEL_TEST_BUILDS"
echo 'building project'
cat > "$1" <<'EOF'
#!/bin/sh
echo "$RBEL_BUILD_MODE" > "$RBEL_TEST_MODE"
printf '%s\\n' "$@"
EOF
chmod +x "$1"
""")
            builder.chmod(0o755)
            builds.write_text("")
            env.pop("RBEL_BUILD_MODE", None)
            env.pop("RBEL_LOG", None)
            args = [launcher, "run", project]
            def launch(*extra):
                return subprocess.run([*args, *extra], env=env, text=True,
                                      capture_output=True, timeout=10, check=True).stdout.splitlines()

            self.assertEqual(launch(), ["--project", str(project.resolve()),
                                        str(project.resolve() / ".rbel.sqlite")])
            self.assertEqual((root / "mode").read_text().strip(), "combined")
            env.update(RBEL_LOG="other file.sqlite", RBEL_BUILD_MODE="pgo")
            (project / "cwr.rbel.md").write_text("edited")
            self.assertEqual(launch("console"), ["--project", str(project.resolve()),
                                                 "other file.sqlite", "console"])
            self.assertEqual(builds.read_text().splitlines(), ["--pgo"])
            env["RBEL_BUILD_MODE"] = "combined"
            launch()
            self.assertEqual((root / "mode").read_text().strip(), "combined")
            env["RBEL_BUILD_MODE"] = "planner"
            launch()
            self.assertEqual((root / "mode").read_text().strip(), "planner")
            env["RBEL_BUILD_MODE"] = "no-pgo"
            launch()
            (pgo / "training.rbel.md").write_text("updated corpus")
            launch()
            env["RBEL_BUILD_MODE"] = "pgo"
            launch()
            (host / "runner.rbel.md").write_text("updated embedded runner")
            launch()
            self.assertEqual(builds.read_text().splitlines(), ["--pgo", "--no-pgo", "--pgo", "--pgo"])
            env["RBEL_BUILD_MODE"] = "invalid"
            with self.assertRaises(subprocess.CalledProcessError):
                launch()


if __name__ == "__main__":
    unittest.main()
