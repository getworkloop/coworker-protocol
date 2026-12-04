#!/usr/bin/env python3
"""Time the local Dungeon Crawler workflow through the real RBel REPL.

Run from any directory; optionally pass an output JSON path. Python 3 and Nix
are required on macOS or another Unix host with PTY support. No provider runs.
"""
import os, pty, select, subprocess, time, re, json, pathlib, fcntl, termios, struct, sys, tempfile
import argparse, hashlib
parser=argparse.ArgumentParser(description="Diagnostic only: trace coarse region preparation in the two unchanged warmed Dungeon moves")
parser.add_argument('--binary',required=True,type=pathlib.Path)
parser.add_argument('--runtime-revision',required=True)
parser.add_argument('--offset',type=int,default=0)
parser.add_argument('--mode',choices=['control','diagnostic'],default='diagnostic')
parser.add_argument('--cwd',required=True,type=pathlib.Path)
parser.add_argument('--output',required=True,type=pathlib.Path)
parser.add_argument('--reports',type=pathlib.Path,default=pathlib.Path('/tmp/rbel-region-cold-split/unused'))
parser.add_argument('--reference-json',required=True,type=pathlib.Path)
parser.add_argument('--ready-wait-ms',type=int,default=200)
args=parser.parse_args()
if not 1 <= args.ready_wait_ms <= 500: parser.error('ready wait must be 1..500 milliseconds')
config=json.loads((pathlib.Path(__file__).resolve().parent/'audit-config.json').read_text())
root=args.cwd.resolve()
binary=args.binary.resolve()
instrumented_sha256=hashlib.sha256(binary.read_bytes()).hexdigest()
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
os.environ["RBEL_DISPATCH_OFFSET"]=str(args.offset % 32)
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
def parity_result():
    wanted=[(r['phase'],r['submission'],r['output']) for r in reference['phases']]
    actual=[(r['phase'],r['submission'],re.sub(r'^RBEL_PRIVATE_DISPATCH_V1 [^\n]*\n','',r['output'],flags=re.M)) for r in records]
    return dict(reference=str(args.reference_json.resolve()),exact_phase_submission_output_match=wanted==actual)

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
    completed=True
    os.write(master,b'\x04')
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        shutdown="PTY EOF did not exit within 10 seconds; terminated after measurements"

finally:
    result=dict(head=args.runtime_revision,workload_revision=config['source_revision'],provider_calls=0,completed=completed,shutdown=shutdown,phases=records,diagnostic_only=True,latencies_are_benchmarks=False,sample_offset=args.offset % 32,mode=args.mode,binary=str(binary),binary_sha256=instrumented_sha256,parity=parity_result())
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

# Require exactly the two reviewed move reports, with none during load/startup.
for record in records:
    reports_in_phase = re.findall(r'^RBEL_PRIVATE_DISPATCH_V1 ([^\n]*)$', record['output'], flags=re.M)
    wanted = 1 if args.mode=='diagnostic' and record['phase'] in ('examine_bell', 'leave_crypt') else 0
    if len(reports_in_phase) != wanted: raise SystemExit(4)
    for report in reports_in_phase: json.loads(report)


# Export parsed full frames only after all original collect windows completed.
report_dir=output_path.parent/'reports'
report_dir.mkdir(exist_ok=True)
for record in records:
    for payload in re.findall(r'^RBEL_PRIVATE_DISPATCH_V1 ([^\n]*)$', record['output'], flags=re.M):
        report=json.loads(payload)
        (report_dir/(record['phase']+'.json')).write_text(json.dumps(report,indent=2)+'\n')
