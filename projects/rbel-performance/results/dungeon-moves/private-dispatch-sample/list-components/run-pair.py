from pathlib import Path
import subprocess,json,sys,hashlib
p=Path(__file__).parent
for mode,binary in [('control',Path('/tmp/rbel-len-source-replay/rbel')),('diagnostic',p/'rbel')]:
 out=p/'pair'/mode/'observations.json';out.parent.mkdir(parents=True,exist_ok=True)
 cmd=['direnv','exec','.',sys.executable,str(p/'trace-dungeon.py'),'--binary',str(binary),'--runtime-revision','2eaf829','--cwd',str(p/'source'),'--reference-json',str(p/'control.json'),'--output',str(out),'--mode',mode]
 with (p/(mode+'.log')).open('w')as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT,timeout=660)
 (p/(mode+'-status.json')).write_text(json.dumps({'command':cmd,'returncode':r.returncode,'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest()}));r.check_returncode();print(mode,'passed',flush=True)
