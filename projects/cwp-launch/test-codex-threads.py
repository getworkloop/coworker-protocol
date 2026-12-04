#!/usr/bin/env python3
"""Exercise the native adapter with a local fake Codex app server; no provider calls."""
import os
from pathlib import Path
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
FAKE = r'''#!/usr/bin/env python3
import json, sys, time
threads = {}
def notes(thread, count):
    return f'# Private GM notes\n\n```rbel code=gm-state\n(set gm/state (quote ((secret "PRIVATE {thread} notes {count}") (turn {count}))))\n```\n'
def send(value):
    print(json.dumps(value), flush=True)
for line in sys.stdin:
    request = json.loads(line)
    method, params = request['method'], request.get('params', {})
    if method == 'initialized':
        continue
    if method == 'initialize':
        result = {}
    elif method == 'model/list':
        result = {'data': [{'isDefault': True, 'model': 'fake'}]}
    elif method == 'thread/start':
        thread = f'thread-{len(threads) + 1}'
        threads[thread] = 0
        result = {'thread': {'id': thread}}
    elif method == 'turn/start':
        thread = params['threadId']
        prompt = params['input'][0]['text']
        count = threads[thread]
        if count:
            assert notes(thread, count) in prompt, prompt
            assert f'PRIVATE {thread} notes {count + 1}' not in prompt, prompt
        else:
            assert 'PRIVATE thread-' not in prompt, prompt
        for other in threads:
            if other != thread:
                assert f'PRIVATE {other} notes' not in prompt, prompt
        assert 'gm-notes.rbel.md' in prompt and 'RBel data structures' in prompt, prompt
        assert params['outputSchema']['required'] == ['reply', 'notes']
        threads[thread] += 1
        turn = f'{thread}-turn-{threads[thread]}'
        result = {'turn': {'id': turn}}
        if prompt.startswith('slow move'):
            time.sleep(8.2)
        else:
            send({'method': 'item/completed', 'params': {
                'threadId': thread, 'turnId': turn,
                'item': {'type': 'agentMessage', 'phase': 'commentary', 'text': 'You approach the door.'}}})
        send({'id': request['id'], 'result': result})
        send({'method': 'item/completed', 'params': {
            'threadId': thread, 'turnId': turn,
            'item': {'type': 'agentMessage', 'text': json.dumps({'reply': turn, 'notes': notes(thread, threads[thread])})}}})
        send({'method': 'turn/completed', 'params': {
            'threadId': thread, 'turn': {'id': turn, 'status': 'completed'}}})
        continue
    else:
        raise RuntimeError(method)
    send({'id': request['id'], 'result': result})
'''

def frame(text):
    data = text.encode()
    return struct.pack('<I', len(data)) + data


def main():
    adapter = ROOT / 'coworkers/rbel-codex/target/debug/rbel-codex'
    with tempfile.TemporaryDirectory() as directory:
        fake = Path(directory) / 'codex'
        fake.write_text(FAKE)
        fake.chmod(0o755)
        env = dict(os.environ, RBEL_CODEX=str(fake))
        requests = [('monster', 'first move'), ('dungeon', 'first move'),
                    ('monster', 'slow move'), ('dungeon', 'second move')]
        result = subprocess.run([str(adapter)],
                                input=b''.join(frame(key) + frame(prompt) for key, prompt in requests),
                                capture_output=True, env=env, check=True, timeout=20)
        replies, data = [], result.stdout
        while data:
            status = data[0]
            assert status in (0, 2), data
            size = struct.unpack('<I', data[1:5])[0]
            text = data[5:5+size].decode()
            assert 'PRIVATE' not in text, text
            if status == 0:
                replies.append(text)
            data = data[5+size:]
        assert replies == ['thread-1-turn-1', 'thread-2-turn-1',
                           'thread-1-turn-2', 'thread-2-turn-2'], replies
        # Exercise the RBel primitive's keyed request form across the same native boundary.
        env['RBEL_CODEX_ADAPTER'] = str(adapter)
        result = subprocess.run([str(ROOT / 'coworkers/bin/rbel'), '--eval',
            '(rbel/codex-turn (quote ("monster" "first")))',
            '(rbel/codex-turn (quote ("dungeon" "first")))',
            '(rbel/codex-turn (quote ("monster" "second")))'],
            capture_output=True, text=True, env=env, check=True, timeout=30)
        assert result.stdout.splitlines() == ['"thread-1-turn-1"', '"thread-2-turn-1"',
                                               '"thread-1-turn-2"'], (result.stdout, result.stderr)
    print('Codex thread continuity, private notes continuity/isolation, and progress framing passed (fake local server).')

if __name__ == '__main__':
    main()
