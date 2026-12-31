"""Run the real bootstrap script with a small host image builder and target compiler."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from zipfile import ZipFile


HERE = Path(__file__).resolve().parent

COMPILER = """#!/bin/sh
set -eu
if [ "$1" = -vV ]; then echo "${COMPILER_ID:-compiler-v1}"; exit; fi
prev=
for arg do
    if [ "$prev" = -o ]; then OUTPUT=$arg; fi
    prev=$arg
done
case " $* " in
  *" --cfg rbel_startup_builder "*)
    echo builder >> "$CALLS"
    cp "$TOOLS/generate" "$OUTPUT"
    chmod +x "$OUTPUT" ;;
  *)
    echo runtime >> "$CALLS"
    cat "$RBEL_STARTUP_IMAGES"/*.rbs > "$OUTPUT" ;;
esac
"""

BUILDER = """#!/bin/sh
set -eu
for name in router library eval repl; do
    cat "$1/compiled.rs" > "$1/$name.rbs"
done
case "${FAULT:-}" in
    fail) exit 1 ;;
    empty) : > "$1/router.rbs" ;;
    mutate) echo edited >> coworkers/rbel-bootstrap/bootstrap.rs ;;
esac
"""


class ImageCacheTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name)
        self.root = self.base / "test checkout"
        self.bootstrap = self.root / "coworkers/rbel-bootstrap"
        self.bootstrap.mkdir(parents=True)
        for name in ("build.sh", "cache_images.py"):
            shutil.copy2(HERE / name, self.bootstrap / name)
        (self.bootstrap / "pgo").mkdir()
        (self.bootstrap / "pgo/train.sh").write_text(
            'check_training_tools() { :; }\n'
            'train_native_runtime() { test "$RBEL_BUILD_MODE" = pgo || exit 1; '
            'test -z "${RBEL_PLANNER_STATS+x}" || exit 1; echo train >> "$CALLS"; '
            'build_runtime "$work/instrumented" -C profile-generate; }\n')
        (self.bootstrap / "compile_bel.py").write_text(
            'import os, sys\nfrom pathlib import Path\nPath(sys.argv[1]).write_text(os.getenv("CODE", "ok"))\n')
        for path in ("coworkers/rbel-bootstrap/bootstrap.rs", "areas/rbel/std/bel.rbel.md",
                     "areas/cwr/discovery.rbel.md",
                     "areas/cwr/legacy-conversations.rbel.md",
                     "projects/cwp-launch/examples/document-edit/trace.rbel.md", "flake.lock"):
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text("fixture")
        (self.base / "rustc").write_text(COMPILER)
        (self.base / "rustc").chmod(0o700)
        (self.base / "generate").write_text(BUILDER)
        self.cache = self.base / "image cache"
        self.calls = self.base / "calls"

    def build(self, name, *args, checkout=None, mode="--no-pgo", **options):
        env = dict(os.environ, PATH=str(self.base) + os.pathsep + os.environ["PATH"],
                   CALLS=str(self.calls), TOOLS=str(self.base), RBEL_IMAGE_CACHE=str(self.cache))
        env.pop("RBEL_AOT_DISABLE", None)
        env.update(options)
        if not args and mode:
            args = (mode,)
        return subprocess.run(["sh", "coworkers/rbel-bootstrap/build.sh", self.base / name,
                               *args], cwd=checkout or self.root,
                              env=env, text=True, capture_output=True, timeout=30)

    def success(self, *args, **options):
        result = self.build(*args, **options)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stderr

    def test_concurrent_targets_generate_once_and_always_compile_outputs(self):
        with ThreadPoolExecutor(3) as pool:
            pending = [pool.submit(self.success, *args) for args in
                       [("one", "--test"), ("two", "--target", "wasm32-wasip1"), ("three",)]]
            logs = "".join(job.result() for job in pending)
        self.assertEqual(logs.count("Startup images: miss"), 1)
        self.assertEqual(logs.count("Startup images: hit"), 2)
        self.assertEqual(self.calls.read_text().splitlines().count("builder"), 1)
        self.assertEqual(self.calls.read_text().splitlines().count("runtime"), 3)
        for name in ("one", "two", "three"):
            self.assertEqual((self.base / name).read_text(), "ok" * 4)

    def test_checkout_reuse_and_invalidation(self):
        self.success("first")
        other = self.base / "other"
        shutil.copytree(self.root, other)
        self.assertIn("hit", self.success("copy", checkout=other))
        for path in ("coworkers/rbel-bootstrap/bootstrap.rs", "areas/rbel/std/bel.rbel.md",
                     "areas/cwr/discovery.rbel.md",
                     "areas/cwr/legacy-conversations.rbel.md",
                     "projects/cwp-launch/examples/document-edit/trace.rbel.md", "flake.lock"):
            (self.root / path).write_text("changed")
            self.assertIn("miss", self.success("result"))
        for options in (dict(CODE="different"), dict(COMPILER_ID="v2"), dict(RBEL_AOT_DISABLE="1")):
            self.assertIn("miss", self.success("result", **options))
        self.assertEqual((self.base / "result").read_text(), "ok" * 4)

    def test_native_profile_training_stays_fresh_on_cache_hits(self):
        self.success("tests", "--test")
        for i, mode in enumerate((None, "--pgo")):
            self.assertIn("hit", self.success(f"pgo{i}", mode=mode,
                                              RBEL_BUILD_MODE="combined", RBEL_PLANNER_STATS="1"))
            self.assertEqual((self.base / f"pgo{i}").read_text(), "ok" * 4)
        calls = self.calls.read_text().splitlines()
        self.assertEqual(calls.count("builder"), 1)
        self.assertEqual(calls.count("train"), 2)
        self.assertEqual(calls.count("runtime"), 5)

    def test_failed_or_modified_build_never_populates_cache(self):
        for mode in ("fail", "empty", "mutate"):
            with self.subTest(mode=mode):
                self.assertNotEqual(self.build("bad", FAULT=mode).returncode, 0)
                self.assertFalse((self.base / "bad").exists())
                self.assertEqual(list(self.cache.glob("*.zip")), [])
        self.assertIn("miss", self.success("retry"))

    def test_corrupt_cache_regenerates_and_opt_out_bypasses_cache(self):
        self.success("first")
        archive, = self.cache.glob("*.zip")
        archive.write_bytes(b"incomplete")
        self.assertIn("miss", self.success("second"))
        with ZipFile(archive) as z:
            records = {name: z.read(name) for name in z.namelist()}
        records["eval.rbs"] = b"bad"
        with ZipFile(archive, "w") as z:
            for name, data in records.items():
                z.writestr(name, data)
        self.assertIn("miss", self.success("third"))
        self.assertEqual((self.base / "third").read_text(), "ok" * 4)
        self.assertNotIn("Startup images", self.success("no-cache", RBEL_IMAGE_CACHE=""))
        self.assertEqual(self.calls.read_text().splitlines().count("builder"), 4)
