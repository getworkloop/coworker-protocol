"""Compare the frozen reference with the revision that started this project."""
import difflib
import pathlib
import re
import subprocess

root = pathlib.Path(__file__).resolve().parents[2]
path = 'areas/rbel/bel.rbel.md'
baseline = subprocess.check_output(['git', 'show', f'9485fe0:{path}'], cwd=root)
current = (root / path).read_bytes()
old_lines = baseline.splitlines(keepends=True)
new_lines = current.splitlines(keepends=True)
if len(old_lines) != len(new_lines):
    raise SystemExit('The number of reference lines changed')

def enabled(before, after):
    if not re.fullmatch(rb'```rbel [^\r\n]+\n', before):
        return False
    words = before.decode().split()
    choices = []
    if 'pending' in words:
        active = [word for word in words if word != 'pending']
        choices.append(active)
        if active[1] == 'code':
            choices.extend([active + ['runtime'], active + ['bootstrap']])
    if words[-1] == 'runtime':
        choices.append([*words[:-1], 'bootstrap'])
    return any((' '.join(choice) + '\n').encode() == after for choice in choices)

changes = 0
for number, (before, after) in enumerate(zip(old_lines, new_lines), 1):
    if before == after:
        continue
    if not enabled(before, after):
        raise SystemExit(f'Unexpected reference change at line {number}: {before!r} -> {after!r}')
    changes += 1
print(f'{changes} enabling reference directives. All other bytes match 9485fe0.')
