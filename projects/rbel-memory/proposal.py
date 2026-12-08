#!/usr/bin/env python3
"""Sample an RBel proposal graph's resident memory over repeated fake model turns."""
import argparse
import json
import os
from pathlib import Path
import platform
import signal
import statistics
import subprocess
import sys
import tempfile
import time
from session import digest, receive, resident

def interrupted(signum, frame):
    raise RuntimeError('proposal measurement interrupted')
signal.signal(signal.SIGTERM, interrupted)

HERE=Path(__file__).resolve().parent

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary',type=Path,required=True)
    p.add_argument('--source',type=Path,required=True,help='source tree matching the binary with merged Abracadabra graph')
    p.add_argument('--turns',type=int,default=10)
    p.add_argument('--warmup',type=int,default=2)
    p.add_argument('--timeout',type=float,default=180)
    p.add_argument('--out',type=Path,required=True)
    a=p.parse_args()
    if a.turns<3 or not 0<=a.warmup<a.turns-1: p.error('need at least three turns and two measured points')
    binary,source=a.binary.resolve(strict=True),a.source.resolve(strict=True)
    worker=source/'coworkers/abracadabra/worker.rbel.md'
    graph=source/'coworkers/abracadabra/abracadabra-graph.rbel.md'
    if not graph.is_file(): graph=source/'coworkers/abracadabra/proposal.rbel.md'
    if not worker.is_file() or not graph.is_file(): p.error('source lacks merged Abracadabra worker and graph')
    output=a.out.resolve()
    if output.exists() or output.with_suffix('.stderr.txt').exists(): p.error('output already exists')
    output.parent.mkdir(parents=True,exist_ok=True)
    prompt_log=output.with_suffix('.prompts.txt')
    if prompt_log.exists(): p.error('prompt log already exists')
    env=dict(os.environ,RBEL_CODEX=str(HERE/'fake-proposal-codex.py'),RBEL_MEMORY_PROMPT_LOG=str(prompt_log))
    rows=[]
    with tempfile.TemporaryFile() as errors:
        proc=subprocess.Popen([str(binary),str(worker)],cwd=source,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=errors,start_new_session=True,bufsize=0)
        try:
            proc.stdin.write(b'/tmp/rbel-memory-conversation\noff\n'); proc.stdin.flush()
            receive(proc.stdout,b'CWR_READY\n',a.timeout)
            for i in range(a.turns):
                proc.stdin.write(f'memory proposal marker {i+1:06d}\n'.encode()); proc.stdin.flush()
                receive(proc.stdout,b'CWR_BEGIN\n',a.timeout)
                line=bytearray()
                # Reply is deterministic one-line JSON, followed by CWR_END.
                while not line.endswith(b'\n'):
                    import select
                    if not select.select([proc.stdout],[],[],a.timeout)[0]: raise TimeoutError('proposal reply')
                    ch=os.read(proc.stdout.fileno(),1)
                    if not ch: raise RuntimeError('worker ended during proposal')
                    line.extend(ch)
                    if len(line)>65536: raise RuntimeError('proposal reply too long')
                result=json.loads(line)
                if len(result)!=1 or result[0].get('category')!='investigation' or result[0].get('title')!='Inspect memory': raise RuntimeError('unexpected proposal')
                receive(proc.stdout,b'CWR_END\n',a.timeout)
                rows.append({'turn':i+1,'rss_bytes':resident(proc.pid),'warmup':i<a.warmup})
        finally:
            if proc.poll() is None:
                try: os.killpg(proc.pid,signal.SIGTERM)
                except ProcessLookupError: pass
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    try: os.killpg(proc.pid,signal.SIGKILL)
                    except ProcessLookupError: pass
                    proc.wait()
            errors.seek(0); output.with_suffix('.stderr.txt').write_bytes(errors.read())
    prompt_hashes=prompt_log.read_text().splitlines()
    if len(prompt_hashes)!=a.turns: raise RuntimeError('missing fake-server prompt hashes')
    points=[x['rss_bytes'] for x in rows[a.warmup:]]
    slopes=[(points[j]-points[i])/(j-i) for i in range(len(points)) for j in range(i+1,len(points))]
    data={'kind':'rbel-memory-proposal-v1','binary':str(binary),'binary_sha256':digest(binary),
          'graph_sha256':digest(graph),'worker_sha256':digest(worker),'fake_sha256':digest(HERE/'fake-proposal-codex.py'),'prompt_sha256':digest(prompt_log),
          'platform':platform.platform(),'turns':a.turns,'warmup':a.warmup,
          'rss_source':'ps rss (KiB) of RBel worker only at completed turn boundaries',
          'median_rss_bytes':statistics.median(points),'final_rss_bytes':points[-1],
          'median_slope_bytes_per_turn':statistics.median(slopes),'samples':rows}
    output.write_text(json.dumps(data,indent=2)+'\n')
    print(json.dumps({k:v for k,v in data.items() if k!='samples'},indent=2))

if __name__=='__main__': main()
