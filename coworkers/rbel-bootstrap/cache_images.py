"""Share the host builder's four data files across builds, never its executable."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from zipfile import BadZipFile, ZipFile


BOOTSTRAP = Path(__file__).resolve().parent
ROOT = BOOTSTRAP.parents[1]
IMAGES = ("router.rbs", "library.rbs", "eval.rbs", "repl.rbs")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(work, compiler, flags):
    # Use relative source names so identical checkouts on the same host share
    # the images. The generator runs afresh, including its source hash checks.
    sources = [BOOTSTRAP / name for name in ("build.sh", "compile_bel.py", "cache_images.py")]
    if (ROOT / "flake.lock").is_file():
        sources.append(ROOT / "flake.lock")
    sources.extend(BOOTSTRAP.rglob("*.rs"))
    for pattern in ("*.bel", "*.rbel.md"):
        sources.extend((ROOT / "areas/rbel").rglob(pattern))
    for name in ("cwp/cwp", "cwp/declarations", "cwp/grants", "cwp/pack-composition",
                 "cwr/builtin", "cwr/discovery", "cwr/legacy-conversations", "cwr/runtime", "cwr/adapters/software"):
        sources.extend((ROOT / "areas").glob(name + ".rbel.md"))
    sources.append(ROOT / "projects/cwp-launch/examples/document-edit/trace.rbel.md")
    inputs = {
        "source": {str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in sources},
        "generated": sha((work / "compiled.rs").read_bytes()),
        "rustc": [compiler, os.path.realpath(compiler),
                  subprocess.check_output([compiler, "-vV"], text=True)],
        "flags": flags,
        "aot_disabled": "RBEL_AOT_DISABLE" in os.environ,
    }
    return sha(json.dumps(inputs, sort_keys=True).encode())


def manifest(key, images):
    return json.dumps([key, {name: sha(data) for name, data in images.items()}],
                      sort_keys=True).encode()


def load(path, key):
    try:
        with ZipFile(path) as archive:
            images = {name: archive.read(name) for name in IMAGES}
            if archive.read("manifest.json") == manifest(key, images) and all(images.values()):
                return images
    except (OSError, KeyError, BadZipFile, EOFError, RuntimeError, ValueError):
        pass  # Missing, truncated or incompatible. Regenerate under the lock.
    return None


def publish(path, key, images):
    # Readers only see complete entries. Failed builders leave no cache data.
    with tempfile.TemporaryDirectory(dir=path.parent) as tmp:
        pending = Path(tmp) / "images.zip"
        with ZipFile(pending, "w") as archive:
            for name, data in images.items():
                archive.writestr(name, data)
            archive.writestr("manifest.json", manifest(key, images))
        pending.replace(path)


def main(cache, work, flags):
    compiler = shutil.which("rustc")
    if not compiler:
        raise SystemExit("build.sh: rustc is required")
    cache.mkdir(mode=0o700, parents=True, exist_ok=True)
    if cache.is_symlink() or cache.stat().st_uid != os.getuid() or cache.stat().st_mode & 0o022:
        raise SystemExit("build.sh: use a private, user-owned RBEL_IMAGE_CACHE directory")
    key = fingerprint(work, compiler, flags)
    path = cache / (key + ".zip")
    with (cache / (key + ".lock")).open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        images = load(path, key)
        miss = images is None
        if miss:
            print(f"Startup images: miss {key}", file=sys.stderr, flush=True)
            builder = work / "builder"
            subprocess.run([compiler, *flags, BOOTSTRAP / "bootstrap.rs", "-o", builder],
                           env=dict(os.environ, RBEL_STARTUP_IMAGES=str(work)), check=True)
            subprocess.run([builder, work], check=True)
            images = {name: (work / name).read_bytes() for name in IMAGES}
            if not all(images.values()):
                raise SystemExit("build.sh: incomplete startup images")
        else:
            print(f"Startup images: hit {key}", file=sys.stderr, flush=True)
            for name, data in images.items():
                (work / name).write_bytes(data)
        if fingerprint(work, compiler, flags) != key:
            raise SystemExit("build.sh: startup inputs changed during preparation")
        if miss:
            publish(path, key, images)


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3:])
