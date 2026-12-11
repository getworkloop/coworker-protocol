"""Index reference forms and adjacent illustrations without evaluating them."""
import argparse
import collections
import json
import re
import runpy
from pathlib import Path

blocks = runpy.run_path(str(Path(__file__).with_name('check-examples.py')))['blocks']
# Non-prompt examples with expected values or output in the surrounding prose.
standalone = {303, 4447, 4455, 6729, 7517, 7546}
# Intermediate forms and values shown while explaining a call or expansion.
expansions = {
    920, 932, 947, 1156, 1259, 1354, 1385, 1399, 1468, 1580, 1609, 1616,
    1678, 1770, 1785, 1834, 1841, 1854, 1985, 2000, 2042, 2094, 3422,
    3428, 4258, 4374, 4479, 4514, 4526, 4567, 5392, 6091, 6103, 6188,
    6192, 6196, 6200, 6204, 6208, 6356, 6368, 6375, 6381, 6956,
}
definitions = re.compile(r'^\((?:def|mac|form|vir|syn|loc|com|tem)\s')
illustrative_bindings = {3196, 4320, 6969, 7857}
retained = {(1800, 'vmark'), (3085, 'smark'), (5376, 'set'), (7586, 'load')}
# Match reader prefixes separately so a quoted value is one field of set.
tokens = re.compile(r'''\s+|;[^\n]*|"(?:\\.|[^"\\])*"|¦(?:\\.|[^¦\\])*¦|\\(?:[A-Za-z]+|.)|,@|['`,()\[\]]|[^\s;()\[\]'"`,]+''', re.S)


def fields(source):
    items = [m for m in tokens.finditer(source)
             if not m.group().isspace() and not m.group().startswith(';')]

    def end(index):
        token = items[index].group()
        if token in ("'", '`', ',', ',@'):
            return end(index + 1)
        if token not in ('(', '['):
            return index + 1
        closing = ')' if token == '(' else ']'
        index += 1
        while items[index].group() != closing:
            index = end(index)
        return index + 1

    start = 0
    while start < len(items):
        stop = end(start)
        if items[start].group() != '(':
            raise ValueError(f'unexpected top-level form at {items[start].group()!r}')
        row = []
        cursor = start + 1
        while cursor < stop - 1:
            following = end(cursor)
            row.append(source[items[cursor].start():items[following - 1].end()])
            cursor = following
        yield 1 + source.count('\n', 0, items[start].start()), row
        start = stop


def inventory():
    ledger = []
    fences = blocks()
    override_source = (Path(__file__).resolve().parents[2] / 'areas/rbel/bootstrap-reference-overrides.bel').read_text()
    overrides = {(row[0], row[1]) for _, row in fields(override_source) if len(row) > 1}
    legacy_outputs = {fences[i + 1][0]
                      for i, (_, header, body) in enumerate(fences[:-1])
                      if header.startswith('```rbel example') and body and body[-1].strip() == '>'}
    for opening, header, lines in fences:
        parts = header.split()
        source = '\n'.join(lines)
        if not header.startswith('```rbel '):
            if any(line.startswith('> ') for line in lines):
                if header != '```text' or not lines[0].startswith('> '):
                    raise ValueError(f'unrecognized transcript fence at line {opening}')
                kind = 'illustrated session'
            elif opening in standalone:
                kind = 'standalone illustration'
            elif opening in legacy_outputs:
                kind = 'legacy expectation'
            elif opening == 7526:
                kind = 'standalone expectation'
            elif definitions.match(source) or opening in illustrative_bindings:
                kind = 'illustrative definition'
            elif opening in expansions:
                kind = 'illustrative expansion'
            else:
                kind = 'syntax fragment'
            ledger.append(dict(line=opening, phase=kind))
        elif 'code' in parts or any(word.startswith('code=') for word in parts):
            phase = ('retained equivalent' if 'pending' in parts else
                     'evaluator' if 'runtime' in parts else
                     'evaluator and public library' if 'bootstrap' in parts else 'public library')
            for offset, row in fields(source):
                op = row[0]
                if op == 'set':
                    names = row[1::2]
                elif op in ('def', 'mac', 'form', 'vir', 'loc', 'syn', 'com'):
                    names = row[1:2]
                else:
                    names = [' '.join(row)[:100]]
                for name in names:
                    if phase == 'retained equivalent' and (opening + offset, name) not in retained:
                        raise ValueError(f'unaccounted pending definition {name} at line {opening + offset}')
                    override = (op, name) in overrides
                    ledger.append(dict(line=opening + offset, fence=opening, phase=phase, operator=op, name=name,
                                       rbel_override=('evaluator only' if override and name == 'mem' else override)))
        else:
            ledger.append(dict(line=opening, phase='example', header=header))
    return ledger


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--json', action='store_true', help='emit the complete line-numbered index')
    args = parser.parse_args()
    records = inventory()
    if args.json:
        print(json.dumps(records, indent=2, ensure_ascii=False))
    else:
        print('\n'.join(f'{count:4} {phase}' for phase, count in
                        sorted(collections.Counter(r['phase'] for r in records).items())))
