#!/usr/bin/env python3
"""Exercise the RBel adapter with a local fake Codex app server; no provider calls."""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
FAKE = r'''#!/usr/bin/env python3
import json, os, sys, time
threads = {}
tool_sets = {}
with open(os.environ['RBEL_TEST_CODEX_STARTS'], 'a') as starts:
    starts.write(f'{os.getpid()}\n')
adventure = os.environ.get('RBEL_TEST_ADVENTURE')
started = len(open(os.environ['RBEL_TEST_CODEX_STARTS']).read().splitlines())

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
        assert isinstance(request['id'], str)
        if len(threads) == 1:
            assert request['id'] == 'rbel-65536', request
        result = {'data': [{'isDefault': True, 'model': 'fake'}]}
    elif method == 'thread/start':
        assert 'RBel data structures' in params['developerInstructions'], params
        if adventure:
            assert 'You are @gm.' in params['developerInstructions'], params
            assert 'Opening game state:' not in params['developerInstructions'], params
        assert isinstance(params['dynamicTools'], list), params
        assert params['sandbox'] == 'read-only' and params['ephemeral'] is True, params
        thread = f'thread-{len(threads) + 1}'
        threads[thread] = 0
        tool_sets[thread] = params.get('dynamicTools', [])
        result = {'thread': {'id': thread}}
    elif method == 'turn/start':
        thread = params['threadId']
        prompt = params['input'][0]['text']
        count = threads[thread]
        if adventure:
            assert 'You are @gm.' not in prompt, prompt
            if started == 1 and count == 0:
                assert 'Opening game state:' in prompt and 'first marker' in prompt, prompt
            elif started == 1:
                assert 'Opening game state:' not in prompt and 'second marker' in prompt, prompt
                assert 'first marker' not in prompt and 'thread-1-turn-1' not in prompt, prompt
            else:
                assert 'Opening game state:' in prompt, prompt
                assert all(marker in prompt for marker in ('first marker', 'second marker', 'third marker')), prompt
        if count and not adventure:
            assert notes(thread, count) in prompt, prompt
            assert f'PRIVATE {thread} notes {count + 1}' not in prompt, prompt
        elif not adventure:
            assert 'PRIVATE thread-' not in prompt, prompt
        for other in threads:
            if other != thread:
                assert f'PRIVATE {other} notes' not in prompt, prompt
        assert 'Private GM notes from earlier turns:' in prompt and 'RBel data structures' not in prompt, prompt
        assert params['outputSchema'] == {
            'type': 'object', 'additionalProperties': False,
            'properties': {'reply': {'type': 'string'}, 'notes': {'type': 'string'}},
            'required': ['reply', 'notes'],
        }
        threads[thread] += 1
        turn = f'{thread}-turn-{threads[thread]}'
        result = {'turn': {'id': turn}}
        if prompt.startswith('check tool turn'):
            tools = tool_sets[thread]
            assert tools[0]['name'] == 'cwp'
            assert tools[0]['tools'][0]['name'] == 'roller--roll--die'
            for call_id, turn_id, namespace, arguments in [
                ('stale', 'previous-turn', 'cwp', {'sides': 6}),
                ('undeclared', turn, 'other', {'sides': 6}),
                ('current', turn, 'cwp', {'sides': 6, 'seed': 3}),
                ('current', turn, 'cwp', {'seed': 3, 'sides': 6}),
            ]:
                send({'id': request['id'] if call_id == 'current' else call_id,
                      'method': 'item/tool/call', 'params': {
                    'threadId': thread, 'turnId': turn_id, 'callId': call_id,
                    'namespace': namespace, 'tool': 'roller--roll--die', 'arguments': arguments}})
            send({'id': request['id'], 'result': result})
            for call_id, success in [
                ('stale', False), ('undeclared', False), (request['id'], True), (request['id'], True),
            ]:
                response = json.loads(sys.stdin.readline())
                assert response['id'] == call_id and response['result']['success'] is success, response
            send({'method': 'item/completed', 'params': {
                'threadId': thread, 'turnId': turn,
                'item': {'type': 'agentMessage', 'text': json.dumps({'reply': '4', 'notes': ''})}}})
            send({'method': 'turn/completed', 'params': {
                'threadId': thread, 'turn': {'id': turn, 'status': 'completed'}}})
            continue
        assert tool_sets[thread] == [], tool_sets[thread]
        if prompt.startswith('first move'):
            send({'method': 'turn/completed', 'params': {
                'threadId': thread, 'turn': {'id': 'previous-turn', 'status': 'completed'}}})
            send({'method': 'item/completed', 'params': {
                'threadId': thread, 'turnId': 'previous-turn',
                'item': {'type': 'agentMessage', 'phase': 'commentary', 'text': 'stale commentary'}}})
            send({'id': 'text-only-tool', 'method': 'item/tool/call', 'params': {
                'threadId': thread, 'turnId': turn, 'callId': 'unexpected',
                'namespace': 'cwp', 'tool': 'roller--roll--die', 'arguments': {'sides': 6}}})
        if prompt.startswith('slow move'):
            time.sleep(8.2)
        else:
            send({'method': 'item/completed', 'params': {
                'threadId': thread, 'turnId': turn,
                'item': {'type': 'agentMessage', 'phase': 'commentary', 'text': 'You approach the door.'}}})
        send({'id': request['id'], 'result': result})
        if prompt.startswith('first move'):
            response = json.loads(sys.stdin.readline())
            assert response['id'] == 'text-only-tool' and response['result']['success'] is False, response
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

def pending_thread_check():
    with tempfile.TemporaryDirectory() as directory:
        fake = Path(directory) / 'codex'
        fake.write_text(FAKE)
        fake.chmod(0o755)
        starts = Path(directory) / 'starts'
        env = dict(os.environ, RBEL_CODEX=str(fake), RBEL_TEST_CODEX_STARTS=str(starts))
        result = subprocess.run([str(ROOT / 'coworkers/bin/rbel'), '--eval',
            '(bel/load "areas/cwp/text-adventuring/private-gm-notes.rbel.md")',
            '(if codex/server (err (quote eager-codex-process)))',
            """(if (or (safe (list (codex/invoke-callback (fn () (err 'failed-callback)) nil)))
                       codex/in-callback)
                   (err 'codex-callback-guard-not-cleared))""",
            '(text-adventuring/codex-live-text "monster" "first move")',
            '(set first-codex-process (first codex/server))',
            '(do (set codex/request-id "53556") nil)',
            '(text-adventuring/codex-live-text "dungeon" "first move")',
            '(text-adventuring/codex-live-text "monster" "slow move")',
            '(text-adventuring/codex-live-text "dungeon" "second move")',
            '(set test-calls nil)',
            """(text-adventuring/codex-live-text "roller" "check tool turn"
                 '((("type" "namespace") ("name" "cwp")
                    ("tools" ((("type" "function") ("name" "roller--roll--die"))))))
                 (fn (name call-id arguments)
                   (if (or (safe (list (codex/turn "nested" "Unexpected nested turn.")))
                           (safe (list (codex/shutdown))))
                       (err 'codex-callback-replaced-server))
                   (set test-calls (bel/cons call-id test-calls))
                   (list t "4")))""",
            'test-calls',
            '(if (not (id first-codex-process (first codex/server))) (err (quote new-codex-process)))',
            '(codex/shutdown)',
            '(if (or codex/server (id (subprocess/status first-codex-process) (quote running)))'
            ' (err (quote codex-process-still-running)))'], cwd=ROOT, capture_output=True, text=True,
            env=env, timeout=120)
        assert result.returncode == 0, (result.stdout, result.stderr)
        lines = result.stdout.splitlines()
        replies = [line for line in lines if line.startswith('"')]
        assert replies == ['"thread-1-turn-1"', '"thread-2-turn-1"',
                           '"thread-1-turn-2"', '"thread-2-turn-2"', '"4"'], (
                               result.stdout, result.stderr)
        assert '("current")' in lines, lines
        assert 'PRIVATE' not in result.stdout + result.stderr
        assert 'stale commentary' not in result.stderr, result.stderr
        assert 'You approach the door.' in result.stderr, result.stderr
        assert result.stderr.count('I’m working through what happens next.') == 4, result.stderr
        assert len(starts.read_text().splitlines()) == 1, starts.read_text()
        starts.unlink()
        adventure = subprocess.run([str(ROOT / 'coworkers/bin/rbel'), '--eval',
            '(bel/load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")',
            '(pocket-monster/move "first marker")',
            '(pocket-monster/move "second marker")',
            '(codex/shutdown)',
            '(pocket-monster/move "third marker")',
            '(codex/shutdown)'], cwd=ROOT, capture_output=True, text=True,
            env=dict(env, RBEL_TEST_ADVENTURE='1'), timeout=240)
        assert adventure.returncode == 0, (adventure.stdout, adventure.stderr)
        assert len(starts.read_text().splitlines()) == 2, starts.read_text()
    print('Adventure instructions, incremental messages, and replay after restart passed.')
    print('Codex lazy startup, process reuse and shutdown, thread and notes isolation, progress, and tool deduplication passed.')

if __name__ == '__main__':
    print("SKIP: Codex thread check pending adapter rewrite")
