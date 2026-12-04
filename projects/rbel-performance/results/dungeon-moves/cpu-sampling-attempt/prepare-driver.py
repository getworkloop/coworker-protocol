from pathlib import Path
import ast,difflib
p=Path(__file__).resolve().parent
base=(p/'original-repro.py').read_text();tree=ast.parse(base)
# Insertion boundaries come from the unchanged original move call statements.
try_node=next(n for n in tree.body if isinstance(n,ast.Try))
lines=base.splitlines(True);offsets=[0]
for line in lines:offsets.append(offsets[-1]+len(line))
insertions=[]
for node in try_node.body:
 if isinstance(node,ast.Expr) and isinstance(node.value,ast.Call) and isinstance(node.value.func,ast.Name) and node.value.func.id=='submit':
  phase=node.value.args[0]
  if isinstance(phase,ast.Constant) and phase.value in ['examine_bell','leave_crypt']:
   insertions += [(offsets[node.lineno-1],f"    begin_sample({phase.value!r})\n"),(offsets[node.end_lineno],f"    finish_sample({phase.value!r})\n")]
s=base
for index,text in sorted(insertions,key=lambda item:(item[0], item[1].lstrip().startswith("begin_sample")),reverse=True):s=s[:index]+text+s[index:]
s=s.replace('import os, pty, select, subprocess, time, re, json, pathlib, fcntl, termios, struct, sys, tempfile','import os, pty, select, subprocess, time, re, json, pathlib, fcntl, termios, struct, sys, tempfile\nimport argparse, hashlib')
a=s.index('root=pathlib.Path(__file__)');b=s.index("folder=root/",a)
setup='''parser=argparse.ArgumentParser(description="Diagnostic only: sample the two unchanged warmed Dungeon moves")
parser.add_argument('--binary',required=True,type=pathlib.Path)
parser.add_argument('--cwd',required=True,type=pathlib.Path)
parser.add_argument('--output',required=True,type=pathlib.Path)
parser.add_argument('--reports',required=True,type=pathlib.Path)
parser.add_argument('--reference-json',required=True,type=pathlib.Path)
parser.add_argument('--ready-wait-ms',type=int,default=200)
args=parser.parse_args()
if not 1 <= args.ready_wait_ms <= 500: parser.error('ready wait must be 1..500 milliseconds')
config=json.loads((pathlib.Path(__file__).resolve().parent/'audit-config.json').read_text())
root=args.cwd.resolve()
binary=args.binary.resolve()
if hashlib.sha256(binary.read_bytes()).hexdigest()!=config['binary_sha256']:
    parser.error('binary differs from audited baseline; audit it and update configuration deliberately before running')
for name,digest in config['workload_sha256'].items():
    if hashlib.sha256((root/name).read_bytes()).hexdigest()!=digest:
        parser.error('workload source differs from pinned2eaf829: '+name)
reference=json.loads(args.reference_json.read_text())
if not reference.get('completed') or reference.get('provider_calls')!=0:
    parser.error('reference must be a completed clean no-provider control')
if [r['phase'] for r in reference['phases']]!=['startup','load_prepared_adventure','examine_bell','leave_crypt']:
    parser.error('reference must contain exactly the four original phases')
output_path=args.output.resolve()
output_path.parent.mkdir(parents=True,exist_ok=True)
reports=args.reports.resolve()
reports.mkdir(parents=True,exist_ok=True)
'''
s=s[:a]+setup+s[b:]
s=s.replace("['nix','develop','-c','./coworkers/bin/rbel']","[str(binary)]")
helper='''sampling=[]
active_samplers={}

def begin_sample(phase):
    report=reports/(phase+'.sample.txt')
    log=reports/(phase+'.sampler.log')
    entry=dict(phase=phase,target_pid=p.pid,command=['/usr/bin/sample',str(p.pid),'1','1','-file',str(report)],report=str(report),log=str(log),diagnostic_only=True,launch_ns=time.perf_counter_ns())
    sampling.append(entry)
    handle=log.open('wb',buffering=0)
    try:
        sampler=subprocess.Popen(entry['command'],stdout=handle,stderr=subprocess.STDOUT)
    except OSError as error:
        handle.close()
        entry.update(start_signal='launch_failed',launch_error=str(error),before_original_submit_ns=time.perf_counter_ns())
        return
    active_samplers[phase]=(sampler,handle,entry)
    deadline=time.perf_counter()+args.ready_wait_ms/1000
    banner=re.compile(r'Sampling process\\s+'+str(p.pid)+r'\\b')
    while time.perf_counter()<deadline:
        text=log.read_text(errors='replace')
        if banner.search(text):
            entry['start_signal']='sample_banner'
            break
        if sampler.poll() is not None:
            entry['start_signal']='sampler_exited_before_banner'
            break
        time.sleep(.005)
    else:
        # Bounded documented pre-roll; actual overlap remains unconfirmed.
        entry['start_signal']='bounded_preroll_timeout'
    entry['before_original_submit_ns']=time.perf_counter_ns()
    entry['pre_roll_ms']=(entry['before_original_submit_ns']-entry['launch_ns'])/1e6

def finish_sample(phase,reason='move_returned'):
    item=active_samplers.pop(phase,None)
    if item is None: return
    sampler,handle,entry=item
    entry.update(after_original_collect_ns=time.perf_counter_ns(),finish_reason=reason)
    try:
        try:
            sampler.wait(timeout=8)
        except subprocess.TimeoutExpired:
            entry['sampler_timeout']=True
            sampler.terminate()
            try: sampler.wait(timeout=2)
            except subprocess.TimeoutExpired:
                sampler.kill()
                sampler.wait(timeout=2)
        entry['returncode']=sampler.returncode
    finally:
        handle.close()
    report=pathlib.Path(entry['report'])
    entry['report_exists']=report.is_file()
    if report.is_file():
        entry['report_bytes']=report.stat().st_size
        entry['report_sha256']=hashlib.sha256(report.read_bytes()).hexdigest()
    entry['coverage_status']='banner_seen_overlap_plausible' if entry.get('start_signal')=='sample_banner' else 'unconfirmed_start_or_failed'
    entry['profiler_wall_time_is_benchmark']=False

def parity_result():
    wanted=[(r['phase'],r['submission'],r['output']) for r in reference['phases']]
    actual=[(r['phase'],r['submission'],r['output']) for r in records]
    return dict(reference=str(args.reference_json.resolve()),exact_phase_submission_output_match=wanted==actual)

'''
# Preserve collect/submit definitions byte-for-byte; helpers live before the try block.
a=s.index('\ntry:\n    collect(');s=s[:a]+'\n'+helper+s[a:]
a=s.index('    result=dict(head=subprocess.check_output');b=s.index('\n    output_path.write_text',a)
s=s[:a]+'''    for phase in list(active_samplers): finish_sample(phase,'driver_finally_cleanup')
    result=dict(head=config['source_revision'],dirty=False,clock='time.perf_counter',provider_calls=0,completed=completed,shutdown=shutdown,phases=records,diagnostic_only=True,latencies_are_benchmarks=False,binary=str(binary),binary_sha256=config['binary_sha256'],sampling=sampling,parity=parity_result(),sampler_start_wait_bound_ms=args.ready_wait_ms)
'''.rstrip()+s[b:]
s+='''\n# A failed profile remains a failed diagnostic, even when the unchanged workload completed.
if not completed or not result['parity']['exact_phase_submission_output_match']: raise SystemExit(2)
if len(sampling)!=2 or any(e.get('returncode')!=0 or not e.get('report_exists') for e in sampling): raise SystemExit(3)
'''
newtree=ast.parse(s)
for name in ['collect','submit']:
 old=next(n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name==name)
 new=next(n for n in newtree.body if isinstance(n,ast.FunctionDef) and n.name==name)
 assert ast.get_source_segment(base,old)==ast.get_source_segment(s,new),name
old_calls=[ast.dump(n.value,include_attributes=False) for n in try_node.body if isinstance(n,ast.Expr) and isinstance(n.value,ast.Call) and isinstance(n.value.func,ast.Name) and n.value.func.id=='submit']
newtry=next(n for n in newtree.body if isinstance(n,ast.Try))
new_calls=[ast.dump(n.value,include_attributes=False) for n in newtry.body if isinstance(n,ast.Expr) and isinstance(n.value,ast.Call) and isinstance(n.value.func,ast.Name) and n.value.func.id=='submit']
assert old_calls==new_calls
(p/'sample-dungeon.py').write_text(s)
(p/'driver.patch').write_text(''.join(difflib.unified_diff(base.splitlines(True),s.splitlines(True),fromfile='original/repro-dungeon-repl.py',tofile='diagnostic/sample-dungeon.py')))
(p/'preservation-audit.json').write_text(__import__('json').dumps(dict(source_revision='2eaf829',collect_source_byte_identical=True,submit_source_byte_identical=True,all_original_submit_call_asts_identical=True,original_submit_count=len(old_calls),only_two_sampling_sites=True,prepared_only_no_runs=True),indent=2)+'\n')
print('Prepared driver; collect/submit and all original submission expressions verified unchanged')
