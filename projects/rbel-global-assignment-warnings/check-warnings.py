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
        [*command, *args], cwd=directory, capture_output=True, encoding="utf-8", check=False,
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
    (directory / "cwd.bel").write_text("(namespace nil) (set loaded-from-cwd t)\n")
    (directory / "macro-library").mkdir()
    (directory / "macro-library" / "main.bel").write_text(
        '(namespace nil) (mac generated-load () (list (quote bel/load) "cwd.bel"))\n'
    )
    result = run(
        directory, "--eval",
        '(if (not (bel/load "cwd.bel")) "direct load")',
        '(do (bel/load "cwd.bel") (if loaded-from-cwd "load in do"))',
        '((fn () (do (bel/load "cwd.bel") (if loaded-from-cwd "load in function"))))',
        '(if (not (bel/load "macro-library/main.bel")) "macro loaded")',
        '(do (generated-load) (if loaded-from-cwd "generated load"))',
    )
    assert result.stdout.splitlines() == [
        '"direct load"', '"load in do"', '"load in function"', '"macro loaded"', '"generated load"',
    ], result
    assert not result.stderr, result

    (directory / "owner.bel").write_text(
        "(namespace nil) (set feature/value 'initial feature/nested 'initial)\n"
        "(def owner-setter (value) (set feature/value value))\n"
        "(mac generate (value) (list 'set 'feature/value value))\n"
    )
    (directory / "other.bel").write_text("(namespace nil) (set feature/value 'third)\n")
    (directory / "main.rbel.md").write_text(
        '```rbel code\n'
        '(namespace nil) (bel/load "owner.bel")\n'
        '(bel/load "./owner.bel")\n'
        "(owner-setter 'quiet)\n"
        "(let feature/value nil (set feature/value 'lexical))\n"
        "(dyn feature/value nil (set feature/value 'dynamic))\n"
        "(set cell (join 'initial 'tail))\n"
        "(set (bel/car cell) 'pair)\n"
        "(set-unsafe feature/value (set feature/nested 'nested))\n"
        "(generate 'generated)\n"
        "(set (if t feature/value feature/nested) 'selected)\n"
        "(set (bel/cdr (get 'feature/value globe id)) 'direct)\n"
        '(bel/load "other.bel")\n'
        '```\n'
    )
    result = run(
        directory, "--eval-with", "main.rbel.md",
        "(if (= (list feature/value feature/nested cell) '(third nested (pair . tail))) "
        "\"values assigned\" \"unexpected values\")",
    )
    assert result.stdout == '"values assigned"\n', result
    check_warnings(result.stderr.splitlines(), [
        ("feature/nested", "owner.bel:1", "main.rbel.md:9"),
        ("feature/value", "owner.bel:1", "main.rbel.md:10"),
        ("feature/value", "owner.bel:1", "main.rbel.md:11"),
        ("feature/value", "owner.bel:1", "other.bel:1"),
    ])

    (directory / "argument.bel").write_text("(namespace nil) (set own/argument 'source)\n")
    result = run(
        directory, "--eval-with", "argument.bel",
        "(if (id (set own/argument 'argument) 'argument) \"assigned\" \"unexpected value\")",
    )
    assert result.stdout == '"assigned"\n', result
    check_warnings(result.stderr.splitlines(), [
        ("own/argument", "argument.bel:1", "an unknown source"),
    ])

    result = run(directory, "--eval", '"ordinary"')
    assert result.stdout == '"ordinary"\n' and not result.stderr, result
    result = run(
        directory, "--eval",
        "(if (id (set prnice 'rebound) 'rebound) \"assigned prnice\")",
        "(if (id (set bel/car 'rebound) 'rebound) \"assigned bel/car\")",
        "(if (id (set record/get 'rebound) 'rebound) \"assigned record/get\")",
        "(if (not (rbel/warn \"message on stderr\")) \"printed string\")",
        "(if (not (rbel/warn \\a)) \"printed char\")",
        "(if (not (rbel/warn '(\\a . \\b))) \"printed pair\")",
    )
    assert result.stdout.splitlines() == [
        '"assigned prnice"', '"assigned bel/car"', '"assigned record/get"',
        '"printed string"', '"printed char"', '"printed pair"',
    ], result
    lines = result.stderr.splitlines()
    assert lines[-3:] == ["message on stderr", "a", "(\\a . \\b)"], result
    check_warnings(lines[:-3], [
        ("prnice", "bel.rbel.md:", "an unknown source"),
        ("bel/car", "bel.rbel.md", "an unknown source"),
        ("record/get", "record.rbel.md:", "an unknown source"),
    ])

    result = run(
        directory, "--eval", '(if (not (cls rbel/stderr)) "closed stderr")',
        '(if (id (set bel/car (quote rebound)) (quote rebound)) "assigned")',
        '(if (id bel/car (quote rebound)) "binding retained")',
    )
    assert result.stdout == '"closed stderr"\n"assigned"\n"binding retained"\n', result
    assert not result.stderr, result

    (directory / "資料.bel").write_text("(namespace nil) (set 世界/value 'original)\n", encoding="utf-8")
    (directory / "更新.bel").write_text(
        '(namespace nil) (bel/load "資料.bel")\n(set 世界/value \'overwritten)\n', encoding="utf-8",
    )
    result = run(
        directory, "--eval-with", "更新.bel",
        "(if (id 世界/value 'overwritten) \"updated\" \"unexpected value\")",
    )
    assert result.stdout == '"updated"\n', result
    check_warnings(result.stderr.splitlines(), [("世界/value", "資料.bel:1", "更新.bel:2")])

print("Passed named assignments, source attribution, suppression, and stderr output.")
