from pathlib import Path
import subprocess,json,hashlib,time
p=Path(__file__).parent;t=p.parent;s=t/'source';trusted='/Users/randallb/.codex/worktrees/rbel-performance/coworker-protocol'
assert 'ALL CORRECTNESS PASSED' in (p/'correctness-progress.txt').read_text()
freeze=json.loads((p/'freeze.json').read_text());sha=lambda x:hashlib.sha256(x.read_bytes()).hexdigest();assert sha(t/'rbel')==freeze['runtime_sha256'];assert all(sha(s/n)==h for n,h in freeze['source'].items());assert all(sha(s/'areas/rbel'/n)==h for n,h in freeze['documents'].items())
for name in ['documents','real-pairs']:
 cmd=['direnv','exec','.', 'sh','-c','cd "$1" && exec python3 "$2"','sh',str(s),str(p/(name+'.py'))]
 print('START',name,flush=True)
 with (p/(name+'-progress.txt')).open('w')as out:r=subprocess.run(cmd,cwd=trusted,stdout=out,stderr=subprocess.STDOUT)
 (p/(name+'-execution.json')).write_text(json.dumps({'command':cmd,'cwd':trusted,'returncode':r.returncode},indent=2));r.check_returncode();print('PASS',name,flush=True)
