"""Use the repository's official Nix and launcher PTY startup interval.

Only measure startup. Closing
the PTY after recording first prompt avoids replaying the already-checked moves.
"""
from pathlib import Path
import fcntl
import json
import os
import pty
import re
import select
import statistics
import sys
import struct
import subprocess
import termios
import time

if len(sys.argv) != 4:
    raise SystemExit('usage: startup.py BASELINE_ROOT CANDIDATE_ROOT OUTPUT_DIR')
g = Path(sys.argv[3]).resolve()
g.mkdir(parents=True, exist_ok=True)
paths = {'baseline':Path(sys.argv[1]).resolve(), 'candidate':Path(sys.argv[2]).resolve()}
env = dict(os.environ)
env.pop('RBEL_AOT_DISABLE', None)
env['XDG_CACHE_HOME'] = str(g / 'cache')
prompt = re.compile(rb'\x1b\[Jrbel (?:example|code|md)> $')
results = []
def sample(arm, index):
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 40, 120, 0, 0))
    output = b''
    start = time.perf_counter()
    child = subprocess.Popen(['nix', 'develop', '-c', './coworkers/bin/rbel'], cwd=paths[arm],
        stdin=slave,stdout=slave,stderr=slave,start_new_session=True,env=env)
    os.close(slave)
    try:
        while time.perf_counter()-start < 180:
            if not select.select([master], [], [], 3)[0]:
                continue
            try:
                part = os.read(master, 65536)
            except OSError:
                part = b''
            if not part:
                raise RuntimeError(f'{arm} exited before prompt: {output[-1500:]!r}')
            output += part
            if prompt.search(output):
                elapsed = time.perf_counter()-start
                if index and b'Building interpreter' in output:
                    raise RuntimeError('launcher cache unexpectedly missed in measured run')
                return elapsed
        raise TimeoutError(f'{arm} timed out before REPL prompt')
    finally:
        (g/f'startup-{index}-{arm}.pty').write_bytes(output)
        try:
            if child.poll() is None:
                try:
                    os.write(master, b'\x04')
                except OSError:
                    pass
                try:
                    child.wait(timeout=1)
                except subprocess.TimeoutExpired:
                    pass
        finally:
            os.close(master)
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=5)
        with (g/'startup-cleanup.jsonl').open('a') as stream:
            stream.write(json.dumps(dict(index=index,arm=arm,pid=child.pid,returncode=child.returncode))+'\n')

if __name__ == '__main__':
    for index in range(6):
        arms=list(paths) if index % 2==0 else list(reversed(paths))
        result={'index':index, 'excluded_prime':index==0,'order':arms}
        for arm in arms:
            result[arm]=sample(arm,index)
        results.append(result)
        (g/'startup-samples.json').write_text(json.dumps(results,indent=2)+'\n')
        print(result,flush=True)
    summary={}
    for arm in paths:
        scores=[r[arm] for r in results[1:]]
        summary[arm]={'median_s':statistics.median(scores),'range_s':[min(scores),max(scores)],'meets_1s_target':statistics.median(scores)<=1}
    (g/'startup-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(summary)
