"""Replay the guide's illustrated REPL sessions with their local setup."""
import argparse
import re
import runpy
import subprocess
import tempfile
from pathlib import Path

blocks = runpy.run_path(str(Path(__file__).with_name('check-examples.py')))['blocks']
fences = {n: '\n'.join(lines) for n, header, lines in blocks() if header == '```text'}
# Entries that are numbers refer to the guide's own setup text fences.
setup = {
    493: '(set a 10)', 637: "(set x '(a . b))", 848: "(set x '(a b c))",
    861: "(set x 'a)", 1587: 1567, 1650: 1635, 1709: 1702, 1744: 1736,
    1867: 1860, 2309: 2299, 2648: 2639, 3942: 3934, 3965: 3960,
    6311: (6277, 6287), 7593: 7580, 7854: 7829, 7898: 7891,
}
# Preserve shared mutations, definitions, and file contents across these
# neighboring prompts. Independent sessions use fresh files and dictionaries.
continuations = {
    651: 637, 5343: 5328, 6326: 6311, 6334: 6311, 7609: 7593,
    7704: 7684, 7712: 7684, 7719: 7684, 7728: 7684,
    7763: 7745, 7788: 7745, 7802: 7745, 7862: 7854, 7874: 7854, 7898: 7854,
}
# Both program output and returned value appear in these transcripts.
display = {5727, 6684, 6719, 6744, 7065, 7085, 7100, 7116, 7146, 7160}


def prompts(text):
    for prompt in re.split(r'(?m)^> ', text)[1:]:
        lines = prompt.rstrip('\n').splitlines()
        split = next(i for i, line in enumerate(lines[1:], 1) if line and not line[0].isspace())
        yield '\n'.join(lines[:split]), '\n'.join(lines[split:])


def bel_string(text):
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'


def sessions():
    groups = {}
    for line, text in fences.items():
        if not text.startswith('> '):
            continue
        forms = groups.setdefault(continuations.get(line, line), [])
        prelude = setup.get(line, ())
        for item in prelude if isinstance(prelude, tuple) else (prelude,):
            forms.append(fences[item] if isinstance(item, int) else item)
        for index, (expression, expected) in enumerate(prompts(text), 1):
            if expected.startswith('Error: '):
                tag = expected.removeprefix('Error: ')
                check = f"(eif message {expression} (id message '{tag}) nil)"
            elif line in display:
                check = f'(= (record (print {expression})) {bel_string(expected)})'
            else:
                check = f"(= {expression} '{expected})"
            forms.append(f'''(if {check} nil (err 'session-{line}-{index}))''')
    return groups


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=300)
    parser.add_argument('--only', type=int, nargs='+', help='replay particular session groups')
    parser.add_argument('--command', nargs=argparse.REMAINDER, required=True)
    args = parser.parse_args()
    groups = sessions()
    if args.only:
        unknown = set(args.only) - groups.keys()
        if unknown:
            parser.error(f'unknown session groups {sorted(unknown)}')
    failures = []
    for line, forms in groups.items():
        if args.only and line not in args.only:
            continue
        with tempfile.TemporaryDirectory() as temp:
            Path(temp, 'session.bel').write_text('\n'.join(forms))
            try:
                proc = subprocess.run([*args.command, '--eval', '(load "session.bel")', '"pass"'],
                                      cwd=temp, capture_output=True, timeout=args.timeout)
                if proc.returncode or proc.stdout.splitlines()[-1:] != [b'"pass"']:
                    raise ValueError(f'{proc.stdout!r} {proc.stderr!r}')
            except (ValueError, subprocess.TimeoutExpired) as error:
                failures.append(line)
                print(f'FAILED {line} {error}', flush=True)
            else:
                print(f'passed {line}', flush=True)
    if failures:
        raise SystemExit(f'Failed illustrated sessions {failures}')
