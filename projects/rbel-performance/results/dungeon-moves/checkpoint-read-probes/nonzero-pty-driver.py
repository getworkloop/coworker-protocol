#!/usr/bin/env python3
"""Time the local Dungeon Crawler workflow through the real RBel REPL.

Run from any directory; optionally pass an output JSON path. Python 3 and Nix
are required on macOS or another Unix host with PTY support. No provider runs.
"""
import os, pty, select, subprocess, time, re, json, pathlib, fcntl, termios, struct, sys, tempfile
root=pathlib.Path.cwd()
output_path=pathlib.Path(sys.argv[1]) if len(sys.argv)>1 else pathlib.Path(tempfile.gettempdir())/"dungeon-repl-timing.json"
folder=root/'projects/cwp-launch/results'
master,slave=pty.openpty()
fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',40,120,0,0))
started=time.perf_counter()
p=subprocess.Popen([sys.argv[2]],stdin=slave,stdout=slave,stderr=slave,start_new_session=True,cwd=root)
os.close(slave)
prompt=re.compile(rb'\x1b\[Jrbel (?:example|code|md)> $')
ansi=re.compile(r'\x1b\[[0-9;?<>]*[A-Za-z]')
records=[]
shutdown="normal exit"
completed=False
def collect(label,began,command=None):
    data=b''
    checkpoint=time.perf_counter()
    while time.perf_counter()-began<600:
        ready,_,_=select.select([master],[],[],5)
        if ready:
            try: part=os.read(master,65536)
            except OSError: part=b''
            if not part: raise RuntimeError('REPL exited: '+data.decode(errors='replace')[-2000:])
            data+=part
            if prompt.search(data):
                elapsed=time.perf_counter()-began
                output=ansi.sub('',data.decode(errors='replace')).replace('\r','')
                records.append(dict(phase=label,elapsed_seconds=round(elapsed,3),submission=command,output=output))
                print(label,round(elapsed,3),'seconds',flush=True)
                if re.search(r'^err> ',output,re.M):
                    raise RuntimeError('REPL evaluation failed in '+label)
                return
        if time.perf_counter()-checkpoint>20:
            print(label,'still running',round(time.perf_counter()-began,1),'seconds',flush=True)
            checkpoint=time.perf_counter()
    raise TimeoutError(label)
def submit(label,command):
    began=time.perf_counter()
    os.write(master,b'\x1b[200~'+command.encode()+b'\x1b[201~\r')
    collect(label,began,command)
try:
    collect('startup',started)
    submit('load_prepared_adventure','```\n```rbel code\n(load "areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")\n```\n```rbel example\n(std/field dungeon-crawler/last-reply \'text)\n')
    evidence=(folder/'dungeon-dogfood-2026-12-03.rbel.md').read_text()
    helper=evidence.split('```rbel code\n(def dungeon-play/move',1)[1].split('```',1)[0]
    submit('examine_bell','```\n```rbel code\n(def dungeon-play/move'+helper+'```\n```rbel example\n(std/field dungeon-play/bell \'text)\n')
    submit('leave_crypt','''```
```rbel code
(set dungeon-play/exit
  (dungeon-play/move "dogfood-exit" "I turn around and climb back out of the crypt into daylight."))
```
```rbel example
(std/field dungeon-play/exit 'text)
(std/field (dungeon-crawler/read dungeon-crawler/you
  (std/field dungeon-play/exit 'reply_to_message_ref) '(you-read-grant)) 'text)
(std/field dungeon-play/exit 'author_ref)
(len (std/field (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant)) 'message_refs))
''')
    if not all(value in records[-1]['output'] for value in ['=> gm', '=> 8']):
        raise RuntimeError('Expected gm reply and eight conversation messages')
    submit('diagnostic_nonzero_checkpoint','```\n```rbel code\n(set probe/nz-state (cwr/demo-state dungeon-crawler/graph)\n     probe/nz-record (get dungeon-crawler/door-message (cadr probe/nz-state))\n     probe/nz-version (cadr probe/nz-record)\n     probe/nz-checkpoint (car probe/nz-state)\n     probe/nz-latest (car (cwr/demo-state dungeon-crawler/graph))\n     probe/nz-zero (lit num (+ nil (t)) (+ nil (t))))\n```\n```rbel example\n(list probe/nz-version probe/nz-checkpoint probe/nz-latest)\n(and (< probe/nz-zero probe/nz-version)\n     (< probe/nz-version probe/nz-checkpoint)\n     (= probe/nz-checkpoint probe/nz-latest)) => t\n')
    if '✓' not in records[-1]['output']: raise RuntimeError('Missing independently checked nonzero predicate result')
    completed=True
    os.write(master,b'\x04')
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        shutdown="PTY EOF did not exit within 10 seconds; terminated after measurements"

finally:
    result=dict(head='2eaf829',runtime_revision='2eaf829',diagnostic_extension=True,clock='time.perf_counter',provider_calls=0,completed=completed,shutdown=shutdown,phases=records)
    output_path.write_text(json.dumps(result,indent=2)+'\n')
    print('Saved',output_path,flush=True)
    # Release the PTY before waiting for a child blocked on terminal I/O.
    os.close(master)
    if p.poll() is None:
        p.terminate()
        try: p.wait(timeout=5)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait(timeout=5)
