#!/usr/bin/env python3
"""Deterministic app-server for the synthetic two-batch proposal benchmark."""
import json, os, sys
from pathlib import Path

log = Path(os.environ['PROPOSAL_FAKE_LOG'])
def send(value):
    print(json.dumps(value), flush=True)
turns = 0
for line in sys.stdin:
    request = json.loads(line)
    method = request.get('method')
    params = request.get('params', {})
    if method == 'initialized':
        continue
    if method == 'initialize':
        result = {}
    elif method == 'model/list':
        result = {'data': [{'isDefault': True, 'model': 'fake'}]}
    elif method == 'thread/start':
        if turns:
            raise RuntimeError('unexpected new thread')
        result = {'thread': {'id': 'proposal-thread'}}
    elif method == 'turn/start':
        turns += 1
        if turns > 2 or params['threadId'] != 'proposal-thread':
            raise RuntimeError('unexpected turn or thread')
        prompt = params['input'][0]['text']
        if 'investigation, interface, code, or operations' not in prompt:
            raise RuntimeError('missing merged proposal category contract')
        expected = ['Please change the demo heading to Abracadabra Live.', 'Also make that heading blue.']
        if expected[0] not in prompt or (turns == 2 and expected[1] not in prompt):
            raise RuntimeError('missing expected transcript history')
        with log.open('a') as stream:
            stream.write(json.dumps({'turn': turns, 'prompt': prompt, 'params': params}) + '\n')
        quote = expected[turns - 1]
        title = ['Change demo heading', 'Make heading blue'][turns - 1]
        proposal = [{'title': title, 'category': 'interface', 'timestamp': ['00:00:03','00:00:08'][turns-1], 'speaker': 'me', 'quote': quote, 'detail': quote, 'confidence': 0.99}]
        turn = f'turn-{turns}'
        send({'id': request['id'], 'result': {'turn': {'id': turn}}})
        send({'method': 'item/completed', 'params': {'threadId': 'proposal-thread', 'turnId': turn, 'item': {'type': 'agentMessage', 'text': json.dumps(proposal)}}})
        send({'method': 'turn/completed', 'params': {'threadId': 'proposal-thread', 'turn': {'id': turn, 'status': 'completed'}}})
        continue
    else:
        raise RuntimeError('unexpected method: ' + str(method))
    send({'id': request['id'], 'result': result})
