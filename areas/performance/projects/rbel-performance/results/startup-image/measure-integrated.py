"""Sample the optimized executable built with timers.patch applied."""

import errno
import os
from pathlib import Path
import pty
import re
import select
import statistics
import subprocess
import sys
import time

binary = Path(sys.argv[1]).resolve()
fixture = Path.cwd()
env = os.environ.copy()

def cli(command, args, stdin=None):
    start = time.monotonic()
    result = subprocess.run([command,*args], env=env, cwd=fixture,
        input=stdin, capture_output=True, timeout=60)
    return time.monotonic()-start, (result.returncode,result.stdout,result.stderr)

def repl(command, submit=False):
    start = time.monotonic()
    pid, terminal = pty.fork()
    if pid == 0:
        os.chdir(fixture)
        os.execve(command,[str(command)],env)
    deadline = start + 40
    transcript = bytearray()
    prompt = None
    exited = False
    while (left := deadline-time.monotonic())>0 and select.select([terminal],[],[],left)[0]:
        try:
            chunk = os.read(terminal,8192)
        except OSError as error:
            if error.errno == errno.EIO:
                break
            raise
        if not chunk:
            break
        transcript.extend(chunk)
        if prompt is None and b'\x1b[Jrbel example> ' in transcript:
            prompt = time.monotonic()-start
            os.write(terminal,b"\x1b[200~'ready => ready\x1b[201~\r" if submit else b'\x04')
        if submit and not exited and '✓'.encode() in transcript:
            os.write(terminal,b'\x04')
            exited = True
    os.close(terminal)
    assert os.waitpid(pid,0)[1] == 0 and prompt is not None,transcript
    assert not submit or exited,transcript
    return prompt, bytes(transcript)

names=('eval','repl')
records={name:[] for name in names}
for run in range(15):
    for name in names if run%2==0 else reversed(names):
        if name=='eval':
            wall,(code,out,diagnostic)=cli(binary,['--eval','(id (quote ready) (quote ready))'])
            assert (code,out)==(0,b't\n'),(code,out,diagnostic)
        else:
            wall,diagnostic=repl(binary)
        phases={label.decode():int(value)/1000 for label,value in re.findall(rb'PERF ([a-z_]+) (\d+)',diagnostic)}
        assert len(phases)==3,(name,diagnostic)
        total=sum(phases.values())
        records[name].append((total,wall*1000))
        print(name,run+1,phases,'compute',round(total,3),'wall',round(wall*1000,3),flush=True)
for name,results in records.items():
    times=[r[0] for r in results]
    print(name, 'compute median', statistics.median(times), 'range', min(times),max(times), 'over 10 ms',sum(t>=10 for t in times))
