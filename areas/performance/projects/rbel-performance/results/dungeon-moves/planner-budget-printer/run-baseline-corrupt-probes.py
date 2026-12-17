from pathlib import Path
import subprocess,json,hashlib
p=Path(__file__).resolve().parent;out=p/'baseline-corrupt-probes';out.mkdir(exist_ok=False);binary=p/'baseline-tests';rows=[]
for kind in ['normal_lookup','guarded_lookup','formatter_only']:
 name='eval::base::aot::tests::compiler_cell_baseline_corrupt_globe_'+kind
 cmd=[str(binary),name,'--exact','--nocapture','--test-threads=1'];timeout=10
 print('Starting bounded original baseline probe',kind,flush=True)
 try:
  r=subprocess.run(cmd,capture_output=True,text=True,timeout=timeout);stdout=r.stdout;stderr=r.stderr;status=dict(kind=kind,command=cmd,returncode=r.returncode,timed_out=False,timeout_seconds=timeout)
 except subprocess.TimeoutExpired as error:
  decode=lambda value:value.decode(errors='replace') if isinstance(value,bytes) else value or ''
  stdout=decode(error.stdout);stderr=decode(error.stderr);status=dict(kind=kind,command=cmd,returncode=None,timed_out=True,timeout_seconds=timeout)
 (out/f'{kind}.stdout.txt').write_text(stdout);(out/f'{kind}.stderr.txt').write_text(stderr);(out/f'{kind}.status.json').write_text(json.dumps(status,indent=2)+'\n');rows.append(status)
 assert 'BASELINE_CORRUPT_GLOBE before' in stderr
 if kind=='guarded_lookup':assert status['returncode']==0 and 'lookup_returned_error "public-plan-lookup-budget"' in stderr
 else:assert status['timed_out']
 print('Confirmed',kind,status,flush=True)
(out/'summary.json').write_text(json.dumps(dict(base='2eaf829',binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),probes=rows,diagnostic_not_benchmark=True),indent=2)+'\n')
