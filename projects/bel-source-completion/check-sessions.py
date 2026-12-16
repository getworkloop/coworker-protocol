"""Replay the guide's illustrated sessions and standalone examples."""
import argparse
import re
import runpy
import subprocess
import tempfile
from pathlib import Path

reference = runpy.run_path(str(Path(__file__).with_name('check-examples.py')))
blocks = reference['blocks']
fences = {n: '\n'.join(lines) for n, header, lines in blocks() if header == '```text'}
# Entries that are numbers refer to the guide's own setup text fences.
setup = {
    493: '(set a 10)', 637: "(set x '(a . b))", 848: "(set x '(a b c))",
    861: "(set x 'a)", 1587: 1567, 1650: 1635, 1709: 1702, 1744: 1736,
    1867: 1860, 2308: 2298, 2642: 2633, 3912: 3904, 3935: 3930,
    6277: (6243, 6253), 7559: 7546, 7820: 7795, 7864: 7857,
}
# Preserve shared mutations, definitions, and file contents across these
# neighboring prompts. Independent sessions use fresh files and dictionaries.
continuations = {
    651: 637, 5309: 5294, 6292: 6277, 6300: 6277, 7575: 7559,
    7670: 7650, 7678: 7650, 7685: 7650, 7694: 7650,
    7729: 7711, 7754: 7711, 7768: 7711, 7828: 7820, 7840: 7820, 7864: 7820,
}
# Both program output and returned value appear in these transcripts.
display = {5693, 6650, 6685, 6710, 7031, 7051, 7066, 7082, 7112, 7126}
while_transcript = ('(b c)(c)nilnil', '(b c)(c)nil')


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
            if line == 7066:
                guide_output, source_output = while_transcript
                if expected != guide_output:
                    raise ValueError(f'changed guide output at line {line}: {expected!r}')
                forms.append("(if (id (record (pr nil)) nil) nil (err 'pr-nil-output))")
                expected = source_output
            if expected.startswith('Error: '):
                tag = expected.removeprefix('Error: ')
                check = f"(eif message {expression} (id message '{tag}) nil)"
            elif line in display:
                check = f'(= (record (print {expression})) {bel_string(expected)})'
            else:
                check = f"(= {expression} '{expected})"
            forms.append(f'''(if {check} nil (err 'session-{line}-{index}))''')
    return groups


def standalone_examples():
    prose = [''] + reference['REFERENCE'].read_text().splitlines()
    prn_output = bel_string('1 \n1')
    groups = {
        303: [f"(if (= (record (print {fences[303]})) {prn_output}) nil (err 'prn-illustration))"],
        6729: [f"(if (= (record {fences[6729]}) {bel_string(prose[6736])}) nil (err 'pr-illustration))"],
        7517: [fences[7517]],
        7546: [fences[7546]],
    }
    for line, definition, expected in [(4447, 4425, '(b a)'), (4455, 4432, '(a b)')]:
        groups[line] = [fences[definition], *(
            f"(if (= {expression} '{expected}) nil (err 'fold-illustration-{line}-{i}))"
            for i, expression in enumerate(fences[line].splitlines(), 1)
        )]
    files = {
        7517: ('foo', fences[7526].encode()),
        # The prn definition includes a space before the newline.
        7546: ('foo', ''.join(line + ' \n' for line in prose[7553:7556]).encode()),
    }
    return groups, files


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=300)
    parser.add_argument('--only', type=int, nargs='+', help='replay particular groups by opening fence line')
    parser.add_argument('--command', nargs=argparse.REMAINDER, required=True)
    args = parser.parse_args()
    standalone, files = standalone_examples()
    groups = dict(sorted((sessions() | standalone).items()))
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
                proc = subprocess.run([*args.command, '--eval', '(require "session.bel")', '"pass"'],
                                      cwd=temp, capture_output=True, timeout=args.timeout)
                if proc.returncode or proc.stdout.splitlines()[-1:] != [b'"pass"']:
                    raise ValueError(f'{proc.stdout!r} {proc.stderr!r}')
                if line in files:
                    name, expected = files[line]
                    actual = Path(temp, name).read_bytes()
                    if actual != expected:
                        raise ValueError(f'{name}: expected {expected!r}, got {actual!r}')
            except (OSError, ValueError, subprocess.TimeoutExpired) as error:
                failures.append(line)
                print(f'FAILED {line} {error}', flush=True)
            else:
                note = ''
                if line == 7066:
                    guide_output, source_output = while_transcript
                    note = f' (source output {source_output!r}, guide illustration {guide_output!r})'
                print(f'passed {line}{note}', flush=True)
    if failures:
        raise SystemExit(f'Failed illustrated examples {failures}')
