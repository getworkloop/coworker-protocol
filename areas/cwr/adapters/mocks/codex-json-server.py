#!/usr/bin/env python3
"""Small JSONL fixture for the Codex app-server adapter check."""
import json
import sys


def emit(message):
    print(json.dumps(message, separators=(',', ':')), flush=True)


for line in sys.stdin:
    request = json.loads(line)
    method = request['method']
    print('fixture received ' + method, file=sys.stderr, flush=True)
    if method == 'initialize':
        assert request['params']['clientInfo']['name'] == 'rbel'
        emit({'id': request['id'], 'result': {'ready': True}})
    elif method == 'initialized':
        continue
    elif method == 'thread/start':
        assert request['params'] == {}
        emit({'id': request['id'], 'result': {'thread': {'id': 'fixture-thread'}}})
    elif method == 'turn/start':
        params = request['params']
        assert params['threadId'] == 'fixture-thread'
        assert params['input'] == [{'type': 'text', 'text': 'instructions\nprompt', 'text_elements': []}]
        emit({'method': 'item/completed', 'params': {'threadId': 'fixture-thread', 'turnId': 'fixture-turn', 'item': {'type': 'agentMessage', 'text': 'Fixture response'}}})
        emit({'method': 'turn/completed', 'params': {'threadId': 'fixture-thread', 'turn': {'id': 'fixture-turn', 'status': 'completed'}}})
        emit({'id': request['id'], 'result': {'turn': {'id': 'fixture-turn'}}})
    else:
        raise AssertionError(method)
