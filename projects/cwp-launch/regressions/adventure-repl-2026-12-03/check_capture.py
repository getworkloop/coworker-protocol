#!/usr/bin/env python3
"""Validate retained evidence only; does not run the REPL or a provider."""
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
manifest = json.loads((HERE / 'manifest.json').read_text())
for name, digest in manifest['files'].items():
    assert hashlib.sha256((HERE / name).read_bytes()).hexdigest() == digest, name
arity = json.loads((HERE / 'primitive-arity.json').read_text())
exited = json.loads((HERE / 'unexpected-exit.json').read_text())
for capture in (arity, exited):
    assert capture['head'] == manifest['base_revision']
    assert capture['dirty'] and not capture['completed']
assert arity['error'] == 'REPL evaluation failed in dungeon_live_opening'
assert arity['phases'][-1]['phase'] == 'dungeon_live_opening'
assert 'too many arguments to bootstrap primitive' in arity['phases'][-1]['output']
assert exited['error'] == 'REPL exited during pocket_live_recall'
assert exited['phases'][-1]['phase'] == 'pocket_live_recall'
assert 'inspect_records_and_state' not in [p['phase'] for p in exited['phases']]
assert arity['phases'][-1]['submission'] == next(
    p['submission'] for p in exited['phases'] if p['phase'] == 'dungeon_live_opening')
for phase, author in [('dungeon_stock_software_door', 'gm'),
                      ('pocket_custom_software_berry', 'monsterGM')]:
    output = next(p['output'] for p in exited['phases'] if p['phase'] == phase)
    assert '(author ' + author + ')' in output
    assert '(roll 8)' in output and '(reply_to (' in output
print('Retained checksums, failure boundaries, shared opening, and software reply evidence verified.')
