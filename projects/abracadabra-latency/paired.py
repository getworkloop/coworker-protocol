#!/usr/bin/env python3
"""Bounded serial AB/BA proposal benchmark; never modifies either checkout."""
import argparse, fcntl, hashlib, json, math, os, platform, shutil, signal, statistics, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
p = argparse.ArgumentParser(description=__doc__)
for name in ('baseline','candidate','repro','callrec','output'):
    p.add_argument('--'+name, type=Path, required=True)
p.add_argument('--candidate-overlay', type=Path, help='explicit candidate Abracadabra source directory')
p.add_argument('--pairs', type=int, default=5)
p.add_argument('--min-improvement', type=float, default=2.0)
p.add_argument('--max-regression', type=float, default=10.0)
p.add_argument('--check', action='append', required=True, help='required correctness command run in each staged checkout')
p.add_argument('--timeout', type=int, default=3600, help='overall seconds; partial results retained')
p.add_argument('--sample-timeout', type=int, default=450)
a=p.parse_args()
if a.pairs<3 or a.timeout<1 or a.sample_timeout<1 or not 0<=a.min_improvement<100 or not 0<=a.max_regression<100:
    p.error('require at least three pairs, positive timeouts and thresholds in [0,100)')
base,cand,repro,callrec,out=(getattr(a,x).resolve() for x in ('baseline','candidate','repro','callrec','output'))
if any(out == x or x in out.parents for x in (base,cand,repro)):
    p.error('output must be outside both checkouts and the repro')
if not callrec.is_file(): p.error('missing Callrec executable')
module=repro/'dan-callrec-bundle/modules/computer-audio-recording'
if not (module/'src/callrec/main.py').is_file(): p.error('missing Callrec source')
if 'ABRACADABRA_CWR_ROOT' not in (module/'src/callrec/main.py').read_text() or 'ABRACADABRA_TRACE' not in (module/'src/callrec/propose.py').read_text():
    p.error('Callrec source is missing the repro integration or tracing patch')
# An editable virtualenv must really import the repro source, not an unrelated copy.
shebang=callrec.open('rb').readline().decode().strip()
if not shebang.startswith('#!'): p.error('Callrec executable must have a Python shebang')
python=Path(shebang[2:])
try:
    imported=Path(subprocess.check_output([str(python),'-c','import callrec; print(callrec.__file__)'],text=True).strip()).resolve()
except Exception as e: p.error(f'cannot inspect Callrec: {e}')
if module.resolve() not in imported.parents: p.error(f'Callrec imports {imported}, not the repro source')
def installed_packages():
    script = "import importlib.metadata as m, json; print(json.dumps(sorted((d.metadata.get('Name',''), d.version) for d in m.distributions())))"
    return json.loads(subprocess.check_output([str(python), '-c', script], text=True))
out.mkdir(parents=True,exist_ok=False)
lock=open('/tmp/abracadabra-proposal-benchmark.lock','a+')
try: fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
except BlockingIOError: raise SystemExit('another paired proposal benchmark holds the machine lock')
start=time.monotonic()
def remaining():
    value=a.timeout-(time.monotonic()-start)
    if value<=0: raise TimeoutError('overall experiment timeout reached')
    return value

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def treehash(path):
    h=hashlib.sha256()
    for f in sorted(path.rglob('*')):
        if any(part in ('.git','.direnv','target','results','__pycache__','.venv') for part in f.relative_to(path).parts): continue
        if f.is_symlink(): h.update((str(f.relative_to(path))+' -> '+os.readlink(f)).encode())
        elif f.is_file():
            h.update(str(f.relative_to(path)).encode()+b'\0'+bytes.fromhex(sha(f)))
    return h.hexdigest()
def git(repo,*args): return subprocess.check_output(['git','-C',str(repo),*args],text=True).strip()
def command(argv, cwd, log, timeout):
    with log.open('w') as stream:
        proc=subprocess.Popen(argv,cwd=cwd,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True)
        try:
            code=proc.wait(timeout=min(timeout,remaining()))
        except (subprocess.TimeoutExpired, TimeoutError, KeyboardInterrupt):
            try: os.killpg(proc.pid,signal.SIGTERM)
            except ProcessLookupError: pass
            try: proc.wait(timeout=15)
            except subprocess.TimeoutExpired:
                try: os.killpg(proc.pid,signal.SIGKILL)
                except ProcessLookupError: pass
                proc.wait()
            raise TimeoutError(f'command timed out; see {log}')
    if code: raise RuntimeError(f'command failed ({code}); see {log}')

candidate_overlay = a.candidate_overlay.resolve() if a.candidate_overlay else cand/'coworkers/abracadabra'
if not any((candidate_overlay/name).is_file() for name in ('proposal.rbel.md', 'abracadabra-graph.rbel.md')): p.error('candidate overlay is incomplete')

def stage(label, source):
    dest=out/'stage'/label
    def ignore(path,names): return {x for x in names if x in ('.git','.direnv','target','results','__pycache__')}
    shutil.copytree(source,dest,ignore=ignore,symlinks=True)
    overlay = candidate_overlay if label == 'candidate' else source/'coworkers/abracadabra'
    if label == 'candidate' and a.candidate_overlay:
        shutil.rmtree(dest/'coworkers/abracadabra')
        shutil.copytree(overlay,dest/'coworkers/abracadabra',ignore=ignore)
    bridge=(repro/'coworker-protocol/coworkers/abracadabra/callrec_cwr.py').read_text()
    bridge=bridge.replace('callrec-worker.rbel.md', 'worker.rbel.md')
    replacement = '''            # Benchmark-only host translation from CWR categories to Callrec.
            categories = {"investigation": "lookup", "interface": "ui_morph", "code": "code_edit", "operations": "ops_action"}
            items = json.loads(raw)
            for item in items:
                if isinstance(item, dict):
                    category = str(item.get("category", "")).strip().lower()
                    if category in categories:
                        item["category"] = categories[category]
            return json.dumps(items)
'''
    if '            return raw\n' not in bridge: raise RuntimeError('unexpected Callrec bridge')
    bridge=bridge.replace('            return raw\n',replacement)
    (dest/'coworkers/abracadabra/callrec_cwr.py').write_text(bridge)
    (dest/'coworkers/bin/rbel').chmod(0o755)
    (dest/'coworkers/rbel-bootstrap/build.sh').chmod(0o755)
    return dest

def sample(label, number, stage_path, source):
    dst=out/label/number
    command([sys.executable,str(HERE/'benchmark.py'),'--repo',str(source),'--repro',str(repro),'--callrec',str(callrec),'--stage-dir',str(stage_path),'--output',str(dst),'--warmup','0','--samples','1'], stage_path, out/f'{label}-{number}.log', a.sample_timeout)
    measurement=json.loads((dst/'run-000/measurement.json').read_text())
    data=measurement['batches']
    startup=measurement['worker_ready_ms']
    requests=[json.loads(x) for x in (dst/'run-000/requests.jsonl').read_text().splitlines()]
    actions=json.loads((dst/'run-000/actions.json').read_text())
    for item in actions:
        for key in ('id','proposed_at','updated_at','acted_at','dispatched_at','dismissed_at'):
            item.pop(key,None)
    return {'batches':data,'worker_ready_ms':startup,'requests':requests,'actions':actions,'path':str(dst)}

def metric(v,index,key): return v['batches'][index][key]
def pct(b,c): return (b-c)*100/b
summary={'status':'incomplete','started':time.time(),'pairs':[]}
try:
    manifest={'platform':platform.platform(),'python':sys.version,'rustc':subprocess.check_output(['rustc','-vV'],text=True), 'callrec':str(callrec),'callrec_executable_sha256':sha(callrec),'callrec_packages':installed_packages(),'rustc_path':shutil.which('rustc'),'rustflags':os.environ.get('RUSTFLAGS'),'callrec_source_sha256':treehash(module/'src'), 'callrec_lock_sha256':sha(module/'uv.lock'), 'fake_sha256':sha(HERE/'fake_codex.py'), 'harness_sha256':{f.name:sha(f) for f in (HERE/'benchmark.py',HERE/'paired.py')},'repro':str(repro),'bridge_sha256':sha(repro/'coworker-protocol/coworkers/abracadabra/callrec_cwr.py'),'overlay_sha256':treehash(base/'coworkers/abracadabra'),'candidate_overlay_sha256':treehash(candidate_overlay),'input_sha256':treehash(repro/'inputs'),'checks':a.check,'configuration':{'pairs':a.pairs,'min_improvement':a.min_improvement,'max_regression':a.max_regression,'timeout':a.timeout},'arms':{}}
    for label,source in (('baseline',base),('candidate',cand)):
        manifest['arms'][label]={'repo':str(source),'revision':git(source,'rev-parse','HEAD'),'status':git(source,'status','--porcelain'),'source_sha256':treehash(source),'diff':git(source,'diff','--binary','HEAD')}
    (out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    stages={label:stage(label,source) for label,source in (('baseline',base),('candidate',cand))}
    staged_hashes={label:treehash(path) for label,path in stages.items()}
    for label in ('baseline','candidate'):
        for i,check in enumerate(a.check):
            command(['/bin/sh','-c',check],stages[label],out/f'{label}-check-{i}.log',a.sample_timeout)
        if treehash(stages[label])!=staged_hashes[label]: raise RuntimeError(f'{label} correctness check changed staged source')
    # Warm builds and page caches with the exact later paths. The warm-up is not scored.
    for label,source in (('baseline',base),('candidate',cand)):
        sample(label,'warmup',stages[label],source)
    reference=None
    for i in range(a.pairs):
        order=('baseline','candidate') if i%2==0 else ('candidate','baseline')
        pair={'index':i,'order':order}
        for label in order:
            result=sample(label,f'pair-{i:03d}',stages[label],base if label=='baseline' else cand)
            signature={'requests':result['requests'],'actions':result['actions']}
            if reference is None: reference=signature
            if signature!=reference: raise RuntimeError(f'{label} pair {i} prompt or action parity failed')
            pair[label]={'batches':result['batches'],'worker_ready_ms':result['worker_ready_ms'],'path':result['path']}
        summary['pairs'].append(pair)
        (out/'result.json').write_text(json.dumps(summary,indent=2)+'\n')
    for label,source in (('baseline',base),('candidate',cand)):
        if treehash(stages[label])!=staged_hashes[label] or treehash(source)!=manifest['arms'][label]['source_sha256']:
            raise RuntimeError(f'{label} source changed during comparison')
    if sha(repro/'coworker-protocol/coworkers/abracadabra/callrec_cwr.py')!=manifest['bridge_sha256'] or installed_packages()!=manifest['callrec_packages'] or sha(callrec)!=manifest['callrec_executable_sha256'] or sha(module/'uv.lock')!=manifest['callrec_lock_sha256'] or treehash(module/'src')!=manifest['callrec_source_sha256'] or treehash(repro/'inputs')!=manifest['input_sha256'] or treehash(base/'coworkers/abracadabra')!=manifest['overlay_sha256'] or treehash(candidate_overlay)!=manifest['candidate_overlay_sha256']:
        raise RuntimeError('fixture changed during comparison')
    first=[]; second=[]; gains=[]; startup=[]
    for pair in summary['pairs']:
        b,c=pair['baseline'],pair['candidate']
        startup.append(pct(b['worker_ready_ms'],c['worker_ready_ms']))
        gains.append(pct(metric(b,1,'batch_to_saved_ms'),metric(c,1,'batch_to_saved_ms')))
        first.append(pct(metric(b,0,'outside_adapter_ms_approx'),metric(c,0,'outside_adapter_ms_approx')))
        second.append(pct(metric(b,1,'outside_adapter_ms_approx'),metric(c,1,'outside_adapter_ms_approx')))
    median=statistics.median(gains)
    if statistics.median(first)<-a.max_regression or statistics.median(second)<-a.max_regression:
        decision='reject_guardrail'
    elif median>=a.min_improvement and sum(v>0 for v in gains)>=math.ceil(a.pairs*0.8):
        decision='advance_to_confirmation'
    elif median<=0 and sum(v<=0 for v in gains)>=math.ceil(a.pairs*0.8):
        decision='reject_no_improvement'
    else: decision='inconclusive'
    summary.update(status='complete',decision=decision,paired_improvement_percent=gains,median_improvement_percent=median,first_batch_improvement_percent=first,outside_adapter_improvement_percent=second,worker_ready_improvement_percent=startup,median_worker_ready_improvement_percent=statistics.median(startup),notice='Screening decision only. Run full correctness, broader regression benchmarks, and live confirmation before retaining.')
except Exception as e:
    summary.update(status='failed',error=f'{type(e).__name__}: {e}')
finally:
    summary['elapsed_seconds']=time.monotonic()-start
    (out/'result.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(json.dumps(summary,indent=2),flush=True)
    fcntl.flock(lock,fcntl.LOCK_UN)
if summary['status']!='complete': sys.exit(1)
