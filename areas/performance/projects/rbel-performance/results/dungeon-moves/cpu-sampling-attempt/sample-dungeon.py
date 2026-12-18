#!/usr/bin/env python3
"""Time the local Dungeon Crawler workflow through the real RBel REPL.

Run from any directory; optionally pass an output JSON path. Python 3 and Nix
are required on macOS or another Unix host with PTY support. No provider runs.
"""
import os, pty, select, subprocess, time, re, json, pathlib, fcntl, termios, struct, sys, tempfile
import argparse, hashlib
parser=argparse.ArgumentParser(description="Diagnostic only: sample the two unchanged warmed Dungeon moves")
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
folder=root/'projects/cwp-launch/results'
master,slave=pty.openpty()
fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',40,120,0,0))
started=time.perf_counter()
p=subprocess.Popen([str(binary)],stdin=slave,stdout=slave,stderr=slave,start_new_session=True,cwd=root)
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
sampling=[]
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
    banner=re.compile(r'Sampling process\s+'+str(p.pid)+r'\b')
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


try:
    collect('startup',started)
    submit('load_prepared_adventure','```\n```rbel code\n(load "areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")\n```\n```rbel example\n(std/field dungeon-crawler/last-reply \'text)\n')
    evidence=(folder/'dungeon-dogfood-2026-12-03.rbel.md').read_text()
    helper=evidence.split('```rbel code\n(def dungeon-play/move',1)[1].split('```',1)[0]
    begin_sample('examine_bell')
    submit('examine_bell','```\n```rbel code\n(def dungeon-play/move'+helper+'```\n```rbel example\n(std/field dungeon-play/bell \'text)\n')
    finish_sample('examine_bell')
    begin_sample('leave_crypt')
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
    finish_sample('leave_crypt')
    if not all(value in records[-1]['output'] for value in ['=> gm', '=> 8']):
        raise RuntimeError('Expected gm reply and eight conversation messages')
    completed=True
    os.write(master,b'\x04')
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        shutdown="PTY EOF did not exit within 10 seconds; terminated after measurements"

finally:
    for phase in list(active_samplers): finish_sample(phase,'driver_finally_cleanup')
    result=dict(head=config['source_revision'],dirty=False,clock='time.perf_counter',provider_calls=0,completed=completed,shutdown=shutdown,phases=records,diagnostic_only=True,latencies_are_benchmarks=False,binary=str(binary),binary_sha256=config['binary_sha256'],sampling=sampling,parity=parity_result(),sampler_start_wait_bound_ms=args.ready_wait_ms)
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

# A failed profile remains a failed diagnostic, even when the unchanged workload completed.
if not completed or not result['parity']['exact_phase_submission_output_match']: raise SystemExit(2)
if len(sampling)!=2 or any(e.get('returncode')!=0 or not e.get('report_exists') for e in sampling): raise SystemExit(3)
