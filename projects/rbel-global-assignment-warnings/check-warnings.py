"""Check assignment diagnostics through the native or WASI RBel CLI."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


command = sys.argv[1:]
if not command:
    raise SystemExit("usage: python3 check-warnings.py /path/to/rbel")


def run(directory, *args):
    result = subprocess.run(
        [*command, *args], cwd=directory, capture_output=True, text=True, check=False,
    )
    assert result.returncode == 0, result
    return result


def check_warnings(lines, expected):
    assert len(lines) == len(expected), lines
    for line, (name, owner, writer) in zip(lines, expected):
        assert line.startswith(f"warning: {name} was first assigned in "), line
        assert owner in line and line.endswith(writer), line


with TemporaryDirectory() as temporary:
    directory = Path(temporary)
    (directory / "owner.bel").write_text(
        "(set feature/value 'initial feature/nested 'initial)\n"
        "(def owner-setter (value) (set feature/value value))\n"
        "(mac generate (value) (list 'set 'feature/value value))\n"
    )
    (directory / "other.bel").write_text("(set feature/value 'third)\n")
    (directory / "main.rbel.md").write_text(
        '```rbel code\n'
        '(load "owner.bel")\n'
        '(load "./owner.bel")\n'
        "(owner-setter 'quiet)\n"
        "(let feature/value nil (set feature/value 'lexical))\n"
        "(dyn feature/value nil (set feature/value 'dynamic))\n"
        "(set cell (join 'initial 'tail))\n"
        "(set (car cell) 'pair)\n"
        "(unsafeset feature/value (set feature/nested 'nested))\n"
        "(generate 'generated)\n"
        "(set (if t feature/value feature/nested) 'selected)\n"
        "(set (cdr (get 'feature/value globe id)) 'direct)\n"
        '(load "other.bel")\n'
        '```\n'
    )
    result = run(directory, "--eval-with", "main.rbel.md",
                 "(list feature/value feature/nested cell)")
    assert result.stdout == "(third nested (pair . tail))\n", result
    check_warnings(result.stderr.splitlines(), [
        ("feature/nested", "owner.bel:1", "main.rbel.md:9"),
        ("feature/value", "owner.bel:1", "main.rbel.md:10"),
        ("feature/value", "owner.bel:1", "main.rbel.md:11"),
        ("feature/value", "owner.bel:1", "other.bel:1"),
    ])

    (directory / "argument.bel").write_text("(set own/argument 'source)\n")
    result = run(directory, "--eval-with", "argument.bel", "(set own/argument 'argument)")
    assert result.stdout == "argument\n", result
    check_warnings(result.stderr.splitlines(), [
        ("own/argument", "argument.bel:1", "an unknown source"),
    ])

    result = run(directory, "--eval", "'ordinary")
    assert result.stdout == "ordinary\n" and not result.stderr, result
    result = run(
        directory, "--eval", "(set prnice 'rebound)", "(set car 'rebound)",
        "(set std/field 'rebound)",
        "(rbel/warn \"message on stderr\")", "(rbel/warn \\a)", "(rbel/warn '(\\a . \\b))",
    )
    assert result.stdout == "rebound\nrebound\nrebound\nnil\nnil\nnil\n", result
    lines = result.stderr.splitlines()
    assert lines[-3:] == ["message on stderr", "a", "(\\a . \\b)"], result
    check_warnings(lines[:-3], [
        ("prnice", "bel.rbel.md:", "an unknown source"),
        ("car", "bel.rbel.md", "an unknown source"),
        ("std/field", "stdlib.rbel.md:", "an unknown source"),
    ])

    (directory / "資料.bel").write_text("(set 世界/value 'original)\n", encoding="utf-8")
    (directory / "更新.bel").write_text(
        '(load "資料.bel")\n(set 世界/value \'overwritten)\n', encoding="utf-8",
    )
    result = run(directory, "--eval-with", "更新.bel", "世界/value")
    assert result.stdout == "overwritten\n", result
    check_warnings(result.stderr.splitlines(), [("世界/value", "資料.bel:1", "更新.bel:2")])

print("Passed named assignments, source attribution, suppression, and stderr output.")
