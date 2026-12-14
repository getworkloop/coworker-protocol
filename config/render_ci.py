"""Render the checked-in CI files or check them without writing."""
import argparse
from collections import Counter
from contextlib import ExitStack
import json
import os
from pathlib import Path
import re
import shlex
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
TEMPLATE = ROOT / "config/rbel-tests.yml.in"
SLOT = re.compile(r"@([A-Za-z_][A-Za-z0-9_-]*)@")


def render(raw):
    names = json.loads(raw)
    jobs = names["jobs"]
    labels = {"workflow": names["workflow"], **jobs}
    template = TEMPLATE.read_text()
    slots = Counter(SLOT.findall(template))
    errors = []
    for key in jobs:
        if key == "workflow" or key not in slots:
            errors.append(f"Invalid job ID {key!r}")
    for key in sorted((slots.keys() - {"workflow"}) | {"native-tests"}):
        if key not in jobs:
            errors.append(f"Missing job ID {key!r}")
        if slots[key] != 1 or f"  {key}:\n    name: @{key}@" not in template:
            errors.append(f"Expected one name placeholder under job {key!r} in config/rbel-tests.yml.in")
    if slots["workflow"] != 1 or "name: @workflow@" not in template:
        errors.append("Expected one workflow name placeholder in config/rbel-tests.yml.in")

    by_name = {}
    for key, name in labels.items():
        if not name.strip() or not name.isprintable() or "${{" in name:
            field = "workflow name" if key == "workflow" else f"job name for {key!r}"
            errors.append(f"Invalid {field}: {name!r}. Use printable, nonblank literal text.")
        elif key != "workflow":
            by_name.setdefault(name, []).append(key)
    for name, keys in by_name.items():
        if len(keys) > 1:
            errors.append(f"Duplicate job name {name!r} for {', '.join(keys)}")
    if errors:
        raise SystemExit("config/ci.rbel.md:\n" + "\n".join(errors))
    workflow = SLOT.sub(lambda m: json.dumps(labels[m[1]], ensure_ascii=False), template)
    return {"infra/github/ci.json": raw, ".github/workflows/rbel-tests.yml": workflow.encode()}


def generate(outputs):
    # Stage both files before publishing either. Keep the original inodes
    # available to undo a replacement if the second rename fails.
    with ExitStack() as stack:
        staged = []
        for path, content in outputs.items():
            output = ROOT / path
            directory = Path(stack.enter_context(TemporaryDirectory(dir=output.parent)))
            new = directory / "new"
            new.write_bytes(content)
            old = directory / "old"
            if output.is_symlink() or (output.exists() and not output.is_file()):
                raise SystemExit(f"Expected a regular file at {path}")
            if output.exists():
                os.link(output, old)
            staged.append((output, new, old))
        replaced = []
        try:
            for output, new, old in staged:
                new.replace(output)
                replaced.append((output, old))
        except OSError:
            for output, old in reversed(replaced):
                if old.exists():
                    old.replace(output)
                else:
                    output.unlink()
            raise


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("generate", "check"))
    parser.add_argument("names")
    parser.add_argument("executable")
    args = parser.parse_args()
    try:
        outputs = render((args.names + "\n").encode())
        if args.mode == "generate":
            generate(outputs)
        else:
            stale = [path for path, content in outputs.items()
                     if not (ROOT / path).is_file() or (ROOT / path).read_bytes() != content]
            if stale:
                command = shlex.join([args.executable, "config/ci.rbel.md"])
                raise SystemExit("Stale: " + ", ".join(stale) +
                                 "\nRegenerate from the repository root: " + command)
    except OSError as error:
        raise SystemExit(f"CI configuration: {error}")
