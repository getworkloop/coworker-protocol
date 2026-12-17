from pathlib import Path
import subprocess,json,time,hashlib
p=Path(__file__).resolve().parent;binary=p/'native-tests';out=p/'focused';out.mkdir(exist_ok=False);rows=[]
(out/'metadata.json').write_text(json.dumps(dict(base='2eaf829',binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),timeout_seconds=20,normal_formatter_override=False),indent=2)+'\n')
for name in ['planner_decline_exact_cyclic_current_globe_shared_512_normal_formatter','planner_decline_lookup_success_absence_and_finite_budget_controls','planner_decline_nested_region_budgets_never_enter_cyclic_globe_printer','planner_decline_does_not_bypass_ordinary_user_error_formatting']:
 command=[str(binary),name,'--nocapture','--test-threads=1'];started=time.time();print('START',name,flush=True)
 try:
  r=subprocess.run(command,cwd=p/'source',capture_output=True,text=True,timeout=20)
  stdout,stderr=r.stdout,r.stderr;status=dict(name=name,command=command,returncode=r.returncode,timed_out=False,elapsed_seconds=time.time()-started)
 except subprocess.TimeoutExpired as e:
  stdout=(e.stdout or b'').decode();stderr=(e.stderr or b'').decode();status=dict(name=name,command=command,returncode=None,timed_out=True,elapsed_seconds=time.time()-started)
 (out/(name+'.stdout.txt')).write_text(stdout);(out/(name+'.stderr.txt')).write_text(stderr);(out/(name+'.status.json')).write_text(json.dumps(status,indent=2)+'\n');rows.append(status);(out/'stages.json').write_text(json.dumps(rows,indent=2)+'\n')
 assert status['returncode']==0,(name,status,stdout,stderr)
 assert '1 passed; 0 failed' in stdout
 if name.startswith('planner_decline_exact_'):assert 'cyclic_current_globe=true key=missing shared_fuel=512 formatting=false' in stderr
 print('PASS',name,flush=True)
