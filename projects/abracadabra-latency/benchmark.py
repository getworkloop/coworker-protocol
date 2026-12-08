#!/usr/bin/env python3
"""Run the audio-free Callrec proposal workflow with a deterministic app server."""
import argparse, hashlib, json, os, platform, re, shutil, signal, statistics, subprocess, tempfile, time
from pathlib import Path

def interrupted(signum, frame):
    raise RuntimeError('benchmark interrupted')
signal.signal(signal.SIGTERM, interrupted)
HERE = Path(__file__).resolve().parent
p = argparse.ArgumentParser()
p.add_argument('--repo', type=Path, required=True, help='RBel checkout under test')
p.add_argument('--repro', type=Path, required=True, help='merged repro containing patched Callrec and Abracadabra overlay')
p.add_argument('--callrec', type=Path, required=True, help='installed patched Callrec executable')
p.add_argument('--output', type=Path, required=True, help='new output directory for raw evidence')
p.add_argument('--samples', type=int, default=5)
p.add_argument('--warmup', type=int, default=1)
p.add_argument('--stage-dir', type=Path, help='pre-staged immutable checkout')
args = p.parse_args()
if args.samples < 1 or args.warmup < 0: p.error('invalid sample counts')
repo, repro, callrec, out = (x.resolve() for x in (args.repo, args.repro, args.callrec, args.output))
out.mkdir(parents=True, exist_ok=False)
# Keep the tested checkout immutable: overlay the uncommitted integration in an isolated copy.
stage = args.stage_dir.resolve() if args.stage_dir else out / 'checkout'
def ignore(path, names):
    return {n for n in names if n in ('.git', '.direnv', '__pycache__', 'target', 'results')}
overlay = repro / 'coworker-protocol/coworkers/abracadabra'
if not args.stage_dir:
    shutil.copytree(repo, stage, ignore=ignore, symlinks=True)
    shutil.copytree(overlay, stage / 'coworkers/abracadabra', ignore=ignore, dirs_exist_ok=True)
    (stage / 'coworkers/bin/rbel').chmod(0o755)
    (stage / 'coworkers/rbel-bootstrap/build.sh').chmod(0o755)
if not any((stage / 'coworkers/abracadabra' / name).is_file() for name in ('proposal.rbel.md', 'abracadabra-graph.rbel.md')):
    raise SystemExit('stage is incomplete')
# Preserve the one source fixture referenced by the launcher (excluded with results only if applicable).
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def git(*cmd):
    return subprocess.check_output(['git', '-C', str(repo), *cmd], text=True).strip()
metadata = {'revision': git('rev-parse', 'HEAD'), 'status': git('status', '--porcelain'), 'platform': platform.platform(), 'python': platform.python_version(), 'samples': args.samples, 'warmup': args.warmup, 'repro': str(repro), 'callrec': str(callrec), 'fixture_sha256': {str(x.relative_to(repro)): sha(x) for x in [repro/'inputs/first.md', repro/'inputs/second.md', overlay/'proposal.rbel.md', overlay/'callrec-worker.rbel.md', overlay/'callrec_cwr.py']}, 'fake_sha256': sha(HERE/'fake_codex.py')}
(out/'metadata.json').write_text(json.dumps(metadata, indent=2)+'\n')
first = (repro/'inputs/first.md').read_text()
second = (repro/'inputs/second.md').read_text()
all_runs = []
for n in range(args.warmup + args.samples):
    run = out / f'run-{n:03d}'
    run.mkdir()
    transcript = run/'transcript.stream.md'
    transcript.write_text(first)
    fake_log = run/'requests.jsonl'
    env = dict(os.environ, ABRACADABRA_CWR_ROOT=str(stage), ABRACADABRA_TRACE='1', RBEL_CODEX=str(HERE/'fake_codex.py'), PROPOSAL_FAKE_LOG=str(fake_log))
    with (run/'trace.log').open('w') as trace:
        proc = subprocess.Popen([str(callrec), 'propose', str(run), '--follow', '--interval', '0.1'], cwd=stage, env=env, stdout=trace, stderr=trace, start_new_session=True)
        try:
            for count in (1, 2):
                deadline = time.monotonic()+180
                while time.monotonic()<deadline:
                    if proc.poll() is not None: raise RuntimeError(f'Callrec exited {proc.returncode}; see {run}/trace.log')
                    try: actions = json.loads((run/'actions.json').read_text())
                    except (FileNotFoundError, json.JSONDecodeError): actions = []
                    if len(actions)>=count: break
                    time.sleep(.05)
                else: raise TimeoutError(f'proposal {count} timed out; see {run}/trace.log')
                if count == 1:
                    with transcript.open('a') as stream:
                        stream.write(second)
                        stream.flush()
                else:
                    # The action file can become visible just before the timing marker.
                    while (run/'trace.log').read_text().count('stage=save_proposals') < 2:
                        if proc.poll() is not None: raise RuntimeError('Callrec exited before save marker')
                        if time.monotonic() >= deadline: raise TimeoutError('save marker timed out')
                        time.sleep(.02)
        finally:
            try: os.killpg(proc.pid, signal.SIGTERM)
            except ProcessLookupError: pass
            try: proc.wait(timeout=12)
            except subprocess.TimeoutExpired:
                try: os.killpg(proc.pid, signal.SIGKILL)
                except ProcessLookupError: pass
                proc.wait()
    if len(actions)!=2 or [(a['title'], a['status']) for a in actions] != [('Change demo heading','proposed'), ('Make heading blue','proposed')]:
        raise RuntimeError(f'unexpected saved actions: {actions!r}')
    requests = [json.loads(line) for line in fake_log.read_text().splitlines()]
    if len(requests)!=2: raise RuntimeError('expected two fake Codex turns')
    markers = re.findall(r'ABRACADABRA_TRACE unix=([0-9.]+) stage=([a-z_]+)(?: elapsed_ms=([0-9.]+))?', (run/'trace.log').read_text())
    ready = [float(elapsed) for _, name, elapsed in markers if name == 'worker_ready' and elapsed]
    if len(ready) != 1 or ready[0] <= 0: raise RuntimeError(f'missing or invalid worker-ready duration; see {run}/trace.log')
    batches=[]
    for timestamp, name, elapsed in markers:
        if name == 'batch_start': batches.append({})
        if batches: batches[-1][name] = {'t':float(timestamp), 'ms':float(elapsed) if elapsed else None}
    if len(batches)!=2: raise RuntimeError('missing batch markers')
    measurements=[]
    for b in batches:
        for key in ('batch_start','batch_return','history_ready','history_serialized','key_ready','prompt_ready','model_returned','save_proposals'):
            if key not in b: raise RuntimeError(f'missing {key}; see {run}/trace.log')
        total = b['batch_return']['ms']
        timeline = [b[k]['t'] for k in ('batch_start','history_ready','history_serialized','key_ready','prompt_ready','model_returned','batch_return','save_proposals')]
        if any(y < x for x, y in zip(timeline, timeline[1:])):
            raise RuntimeError(f'non-monotonic trace timestamps; see {run}/trace.log')
        adapter = (b['model_returned']['t'] - b['prompt_ready']['t'])*1000
        if total is None or total < adapter:
            raise RuntimeError(f'invalid measured interval; see {run}/trace.log')
        measurements.append({'batch_to_saved_ms':(b['save_proposals']['t']-b['batch_start']['t'])*1000, 'batch_ms':total, 'adapter_ms_approx':adapter, 'outside_adapter_ms_approx':total-adapter, 'history_ms_approx':(b['history_serialized']['t']-b['history_ready']['t'])*1000, 'key_ms_approx':(b['key_ready']['t']-b['history_serialized']['t'])*1000})
    result = {'run':n, 'warmup':n<args.warmup, 'worker_ready_ms':ready[0], 'batches':measurements}
    all_runs.append(result)
    (run/'measurement.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(result), flush=True)
values=[r['batches'][1]['outside_adapter_ms_approx'] for r in all_runs if not r['warmup']]
summary={'metric':'second batch outside adapter, ms (approximate; fake server)', 'values':values, 'median':statistics.median(values), 'min':min(values), 'max':max(values)}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary, indent=2))
