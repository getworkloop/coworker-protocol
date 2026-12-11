#!/usr/bin/env python3
"""Check that the published guide text survives the RBel presentation.

RBel adds code and examples and marks up the text. Check the guide's words and
punctuation as a subsequence, then pin the complete normalized document so
new additions or changes require review. The cadr section may precede mem.
"""
import hashlib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GUIDE = ROOT / 'areas/rbel/reference/paul-graham-bel-guide.txt'
DOCUMENT = ROOT / 'areas/rbel/bel.rbel.md'
GUIDE_SHA256 = '1ad2e98ca02bb7e37561439741d50fcc378f7e8391c0f196c365856ba9a6f19b'
# This pins the current presentation, including existing RBel additions. It is
# not evidence that every existing addition is part of the published guide.
DOCUMENT_TOKENS_SHA256 = '90902fee29864389d14e0d05130b2d36255f7774ed9b9865f838864e3316f534'
MOVED = ("Then come three common combinations of car and cdr: cadr, which gets "
         "the second element of a list, cddr, which takes two elements off the "
         "front, and caddr, which gets the third element. We'll have other ways "
         "to do these things once we've defined numbers.")
TOKEN = re.compile(r"[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*|[^\w\s]")


def normalize(text, *, document):
    if document:
        text = re.sub(r'^```[^\n]*$', '', text, flags=re.M)
        text = re.sub(r'^# The Bel Language\s+12 Oct 2019\s*$', '', text, flags=re.M)
        text = text.replace('=>', '')
    else:
        text = re.sub(r'^The Bel Language\s+12 Oct 2019\s*$', '', text, flags=re.M)
        text = re.sub(r'^>\s?', '', text, flags=re.M)
    return TOKEN.findall(text.replace('`', ''))


def remove_once(tokens, part):
    matches = [i for i in range(len(tokens) - len(part) + 1) if tokens[i:i+len(part)] == part]
    if len(matches) != 1:
        raise ValueError(f'Expected one occurrence of the moved section, found {len(matches)}')
    i = matches[0]
    return tokens[:i] + tokens[i+len(part):]


def check_presentation(document, expected):
    tokens = normalize(document, document=True)
    actual = hashlib.sha256('\0'.join(tokens).encode('utf-8')).hexdigest()
    if actual != expected:
        raise ValueError('The normalized RBel presentation changed; review additions and update its digest.')


def check(guide, document):
    moved = normalize(MOVED, document=False)
    original = remove_once(normalize(guide, document=False), moved)
    candidate = iter(remove_once(normalize(document, document=True), moved))
    for index, token in enumerate(original):
        if not any(found == token for found in candidate):
            context = ' '.join(original[max(0, index-8):index+8])
            raise ValueError(f'Guide text missing or out of order near: {context}')


def main():
    raw = GUIDE.read_bytes()
    if hashlib.sha256(raw).hexdigest() != GUIDE_SHA256:
        raise SystemExit('The pinned guide does not match its recorded digest.')
    document = DOCUMENT.read_text()
    if not document.startswith('# The Bel Language   12 Oct 2019\n'):
        raise SystemExit('The published guide title or date has changed.')
    check(raw.decode('utf-8-sig'), document)
    check_presentation(document, DOCUMENT_TOKENS_SHA256)
    print('Guide words and punctuation occur in order; the normalized RBel presentation matches its recorded digest.')


if __name__ == '__main__':
    main()
