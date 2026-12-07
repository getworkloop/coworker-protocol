"""Transpile a UTF-8 rbel document or check its document references."""
import argparse
from dataclasses import dataclass
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

PACKAGE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(PACKAGE / 'literate'))
from check import FENCE, block_header

HEADING = re.compile(r' {0,3}(#{1,6})(?:[ \t]+(.*)|$)')
ANCHOR = re.compile(r'\{#rbel prose=([a-z][a-z0-9-]*)\}[ \t]*$')
RUNTIME = Path(__file__).with_name('references.rbel').resolve()
PARAGRAPH_FENCE = 'bel paragraph'
RAW_WRAPPER = '<!-- rbel:plain-source'


def lines(text):
    return re.findall(r'[^\n]*\n|[^\n]+$', text)


def fence_for(text):
    width = max((len(run) for run in re.findall(r'`+', text)), default=0)
    return '`' * max(3, width + 1)


@dataclass
class Block:
    kind: str
    source: str
    name: str = 'nil'
    level: int = 0


def blocks(markdown):
    source = lines(markdown)
    names = set()
    parts = []
    i = 0
    while i < len(source):
        start = i
        line = source[i]
        i += 1
        opening = FENCE.fullmatch(line)
        if opening:
            marker, info = opening.groups()
            close = re.compile(r' {0,3}' + marker[0] + '{' + str(len(marker)) + r',}[ \t]*\r?\n?')
            while i < len(source) and not close.fullmatch(source[i]):
                i += 1
            if i == len(source):
                raise ValueError(f'unclosed fence at line {start + 1}')
            i += 1
            header = block_header(info.strip())
            if info.strip().startswith('rbel definition='):
                raise ValueError(f'use a bare rbel code fence at line {start + 1}')
            kind, name = header or ('fence', 'nil')
            if info.strip() == PARAGRAPH_FENCE:
                kind = 'computed'
            parts.append(Block(kind, ''.join(source[start:i]), name or 'nil'))
        elif heading := HEADING.fullmatch(line.rstrip('\r\n')):
            anchor = ANCHOR.search(heading[2] or '')
            name = anchor[1] if anchor else 'nil'
            if anchor and (name == 'nil' or name in names):
                raise ValueError(f'invalid or duplicate section name {name} at line {i}')
            names.add(name)
            parts.append(Block('section', line, name, len(heading[1])))
        else:
            kind = 'paragraph' if line.strip() else 'space'
            if parts and parts[-1].kind == kind:
                parts[-1].source += line
            else:
                parts.append(Block(kind, line))
    return parts


def plain_markdown(code):
    fence = fence_for(code)
    ending = '' if code.endswith('\n') else ' no-final-newline'
    return (f'{RAW_WRAPPER}{ending} -->\n{fence}rbel code\n'
            + code + ('\n' if ending else '') + fence + '\n')


def bel_text(value):
    if any(ord(c) < 32 and c not in '\n' for c in value):
        return '(' + ' '.join('\\u{%x}' % ord(c) for c in value) + ')'
    return '"' + value.replace('\\', '\\\\').replace('"', '\\"') + '"'


# Read the document constructors without running them. Keep executable rbel slices verbatim.
TOKEN = re.compile(r'\s+|;[^\n]*|"(?:\\.|[^"\\])*"|¦(?:\\.|[^¦\\])*¦|'
                   r'\\(?:u\{[\da-fA-F]+\}|[A-Za-z]+|.)|[()\[\]]|,@|[\x27`,]|'
                   r'[^\s;()\[\]"¦\x27`,\\]+', re.S)


def terms(source):
    """Split rbel forms without evaluating them or changing their spelling."""
    tokens = []
    closes = []
    start = None
    end = 0
    for m in TOKEN.finditer(source):
        if m.start() != end:
            raise ValueError('invalid token in document form')
        end = m.end()
        s = m[0]
        if s.isspace() or s.startswith(';'):
            continue
        if start is None:
            start = m.start()
        if s in ('(', '['):
            closes.append(')' if s == '(' else ']')
        elif s in (')', ']'):
            if not closes or closes.pop() != s:
                raise ValueError('unbalanced document form')
        if not closes and s not in ("'", '`', ',', ',@'):
            tokens.append(source[start:end])
            start = None
    if end != len(source) or start is not None:
        raise ValueError('incomplete document form')
    return tokens


def string_value(form):
    if form.startswith('"'):
        return re.sub(r'\\(.)', r'\1', form[1:-1], flags=re.S)
    if re.fullmatch(r'\((?:\\u\{[0-9a-f]+\}(?: |(?=\))))*\)', form):
        return ''.join(chr(int(n, 16)) for n in re.findall(r'\{(\w+)\}', form))
    raise ValueError(f'expected a document string, got {form[:40]}')


def literal_text(value):
    form = bel_text(value)
    return "'" + form if form.startswith('(') else form


def literal_name(name):
    return 'nil' if name == 'nil' else "'" + name


def unquote(form):
    if form.startswith("'"):
        return form[1:]
    raise ValueError(f'expected a quoted value, got {form[:40]}')


def computed_fence(form):
    fence = fence_for(form)
    return f'{fence}{PARAGRAPH_FENCE}\n{form}\n{fence}\n'


def paragraph_markdown(call, argument):
    if argument.startswith(('"', "'(")):
        try:
            prose = string_value(argument.removeprefix("'")) + '\n'
            if blocks(prose) == [Block('paragraph', prose)]:
                return prose
        except ValueError:
            pass  # A quoted expression or fence-like text must stay in code.
    return computed_fence(call)


def computed_row(block):
    opening, *body, closing = lines(block.source)
    body = ''.join(body)
    forms = terms(body)
    if len(forms) != 1 or not forms[0].startswith('('):
        raise ValueError('a bel paragraph fence needs one paragraph call')
    call = forms[0]
    fields = terms(call[1:-1])
    if len(fields) != 2 or fields[0] != 'paragraph':
        raise ValueError('a bel paragraph fence needs (paragraph EXPRESSION)')
    # Retain an explicitly fenced literal and any noncanonical fence spelling.
    if paragraph_markdown(call, fields[1]) == block.source:
        return call
    leading, _, trailing = body.partition(call)
    return f'(document-fence {literal_text(opening + leading)} {call} {literal_text(trailing + closing)})'


def code_row(block, groups):
    opening, *body, closing = lines(block.source)
    body = ''.join(body)
    if block.kind == 'example':
        default = f'```rbel example={block.name}\n'
        expr, sep, expected = body.partition('\n=>\n')
        expected = expected.removesuffix('\n')
        if (opening == default and closing == '```\n' and sep
                and terms(expr) == [expr] and terms(expected) == [expected]):
            return f"(example '{block.name} '{expr} '{expected})"
        return f"'(example-source {block.name} {bel_text(block.source)})"
    groups.append(body)
    if opening == '```rbel code\n' and closing == '```\n':
        return "(code-block)"
    return f"(code-block {literal_text(opening)} {literal_text(closing)})"


def to_raw(markdown, runtime='references.rbel'):
    if markdown.startswith(RAW_WRAPPER):
        body = lines(markdown)
        code = ''.join(body[2:-1])
        if body[0] == RAW_WRAPPER + ' no-final-newline -->\n':
            code = code.removesuffix('\n')
        if markdown == plain_markdown(code):
            return code

    groups = []
    rows = []
    levels = []

    def close_section():
        rows[-1] += ')'
        levels.pop()

    parts = blocks(markdown)
    for i, block in enumerate(parts):
        if block.kind == 'section':
            while levels and levels[-1] >= block.level:
                close_section()
        indent = '    ' + '  ' * len(levels)
        if block.kind == 'space':
            if block.source != '\n' or i == 0 or i == len(parts) - 1:
                rows.append(indent + f"'(space {bel_text(block.source)})")
            continue
        if i and parts[i - 1].kind != 'space':
            rows.append(indent + "'(adjacent)")
        if block.kind == 'section':
            heading = block.source.removesuffix('\n')
            if block.name != 'nil':
                heading = heading.removesuffix(' {#rbel prose=' + block.name + '}')
            row = f'(section {literal_name(block.name)} {literal_text(heading)}'
            levels.append(block.level)
        elif block.kind in ('code', 'example'):
            row = code_row(block, groups)
        elif block.kind == 'computed':
            row = computed_row(block)
        elif block.kind == 'paragraph':
            row = f'(paragraph {literal_text(block.source.removesuffix(chr(10)))})'
        else:
            row = f"'({block.kind} {bel_text(block.source)})"
        rows.append(indent + row)
    while levels:
        close_section()
    if markdown and not markdown.endswith('\n'):
        rows.append("    '(no-final-newline)")
    outline = f'(import {bel_text(runtime)})\n(def document ()\n  (document-blocks\n' + '\n'.join(rows) + '\n  ))\n'
    if len(groups) == 1:
        return groups[0] + '\n' + outline
    semis = ';'
    bodies = ''.join(groups)
    while semis + ' end code block' in bodies:
        semis += ';'
    code = ''.join(body + f'{semis} end code block\n\n' for body in groups)
    return code + outline


def text_argument(form):
    return string_value(form.removeprefix("'"))


def has_runtime_import(forms):
    if len(forms) < 2 or not forms[-2].startswith('('):
        return False
    fields = terms(forms[-2][1:-1])
    return (len(fields) == 2 and fields[0] == 'import' and fields[1].startswith('"')
            and Path(string_value(fields[1])).name == RUNTIME.name)


def to_markdown(raw):
    if not re.search(r'(?m)^\(def\s+document\s+\(\s*\)', raw):
        return plain_markdown(raw)
    forms = terms(raw)
    if not forms:
        return plain_markdown(raw)
    outline = forms[-1]
    fields = terms(outline[1:-1]) if outline.startswith('(') else []
    if len(fields) != 4 or fields[:3] != ['def', 'document', '()'] or not fields[3].startswith('('):
        return plain_markdown(raw)

    root = terms(fields[3][1:-1])
    if not root or root[0] != 'document-blocks':
        return plain_markdown(raw)

    groups = []
    output = []
    trim = False
    needs_separator = False

    def render(form):
        nonlocal trim, needs_separator
        quoted = form.startswith("'")
        form = form.removeprefix("'")
        if not form.startswith('('):
            raise ValueError('expected a document block')
        kind, *args = terms(form[1:-1])
        if quoted != (kind in ('space', 'adjacent', 'no-final-newline', 'fence', 'example-source')):
            raise ValueError(f'unexpected quoting for document block {kind}')
        if kind == 'no-final-newline':
            trim = True
            return
        if kind in ('space', 'adjacent'):
            if kind == 'space':
                output.append(string_value(args[0]))
            needs_separator = False
            return
        if needs_separator:
            output.append('\n')
        needs_separator = True
        if kind == 'section':
            name, title, *children = args
            name = 'nil' if name == 'nil' else unquote(name)
            heading = text_argument(title)
            if name != 'nil' and not ANCHOR.search(heading.rstrip('\r')):
                heading += ' {#rbel prose=' + name + '}'
            output.append(heading + '\n')
            for child in children:
                render(child)
        elif kind == 'paragraph':
            if len(args) != 1:
                raise ValueError('paragraph requires one argument')
            output.append(paragraph_markdown(form, args[0]))
        elif kind == 'document-fence':
            opening, call, closing = args
            output.append(text_argument(opening) + call + text_argument(closing))
        elif kind == 'code-block':
            start, stop = (map(text_argument, args) if args else ('```rbel code\n', '```\n'))
            output.append(start)
            groups.append(len(output))
            output.extend(['', stop])
        elif kind == 'example':
            name, expr, expected = map(unquote, args)
            output.append(f'```rbel example={name}\n{expr}\n=>\n{expected}\n```\n')
        elif kind in ('fence', 'example-source'):
            output.append(string_value(args[-1]))
        else:
            raise ValueError(f'unknown document block {kind}')

    for node in root[1:]:
        render(node)
    prefix, _, suffix = raw.rpartition(outline)
    if has_runtime_import(forms):
        prefix = prefix.rstrip().removesuffix(forms[-2])
    if suffix.strip():
        raise ValueError('unexpected source after document outline')
    if len(groups) == 1:
        output[groups[0]] = prefix.removesuffix('\n')
    else:
        last = re.search(r'(?m)^(;+) end code block\n\n\Z', prefix)
        if groups and not last:
            raise ValueError('missing code block boundary before document')
        for index in groups:
            marker = f'{last[1]} end code block\n\n'
            body, found, prefix = prefix.partition(marker)
            if not found:
                raise ValueError('missing end of code block')
            output[index] = body
        if prefix.strip():
            raise ValueError('document outline is missing a code block')
    result = ''.join(output)
    return result.removesuffix('\n') if trim else result


def prepared(markdown, raw):
    if markdown.startswith(RAW_WRAPPER) and markdown == plain_markdown(raw):
        return markdown
    forms = terms(raw)
    accessors = forms[-2:] if has_runtime_import(forms) else forms[-1:]
    code = '\n'.join(accessors) + '\n'
    fence = fence_for(code)
    return markdown + f'\n{fence}rbel code\n{code}{fence}\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['transpile', 'prepare', 'check'])
    parser.add_argument('source', type=Path)
    args = parser.parse_args()
    source = args.source.read_bytes().decode()
    raw = args.source.suffix == '.rbel'
    if not raw and not args.source.name.endswith('.rbel.md'):
        parser.error('source must end in .rbel or .rbel.md')
    runtime = os.path.relpath(RUNTIME, args.source.resolve().parent)
    markdown = to_markdown(source) if raw else source
    if args.action == 'transpile':
        result = markdown if raw else to_raw(markdown, runtime)
        sys.stdout.buffer.write(result.encode())
        return 0
    chapter_source = prepared(markdown, source if raw else to_raw(markdown, runtime)).encode()
    if args.action == 'prepare':
        sys.stdout.buffer.write(chapter_source)
        return 0
    with tempfile.NamedTemporaryFile(dir=args.source.parent, suffix='.rbel.md') as chapter:
        chapter.write(chapter_source)
        chapter.flush()
        compiler = PACKAGE / 'target/rbel-command/bin/rbel'
        return subprocess.run([compiler, 'check', chapter.name]).returncode


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError) as error:
        sys.exit(str(error))
