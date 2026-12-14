"""Inventory frozen Bel examples and check their adjacent legacy output blocks.

Ordinary => examples run in the Rust source-order harness. This checks the
13 examples whose expectations are in a separate text fence, without rewriting
the reference. Use --command followed by a native CLI or wasmtime invocation.
"""
import argparse
import collections
import json
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
REFERENCE = ROOT / 'areas/rbel/bel.rbel.md'


def blocks():
    lines = REFERENCE.read_text().splitlines()
    result = []
    opening = None
    for line, text in enumerate(lines, 1):
        if opening is None:
            if text.startswith('```') and text != '```':
                opening = (line, text, [])
        elif text == '```':
            result.append(opening)
            opening = None
        else:
            opening[2].append(text)
    if opening:
        raise ValueError(f'unclosed fence at line {opening[0]}')
    return result


def examples():
    fences = blocks()
    records = []
    for index, (line, header, body) in enumerate(fences):
        if not header.startswith('```rbel ') or not any(
            word == 'example' or word.startswith('example=')
            or word == 'type=example' for word in header.split()
        ):
            continue
        record = dict(line=line, header=header,
                      active='pending' not in header.split())
        source = '\n'.join(body)
        if re.search(r'(?m)^\s*(?:=>|~=>|err>)(?:\s|$)', source):
            record['kind'] = 'inline-expectation'
        elif body and body[-1].strip() == '>' and index + 1 < len(fences):
            _, next_header, output = fences[index + 1]
            if next_header != '```text':
                raise ValueError(f'missing legacy output after line {line}')
            record.update(expression='\n'.join(body[:-1]).strip(),
                          expected='\n'.join(output).strip())
            if record['expected'].startswith('Error:'):
                record['kind'] = 'legacy-error'
            elif line == 7179:
                record['kind'] = 'legacy-random-sample'
            else:
                record['kind'] = 'legacy-value'
        else:
            record['kind'] = 'unclassified'
        records.append(record)
    return records


def legacy_check(record, command, truthiness, timeout):
    expression, expected = record['expression'], record['expected']
    kind = record['kind']
    if kind == 'legacy-error':
        form = expression
    elif kind == 'legacy-random-sample':
        # The printed random sequence is illustrative; check the documented
        # length and range rather than asking the host for a fixed sequence.
        form = f"(let xs {expression} (if (and (= (len xs) 10) (all [and (<= 0 _) (< _ 10)] xs)) \"source-example-passed\" (err 'source-example-mismatch)))"
    elif record['line'] in (2855, 4379, 5611) and truthiness:
        actual = f'(bel/map [if _ t nil] {expression})' if record['line'] in (2855, 4379) else f'(if {expression} t nil)'
        form = f"(if (= {actual} '{expected}) \"source-example-passed\" (err 'source-example-mismatch))"
    else:
        form = f"(if (= {expression} '{expected}) \"source-example-passed\" (err 'source-example-mismatch))"
    try:
        forms = (["(if (all atom nil) \"source-check-ready\" (err 'source-precheck))", form]
                 if kind == 'legacy-error' else [form])
        result = subprocess.run([*command, '--eval', *forms], cwd=ROOT,
                                capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return dict(line=record['line'], status='failed', reason='timed out')
    if kind == 'legacy-error':
        tag = expected.removeprefix('Error:').strip()
        # The guide explicitly says the primitive car error wording is made up.
        specific = record['line'] != 1113
        passed = (result.returncode != 0 and result.stdout.strip() == b'"source-check-ready"'
                  and (not specific or tag in result.stderr.decode(errors='replace')))
    else:
        passed = result.returncode == 0 and result.stdout.strip() == b'"source-example-passed"'
    return dict(line=record['line'], status='passed' if passed else 'failed',
                kind=kind, stdout=result.stdout.decode(errors='replace'),
                stderr=result.stderr.decode(errors='replace'),
                interpretation='truthiness' if record['line'] in (2855, 4379, 5611) and truthiness else kind)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--report', type=pathlib.Path)
    parser.add_argument('--truthiness-illustration', action='store_true',
                        help='check lines 2861, 4413 and 5645 as documented truthiness illustrations')
    parser.add_argument('--line', type=int, action='append',
                        help='execute only the selected legacy example line(s)')
    parser.add_argument('--timeout', type=float, default=30,
                        help='seconds allowed per legacy case')
    parser.add_argument('--command', nargs=argparse.REMAINDER,
                        help='CLI command to check all legacy examples')
    args = parser.parse_args()
    records = examples()
    if args.line:
        available = {r['line'] for r in records if r['kind'].startswith('legacy-')}
        if not args.command:
            parser.error('--line requires --command')
        unknown = set(args.line) - available
        if unknown:
            parser.error(f'no legacy example at line(s) {sorted(unknown)}')
    if args.timeout <= 0:
        parser.error('--timeout must be positive')
    summary = dict(total=len(records), active=sum(r['active'] for r in records),
                   kinds=dict(collections.Counter(r['kind'] for r in records)))
    results = []
    if args.command:
        for record in records:
            if record['kind'].startswith('legacy-') and (not args.line or record['line'] in args.line):
                result = legacy_check(record, args.command, args.truthiness_illustration, args.timeout)
                results.append(result)
                print(json.dumps(result), flush=True)
    report = dict(summary=summary, examples=records, checks=results)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(summary))
    if any(r['kind'] == 'unclassified' for r in records):
        raise SystemExit('Unclassified reference examples remain')
    if any(r['status'] != 'passed' for r in results):
        raise SystemExit('Legacy example checks failed; see results above')
