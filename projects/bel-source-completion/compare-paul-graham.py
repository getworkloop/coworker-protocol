#!/usr/bin/env python3
"""Compare the RBel code fences to Paul Graham's published Bel forms.

Each original form must occur verbatim, including its internal whitespace and
comments. Forms may appear in a different order. This does not check guide
prose or runtime behavior.
"""
import argparse
import collections
import hashlib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UPSTREAM = ROOT / 'areas/rbel/reference/paul-graham-bel.bel'
DOCUMENT = ROOT / 'areas/rbel/bel.rbel.md'
UPSTREAM_SHA256 = 'be1a63fd610ec4b2088449a9522a55a1a013a955a970bc7083738839a8be5a9d'
TOKEN = re.compile(r'''\s+|;[^\n]*|"(?:\\.|[^"\\])*"|¦(?:\\.|[^¦\\])*¦|\\(?:[A-Za-z]+|.)|,@|['`,()\[\]]|[^\s;()\[\]'"`,]+''', re.S)
FENCE = re.compile(r'^```rbel[ \t]+code(?:[ \t][^\n]*|=[^\n]*)?\n(.*?)^```[ \t]*$', re.M | re.S)


def forms(source):
    source = source.lstrip('\ufeff')
    matches = [m for m in TOKEN.finditer(source)
               if not m.group().isspace() and not m.group().startswith(';')]
    items = [m.group() for m in matches]

    def end(index):
        if index >= len(items):
            raise ValueError('unfinished form')
        token = items[index]
        if token in ("'", '`', ',', ',@'):
            return end(index + 1)
        if token not in ('(', '['):
            if token in (')', ']'):
                raise ValueError('unexpected closing delimiter')
            return index + 1
        close = ')' if token == '(' else ']'
        index += 1
        while index < len(items) and items[index] != close:
            index = end(index)
        if index == len(items):
            raise ValueError('unclosed form')
        return index + 1

    result = []
    i = 0
    while i < len(items):
        j = end(i)
        result.append((tuple(items[i:j]), source[matches[i].start():matches[j-1].end()]))
        i = j
    return result


def compare(upstream, document):
    original = forms(upstream)
    installed = collections.Counter(raw for block in FENCE.findall(document)
                                    for _, raw in forms(block))
    missing = []
    for form, raw in original:
        if installed[raw]:
            installed[raw] -= 1
        else:
            missing.append(form)
    return len(original), missing


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--report', action='store_true', help='report differences without failing')
    args = parser.parse_args()
    raw = UPSTREAM.read_bytes()
    if hashlib.sha256(raw).hexdigest() != UPSTREAM_SHA256:
        raise SystemExit('The pinned Paul Graham source does not match its published digest.')
    total, missing = compare(raw.decode('utf-8-sig'), DOCUMENT.read_text())
    print(f'{total - len(missing)} of {total} original forms occur in RBel code fences; {len(missing)} differ or are missing.')
    for form in missing:
        print(' '.join(form[:3]))
    return int(bool(missing) and not args.report)


if __name__ == '__main__':
    raise SystemExit(main())
