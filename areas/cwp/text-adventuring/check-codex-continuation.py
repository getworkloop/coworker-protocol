#!/usr/bin/env python3
"""Run the continuation walkthrough setup and its live checks."""
from pathlib import Path
import re
import subprocess
import tempfile

DIRECTORY = Path(__file__).resolve().parent
ROOT = DIRECTORY.parents[2]
WALKTHROUGH = DIRECTORY / "cwr-codex-continuation.rbel.md"
CHECK = DIRECTORY / "codex-continuation-check.rbel.md"
SETUP = ("dependencies", "pack", "roller-callback", "codex-provider", "graph", "send")
CHECKS = ("trace", "record-roll", "record-history", "first-request", "second-request",
          "verify-thread", "verify-records", "restore")

source = WALKTHROUGH.read_text()
blocks = dict(re.findall(r"```rbel example=([^\s]+)\n(.*?)\n```", source, re.S))
missing = [name for name in SETUP if name not in blocks]
if missing:
    raise SystemExit(f"Missing walkthrough setup examples: {', '.join(missing)}")
if any(not blocks[name].endswith("\n=> t") for name in SETUP):
    raise SystemExit("A walkthrough setup example is missing its expectation")

# Ordinary loads skip examples. Evaluate the actual walkthrough setup before
# the check, keeping the temporary document here so relative loads resolve.
setup_blocks = [blocks[name].removesuffix("\n=> t") for name in SETUP]
setup = "\n".join(
    f"```rbel code={name}\n{body}\n```\n"
    for name, body in zip(SETUP, setup_blocks)
)
checks = dict(re.findall(r"```rbel example=([^\s]+)\n(.*?)\n```", CHECK.read_text(), re.S))
if any(name not in checks or not checks[name].endswith("\n=> t") for name in CHECKS):
    raise SystemExit("A continuation check example or its expectation is missing")
check_blocks = [checks[name].removesuffix("\n=> t") for name in CHECKS]
check = "\n".join(
    f"```rbel code={name}\n{body}\n```\n"
    for name, body in zip(CHECKS, check_blocks)
)
with tempfile.NamedTemporaryFile(mode="w", suffix=".rbel.md", prefix=".continuation-", dir=DIRECTORY) as document:
    document.write(setup + "\n" + check)
    document.flush()
    subprocess.run([str(ROOT / "coworkers/bin/rbel"), document.name], cwd=ROOT, check=True)
