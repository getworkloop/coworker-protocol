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
# RBel publishes these reference operations only under their Bel names.
qualified = {'car', 'cdr', 'cons', 'cadr', 'caddr', 'dedup', 'keep', 'len', 'drop', 'nth', 'find', 'sort', 'function', 'with', 'reduce',
             '--', '^w', 'awhen', 'nchar', 'pushnew', 'readall', 'readas', 'tabrem', 'tem', 'whilet', 'wipe'}
names = [f'bel/{name}' if name in qualified else name for name in names]
# sym creates a literal name without applying reader shorthand to its spelling.
forms = [f'(if (get (sym {json.dumps(name, ensure_ascii=False)}) globe id) t nil)' for name in names]
result = subprocess.run([*sys.argv[1:], '--eval', *forms], capture_output=True, text=True, timeout=120)
if result.returncode:
    raise SystemExit(f'Could not check public bindings: {result.stderr.strip()}')
values = result.stdout.splitlines()
if len(values) != len(names):
    raise SystemExit(f'Expected {len(names)} results, received {len(values)}')
missing = [name for name, value in zip(names, values) if value != 't']
if missing:
    raise SystemExit('Missing public bindings: ' + ', '.join(missing))
print(f'All {len(names)} public definition and assignment names are bound.')
