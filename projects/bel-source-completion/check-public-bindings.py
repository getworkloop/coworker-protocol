"""Check that public reference definitions and assignments have global bindings.

This is an availability check, not proof of each binding's behavior. The
reference examples and check-library.py exercise behavior separately.
"""
import json
import runpy
import subprocess
import sys
from pathlib import Path

if len(sys.argv) < 2:
    raise SystemExit('usage: python3 check-public-bindings.py /path/to/rbel [arguments...]')

here = Path(__file__).resolve().parent
rows = runpy.run_path(str(here / 'reference-index.py'))['inventory']()
names = sorted({row['name'] for row in rows
                if row.get('operator') in ('def', 'mac', 'set')
                and row.get('phase') in ('public library', 'evaluator and public library')})
# Check both the RBel surface and every original reference operation.
defaults = (here.parents[1] / 'areas/rbel/default-names.txt').read_text().split()
if len(defaults) != 92 or len(set(defaults)) != 92:
    raise SystemExit('Expected 92 distinct default names')
syntax = {'def', 'fn', 'mac', 'if', 'quote', 'bquote', 'comma', 'comma-at',
          'where', 'dyn', 'after', 'ccc', 'thread', 'o'}
hidden = sorted(set(names) - set(defaults) - syntax)
expected = sorted(set(defaults) | {f'bel/{name}' for name in names})
names = expected + hidden
forms = [f'(if (get (bel/sym {json.dumps(name, ensure_ascii=False)}) globe identical?) t nil)' for name in names]
result = subprocess.run([*sys.argv[1:], '--eval', *forms], capture_output=True, text=True, timeout=120)
if result.returncode:
    raise SystemExit(f'Could not check public bindings: {result.stderr.strip()}')
values = result.stdout.splitlines()
if len(values) != len(names):
    raise SystemExit(f'Expected {len(names)} results, received {len(values)}')
missing = [name for name, value in zip(expected, values) if value != 't']
unexpected = [name for name, value in zip(hidden, values[len(expected):]) if value != 'nil']
if missing or unexpected:
    raise SystemExit(f'Missing bindings {missing}, unexpected defaults {unexpected}')
print(f'Checked {len(defaults)} defaults, {len(expected)-len(defaults)} Bel names and {len(hidden)} retired spellings.')
