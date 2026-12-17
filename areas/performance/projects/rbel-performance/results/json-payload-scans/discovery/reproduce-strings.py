"""Reproduce the Studio string replay on stdout from the repository root."""
import hashlib
import json
from pathlib import Path
import re

source = Path("areas/performance/projects/rbel-performance/benchmarks/codex-thread-start-sanitized.json")
text = source.read_text()
assert len(text.encode()) == 1785
inputs = []
expected = []
# Only this frozen fixture has these 89 unescaped strings.
for match in re.finditer('"[^"]*"', text):
    inputs.append(json.dumps(text[match.start():]))
    value = match[0] if match[0] != '""' else 'nil'
    expected.append(f"({value} {json.dumps(text[match.end():])})")
assert len(inputs) == 89
document = (
    '```rbel code=setup\n(set probe/inputs (list ' + ' '.join(inputs) + '))\n```\n\n'
    '```rbel id=string example\n(map std/json/reader/string probe/inputs)\n'
    '=> (' + ' '.join(expected) + ')\n```\n'
)
assert hashlib.sha256(document.encode()).hexdigest() == (
    "7d61621948e1116a79052756a145953255463af187f20f2490ce9dc5f5fc9af4"
)
print(document, end="")
