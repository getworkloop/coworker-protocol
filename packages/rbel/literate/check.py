#!/usr/bin/env python3
"""Extract and verify the first literate rbel chapter; standard library only."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
FENCE = re.compile(r" {0,3}(`{3,}|~{3,})([^\r\n]*)\r?\n?\Z")


def block_header(info, named_kinds=('example',)):
    if info == 'rbel code':
        return 'code', None
    named = re.fullmatch(r'rbel ([a-z]+)=([a-z][a-z0-9-]*)', info)
    if named and named[1] in named_kinds:
        return named.groups()
    return None


def split_example(body, location):
    parts = re.split(r"(?m)^(=>|!>|~=>)(?=[ \t\r\n]|$)", body)
    if len(parts) != 3 or not parts[0].strip() or not parts[2].strip():
        raise ValueError(f"{location}: expected expression, one => or ~=> marker, expected value")
    return parts[0].strip(), parts[1], parts[2].strip()


def extract(text):
    definitions, examples, names = [], [], set()
    lines = text.splitlines(keepends=True)
    index = 0
    while index < len(lines):
        opening = FENCE.fullmatch(lines[index])
        index += 1
        if not opening:
            continue
        marker, info = opening.groups()
        info = info.strip()
        header = block_header(info)
        if info.startswith('rbel') and not header:
            raise ValueError(f"line {index}: unsupported rbel fence: {info}")
        start = index
        closing = re.compile(r" {0,3}" + re.escape(marker[0]) +
                             "{" + str(len(marker)) + r",}[ \t]*\r?\n?\Z")
        while index < len(lines) and not closing.fullmatch(lines[index]):
            index += 1
        if index == len(lines):
            raise ValueError(f"line {start}: unclosed fence")
        body = ''.join(lines[start:index])
        index += 1
        if not header:
            continue
        kind, name = header
        if name is not None:
            if name in names:
                raise ValueError(f"line {start}: duplicate block name {name}")
            names.add(name)
        if not body.strip():
            raise ValueError(f"line {start}: empty {kind} block")
        if kind == 'code':
            definitions.append(body)
        else:
            expression, comparison, expected = split_example(body, name)
            marker = "different\n" if comparison in ("!>", "~=>") else ""
            # Newlines prevent a trailing Bel comment swallowing row syntax.
            examples.append(f"({name}\n{expression}\n{expected}\n{marker})\n")
    if not definitions or not examples:
        raise ValueError('chapter must contain definitions and examples')
    return ''.join(definitions).encode('utf-8'), ''.join(examples), len(examples)


def published_fragment(path, data=None):
    if data is None:
        data = path.read_bytes()
    if path.suffix == '.md':
        body = data.split(b'```rbel code\n', 1)[1]
        return body.split(b'\n```\n', 1)[0] + b'\n'
    return data


def published_fragments(root):
    chapters = sorted(root.glob('*.rbel.md'))
    return chapters or sorted(root.glob('*.bel'))


def check_pin(definitions):
    pin = json.loads((ROOT / 'literate/source-pin.json').read_text())
    origin = json.loads((ROOT / 'ORIGIN.json').read_text())
    # Pin original source identity, not mutable notes about later local changes.
    identity = ('repository', 'revision', 'upstream_path', 'published_name')
    if any(pin['upstream'].get(key) != origin.get(key) for key in identity):
        raise ValueError('upstream provenance differs from source pin')
    reference = published_fragment(ROOT / pin['foundation']['path'])
    for label, content in [('extracted definitions', definitions), ('reference', reference)]:
        if hashlib.sha256(content).hexdigest() != pin['foundation']['sha256']:
            raise ValueError(f'{label}: foundation SHA-256 differs from source pin')
    if definitions != reference:
        raise ValueError('extracted definitions differ from reference bytes')
    fragments = published_fragments(ROOT / 'implementation/native/examples/bootstrap')
    complete = b''.join(map(published_fragment, fragments))
    if (len(fragments) != pin['bootstrap']['fragments'] or
            hashlib.sha256(complete).hexdigest() != pin['bootstrap']['sha256']):
        raise ValueError('complete bootstrap differs from source pin')
    return pin


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--chapter', type=Path, default=ROOT / 'literate/foundation.rbel.md')
    parser.add_argument('--bootstrap-chapters', action='store_true')
    parser.add_argument('--extract-only', action='store_true', help='verify bytes and extract without running examples')
    args = parser.parse_args()
    # Read bytes before decoding so universal-newline conversion cannot hide drift.
    definitions, examples, count = extract(args.chapter.read_bytes().decode('utf-8'))
    pin = check_pin(definitions)
    output = ROOT / 'target/literate'
    output.mkdir(parents=True, exist_ok=True)
    source_path, examples_path = output / 'foundation.rbel', output / 'foundation-examples.bel'
    source_path.write_bytes(definitions)
    examples_path.write_text(examples, encoding='utf-8')
    print(f"Pinned foundation and {pin['bootstrap']['fragments']}-fragment bootstrap verified; "
          f'extracted {count} examples.', flush=True)
    if not args.extract_only:
        subprocess.run([str(ROOT / 'target/rbel-wasm-bootstrap/bin/rbel'), 'check', str(args.chapter)],
                       cwd=ROOT, check=True)
    if args.bootstrap_chapters and not args.extract_only:
        chapters = published_fragments(ROOT / 'implementation/native/examples/bootstrap')
        code = b'\n'.join(map(published_fragment, chapters))
        examples = b'\n'.join(
            b'```rbel example=' + chapter.read_bytes().split(b'```rbel example=', 1)[1]
            for chapter in chapters if b'```rbel example=' in chapter.read_bytes()
        )
        assembled = output / 'bootstrap-chapters.rbel.md'
        assembled.write_bytes(b'```rbel code\n' + code + b'\n```\n\n' + examples)
        subprocess.run([str(ROOT / 'target/rbel-wasm-bootstrap/bin/rbel'), 'check', str(assembled)],
                       cwd=ROOT, check=True)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f'error: {error}', file=sys.stderr)
        sys.exit(1)
