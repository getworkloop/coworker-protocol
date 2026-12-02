"""Index reference forms and adjacent illustrations without evaluating them."""
import argparse
import collections
import json
import re
import runpy
from pathlib import Path

blocks = runpy.run_path(str(Path(__file__).with_name('check-examples.py')))['blocks']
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
    for opening, header, lines in blocks():
        parts = header.split()
        source = '\n'.join(lines)
        if not header.startswith('```rbel '):
            kind = 'illustration'
            if any(line.startswith('> ') for line in lines):
                kind = 'illustrated session'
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
                    ledger.append(dict(line=opening + offset, fence=opening, phase=phase, operator=op, name=name))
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
