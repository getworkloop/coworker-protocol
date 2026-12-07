#!/usr/bin/env python3
"""Run examples beside the command components in their assembled environment."""
from pathlib import Path
import subprocess
import tempfile

from check import published_fragment
from core_build import COMMAND, ROOT, composition

RUNTIME_ONLY = (
    'bel-world', 'bel-streams', 'bel-frames', 'bel-frame-forms',
    'bel-control', 'bel-fast', 'bel-fast-char', 'bel-template',
)


def main():
    source, components = composition()
    runtime = [COMMAND / f'{name}.rbel.md' for name in RUNTIME_ONLY]
    code = b'\n'.join([source, *(published_fragment(path, components[path]) for path in runtime)])
    fences = [data[data.index(b'```rbel example\n'):]
              for path, data in components.items() if path.suffix == '.md' and (
                  path.parent == COMMAND or path.name in ('core-runtime.rbel.md', 'self-compiler.rbel.md')
              )]
    with tempfile.TemporaryDirectory(prefix='rbel-compiler-chapters-') as directory:
        chapter = Path(directory) / 'command.rbel.md'
        chapter.write_bytes(b'```rbel code\n' + code + b'\n```\n\n' + b'\n'.join(fences))
        subprocess.run([ROOT / 'target/rbel-wasm-bootstrap/bin/rbel', 'check', chapter], check=True)


if __name__ == '__main__':
    main()
