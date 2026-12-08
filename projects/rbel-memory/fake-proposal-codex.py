#!/usr/bin/env python3
"""Local app-server responding to repeated synthetic proposal turns."""
import hashlib
import json
import os
import sys

turns=0

def send(data):
    print(json.dumps(data),flush=True)

for line in sys.stdin:
    request=json.loads(line)
    method=request.get('method')
    params=request.get('params',{})
    if method=='initialized': continue
    if method=='initialize': result={}
    elif method=='model/list': result={'data':[{'isDefault':True,'model':'fake'}]}
    elif method=='thread/start':
        if turns: raise RuntimeError('unexpected new thread')
        result={'thread':{'id':'memory-thread'}}
    elif method=='turn/start':
        turns+=1
        if params['threadId']!='memory-thread': raise RuntimeError('unexpected thread')
        prompt=params['input'][0]['text']
        if f'memory proposal marker {turns:06d}' not in prompt or 'memory proposal marker 000001' not in prompt:
            raise RuntimeError('missing current or first input')
        with open(os.environ['RBEL_MEMORY_PROMPT_LOG'], 'a') as log:
            log.write(hashlib.sha256(prompt.encode()).hexdigest()+'\n')
        turn=f'memory-turn-{turns}'
        reply=[{'title':'Inspect memory','category':'investigation','timestamp':'00:00:01',
                'speaker':'me','quote':'memory proposal marker','detail':'Inspect memory', 'confidence':1.0}]
        send({'id':request['id'],'result':{'turn':{'id':turn}}})
        send({'method':'item/completed','params':{'threadId':'memory-thread','turnId':turn,'item':{'type':'agentMessage','text':json.dumps(reply)}}})
        send({'method':'turn/completed','params':{'threadId':'memory-thread','turn':{'id':turn,'status':'completed'}}})
        continue
    else: raise RuntimeError(f'unexpected request {method!r}')
    send({'id':request['id'],'result':result})
