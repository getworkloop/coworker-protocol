#!/usr/bin/env python3
"""Check observation delivery using a local app-server fixture."""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
FAKE = '''#!/usr/bin/env python3
import json, os, sys
count = 0
ids = set()
for line in sys.stdin:
    m = json.loads(line)
    method = m.get('method')
    params = m.get('params', {})
    if method == 'initialized': continue
    if method == 'initialize': result = {}
    elif method == 'model/list': result = {'data': [{'isDefault': True, 'model': 'fixture'}]}
    elif method == 'thread/start': result = {'thread': {'id': 'one-thread'}}
    elif method == 'thread/inject_items':
        if os.environ.get('RBEL_TEST_INJECT_FAIL'):
            print(json.dumps({'id': m['id'], 'error': {'code': -1, 'message': 'injection refused'}}), flush=True)
            continue
        assert params['threadId'] == 'one-thread'
        call, output = params['items']
        assert call['type'] == 'custom_tool_call' and output['type'] == 'custom_tool_call_output'
        assert call['call_id'] == output['call_id'] and call['call_id'] not in ids
        ids.add(call['call_id'])
        assert output['output'][0]['text'] == ['first observation', 'second observation'][count]
        result = {}
    elif method == 'turn/start':
        assert params['threadId'] == 'one-thread' and params['input'] == []
        assert len(ids) == count + 1
        count += 1
        turn = 'turn-' + str(count)
        print(json.dumps({'id': m['id'], 'result': {'turn': {'id': turn}}}), flush=True)
        print(json.dumps({'method': 'item/completed', 'params': {'threadId': 'one-thread', 'turnId': turn, 'item': {'type': 'agentMessage', 'text': 'reply-' + str(count)}}}), flush=True)
        print(json.dumps({'method': 'turn/completed', 'params': {'threadId': 'one-thread', 'turn': {'id': turn, 'status': 'completed'}}}), flush=True)
        continue
    else: raise AssertionError(method)
    print(json.dumps({'id': m['id'], 'result': result}), flush=True)
'''

with tempfile.TemporaryDirectory(prefix='.observation-', dir=ROOT / 'areas/cwr/adapters') as directory:
    directory = Path(directory)
    fake = directory / 'codex'
    fake.write_text(FAKE)
    fake.chmod(0o755)
    document = directory / 'check.rbel.md'
    document.write_text('''```rbel code=check
(load "%s")
(load "%s")
(load "%s")
(def observation-test/quiet (text) nil)
(if (no (= (cwr/recent-message-refs '(a b c d e) 'e 4) '(b c d e))) (err 'wrong-recent-messages))
(if (safe (cwr/recent-message-refs '(a b) 'missing 4)) (err 'missing-source-accepted))
(let graph (cwr/initialize-graph
  '((runtime_ref test-runtime) (bindings ((gm codex)))
    (grants ((read gm (read-resource))))
    (resources ((conversation ((message_refs (a b c d e))) (gm))
                (a ((text "one")) (gm)) (b ((text "two")) (gm))
                (c ((text "three")) (gm)) (d ((text "four")) (gm))
                (e ((text "five")) (gm)) (invocation ((action respond)) (gm))))))
  (let session (cwr/open-session 'test-runtime graph 'gm 'codex)
    (let observation (cwr/conversation-observation session 'invocation 'e 'conversation '(read))
      (if (or (no (std/field observation 'earlier_messages_available))
              (no (= 4 (len (std/field observation 'messages)))))
          (err 'incorrect-observation)))
    (let page (cwr/browse-shared-messages session 'conversation 1 '(read))
      (if (no (= 'a (std/field (car (std/field page 'messages)) 'message_ref)))
          (err 'earlier-message-missing)))
    (if (safe (cwr/browse-shared-messages session 'conversation 1 nil))
        (err 'ungranted-history-read))))
(let one (list 'same)
  (let two (list 'same)
    (if (or (no (= (cwr/observation-graph-id one) (cwr/observation-graph-id one)))
            (= (cwr/observation-graph-id one) (cwr/observation-graph-id two)))
        (err 'graph-isolation-failed))))
(if (no (= "reply-1" (codex/turn "same" "first observation" nil nil nil observation-test/quiet "work" nil t))) (err 'first-reply))
(if (no (= "reply-2" (codex/turn "same" "second observation" nil nil nil observation-test/quiet "work" nil t))) (err 'second-reply))
(codex/shutdown)
```\n''' % tuple(os.path.relpath((ROOT / path).resolve(), directory.resolve()) for path in (
        'areas/cwr/adapters/codex.rbel.md', 'areas/cwr/adapters/model-observation.rbel.md',
        'areas/cwr/runtime.rbel.md')))
    env = dict(os.environ, RBEL_CODEX=str(fake))
    subprocess.run([str(ROOT / 'coworkers/bin/rbel'), str(document)], cwd=ROOT, env=env, check=True)
    document.write_text('''```rbel code=check
(load "%s")
(def observation-test/quiet (text) nil)
(if (safe (codex/turn "same" "first observation" nil nil nil observation-test/quiet "work" nil t))
    (err 'refused-injection-accepted))
(if codex/server (err 'server-not-closed))
```\n''' % os.path.relpath((ROOT / 'areas/cwr/adapters/codex.rbel.md').resolve(), directory.resolve()))
    env['RBEL_TEST_INJECT_FAIL'] = '1'
    subprocess.run([str(ROOT / 'coworkers/bin/rbel'), str(document)], cwd=ROOT, env=env, check=True)
print('Codex observations use one thread and distinct matched tool exchanges')
