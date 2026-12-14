#!/usr/bin/env python3
"""Time the local Dungeon Crawler workflow through the real RBel REPL.

Run from any directory; optionally pass an output JSON path. Python 3 and Nix
are required on macOS or another Unix host with PTY support. No provider runs.
"""
import argparse
import os, pty, select, subprocess, time, re, json, pathlib, fcntl, termios, struct, tempfile
root=pathlib.Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=pathlib.Path, nargs="?",
                    default=pathlib.Path(tempfile.gettempdir())/"dungeon-repl-timing.json")
parser.add_argument("--prebuilt", type=pathlib.Path, help="Use the suite's optimized native executable")
args = parser.parse_args()
output_path = args.output
command = ['nix','develop','-c','./coworkers/bin/rbel']
if args.prebuilt:
    command.extend(["--benchmark-prebuilt", str(args.prebuilt.resolve(strict=True))])
folder=root/'projects/cwp-launch/results'
master,slave=pty.openpty()
fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',40,120,0,0))
started=time.perf_counter()
p=subprocess.Popen(command,stdin=slave,stdout=slave,stderr=slave,start_new_session=True,cwd=root)
os.close(slave)
prompt=re.compile(rb'\x1b\[(?:J|2K)rbel (?:example|code|md)> $')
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
    submit('load_prepared_adventure','```\n```rbel code\n(load "areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")\n```\n```rbel example\n(record/get dungeon-crawler/last-reply \'text)\n')
    evidence=(folder/'dungeon-dogfood-2026-12-03.rbel.md').read_text()
    helper=evidence.split('```rbel code\n(def dungeon-play/move',1)[1].split('```',1)[0]
    submit('examine_bell','```\n```rbel code\n(def dungeon-play/move'+helper+'```\n```rbel example\n(record/get dungeon-play/bell \'text)\n')
    submit('leave_crypt','''```
```rbel code
(set dungeon-play/exit
  (dungeon-play/move "dogfood-exit" "I turn around and climb back out of the crypt into daylight."))
```
```rbel example
(record/get dungeon-play/exit 'text)
(record/get (dungeon-crawler/read dungeon-crawler/you
  (record/get dungeon-play/exit 'reply_to_message_ref) '(you-read-grant)) 'text)
(record/get dungeon-play/exit 'author_ref)
(len (record/get (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant)) 'message_refs))
''')
    if not all(value in records[-1]['output'] for value in ['=> gm', '=> 8']):
        raise RuntimeError('Expected gm reply and eight conversation messages')
    completed=True
    os.write(master,b'\x04')
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        shutdown="PTY EOF did not exit within 10 seconds; terminated after measurements"

finally:
    result=dict(head=subprocess.check_output(['git','rev-parse','HEAD'],text=True,cwd=root).strip(),dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=root)),clock='time.perf_counter',provider_calls=0,completed=completed,shutdown=shutdown,phases=records)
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
