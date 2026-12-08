#!/usr/bin/env python3
"""Collect alternating baseline/candidate memory receipts and optional gates."""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
import subprocess
import sys
import time

HERE=Path(__file__).resolve().parent
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--baseline',type=Path,required=True,help='prebuilt native RBel')
p.add_argument('--candidate',type=Path,required=True,help='prebuilt native RBel')
p.add_argument('--document',type=Path,required=True,help='same frozen benchmark document')
p.add_argument('--cwd',type=Path,required=True,help='checkout for resolving document dependencies')
p.add_argument('--out',type=Path,required=True)
p.add_argument('--baseline-heap',type=Path)
p.add_argument('--candidate-heap',type=Path)
p.add_argument('--proposal-source',type=Path,help='common source containing merged Abracadabra graph')
p.add_argument('--proposal-turns',type=int,default=10)
p.add_argument('--max-proposal-median-pct',type=float)
p.add_argument('--rounds',type=int,default=3)
p.add_argument('--batches',type=int,default=50)
p.add_argument('--warmup',type=int,default=10)
p.add_argument('--timeout',type=int,default=3600,help='total seconds; checked between commands')
p.add_argument('--command-timeout',type=int,default=900)
p.add_argument('--max-peak-pct',type=float)
p.add_argument('--max-bounded-slope-bytes',type=float)
p.add_argument('--max-alloc-pct',type=float)
a=p.parse_args()
if a.rounds<2 or a.batches<3 or not 0<=a.warmup<a.batches-1 or min(a.timeout,a.command_timeout)<=0: p.error('invalid run bounds')
if bool(a.baseline_heap)!=bool(a.candidate_heap): p.error('provide both diagnostic binaries')
if a.max_proposal_median_pct is not None and not a.proposal_source: p.error('proposal limit requires --proposal-source')
if a.proposal_source and a.proposal_turns<4: p.error('proposal needs at least four turns')
if a.max_alloc_pct is not None and not a.baseline_heap: p.error('allocation gate requires both diagnostic binaries')
base,cand,doc,cwd=(x.resolve(strict=True) for x in (a.baseline,a.candidate,a.document,a.cwd))
out=a.out.resolve()
if out.exists(): p.error('output already exists')
out.mkdir(parents=True)
lock=open('/tmp/rbel-memory-benchmark.lock','a+')
try: fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
except BlockingIOError: raise SystemExit('another memory paired run is active')
start=time.monotonic()
summary={'status':'incomplete','samples':{},'comparisons':{},'started':time.time()}

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
inputs={'baseline':base,'candidate':cand,'document':doc}
if a.baseline_heap: inputs.update(baseline_heap=a.baseline_heap.resolve(strict=True),candidate_heap=a.candidate_heap.resolve(strict=True))
manifest={'platform':platform.platform(),'python':sys.version,'inputs':{k:{'path':str(v),'sha256':sha(v)} for k,v in inputs.items()},'fixture_sha256':sha(HERE/'session.rbel.md'),'code_sha256':{x.name:sha(x) for x in (HERE/'paired.py',HERE/'session.py',HERE/'document.py',HERE/'compare.py',HERE/'proposal.py',HERE/'fake-proposal-codex.py')},'rounds':a.rounds,'batches':a.batches,'warmup':a.warmup,'cwd':str(cwd),'proposal_source':str(a.proposal_source.resolve()) if a.proposal_source else None,'proposal_turns':a.proposal_turns if a.proposal_source else None}
(out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')

def command(argv, name):
    remaining=a.timeout-(time.monotonic()-start)
    if remaining<=0: raise TimeoutError('overall timeout')
    with (out/f'{name}.log').open('w') as log:
        proc=subprocess.Popen(argv,cwd=cwd,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
        try:
            status=proc.wait(timeout=min(remaining,a.command_timeout))
        except subprocess.TimeoutExpired:
            try: os.killpg(proc.pid,signal.SIGTERM)
            except ProcessLookupError: pass
            try: proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                try: os.killpg(proc.pid,signal.SIGKILL)
                except ProcessLookupError: pass
                proc.wait()
            raise TimeoutError(f'{name} timed out')
    if status: raise RuntimeError(f'{name} failed; see its log')

try:
    types=['bounded','retained','acyclic','cycle','document']+(['allocations'] if a.baseline_heap else [])+(['proposal'] if a.proposal_source else [])
    for kind in types:
        summary['samples'][kind]={'baseline':[],'candidate':[]}
        for i in range(a.rounds):
            order=('baseline','candidate') if i%2==0 else ('candidate','baseline')
            for arm in order:
                result=out/f'{kind}-{i:03d}-{arm}.json'
                if kind in ('bounded','retained','acyclic','cycle'):
                    cmd=[sys.executable,str(HERE/'session.py'),'--binary',str(inputs[arm]),'--mode',kind,'--batches',str(a.batches),'--warmup',str(a.warmup),'--timeout',str(a.command_timeout),'--out',str(result)]
                elif kind=='proposal':
                    cmd=[sys.executable,str(HERE/'proposal.py'),'--binary',str(inputs[arm]),'--source',str(a.proposal_source.resolve()),'--turns',str(a.proposal_turns),'--warmup','2','--timeout',str(a.command_timeout),'--out',str(result)]
                else:
                    binary=inputs[arm+'_heap'] if kind=='allocations' else inputs[arm]
                    cmd=[sys.executable,str(HERE/'document.py'),'--binary',str(binary),'--document',str(doc),'--cwd',str(cwd),'--out',str(result),'--timeout',str(a.command_timeout)]
                    if kind=='allocations': cmd.append('--heap-probe')
                command(cmd, f'{kind}-{i:03d}-{arm}')
                summary['samples'][kind][arm].append(str(result))
                (out/'result.json').write_text(json.dumps(summary,indent=2)+'\n')
        comparison=out/f'{kind}-comparison.json'
        cmd=[sys.executable,str(HERE/'compare.py'),'--out',str(comparison)]
        for b,c in zip(summary['samples'][kind]['baseline'],summary['samples'][kind]['candidate']): cmd.extend(['--baseline',b,'--candidate',c])
        if a.max_peak_pct is not None and kind not in ('allocations','proposal'): cmd.extend(['--max-peak-pct',str(a.max_peak_pct)])
        if a.max_bounded_slope_bytes is not None and kind=='bounded': cmd.extend(['--max-bounded-slope-bytes',str(a.max_bounded_slope_bytes)])
        if a.max_proposal_median_pct is not None and kind=='proposal': cmd.extend(['--max-proposal-median-pct',str(a.max_proposal_median_pct)])
        if a.max_alloc_pct is not None and kind=='allocations': cmd.extend(['--max-alloc-pct',str(a.max_alloc_pct)])
        # A guardrail violation is a valid result; compare.py exits 1 for it.
        try: command(cmd,kind+'-compare')
        except RuntimeError:
            if not comparison.exists(): raise
        summary['comparisons'][kind]=json.loads(comparison.read_text())
    for name,path in inputs.items():
        if sha(path)!=manifest['inputs'][name]['sha256']: raise RuntimeError(f'{name} changed during measurement')
    if sha(HERE/'session.rbel.md')!=manifest['fixture_sha256']: raise RuntimeError('session fixture changed')
    for name,digest in manifest['code_sha256'].items():
        if sha(HERE/name)!=digest: raise RuntimeError(f'{name} changed')
    summary['status']='complete'
    decisions=[x['decision'] for x in summary['comparisons'].values()]
    summary['decision']='fail' if 'fail' in decisions else ('partial_pass' if 'pass' in decisions and 'observe' in decisions else 'pass' if 'pass' in decisions else 'observe')
    summary['coverage_note']='Only explicitly supplied limits are gated; omitted limits and omitted workloads are not covered.'
except Exception as e:
    summary.update(status='failed',error=f'{type(e).__name__}: {e}')
finally:
    summary['elapsed_seconds']=time.monotonic()-start
    (out/'result.json').write_text(json.dumps(summary,indent=2)+'\n')
    fcntl.flock(lock,fcntl.LOCK_UN)
    print(json.dumps(summary,indent=2))
if summary['status']!='complete' or summary.get('decision')=='fail': sys.exit(1)
