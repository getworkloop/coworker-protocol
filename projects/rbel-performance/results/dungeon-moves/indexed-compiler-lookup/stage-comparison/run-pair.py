"""Exactly one matched diagnostic workflow per instrumented runtime."""
from pathlib import Path
import subprocess,sys,json,hashlib,os
p=Path(__file__).resolve().parent;proof=json.loads((p/'instrumentation-proof.json').read_text());sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest();out=p/'run';out.mkdir(exist_ok=False)
binaries={'baseline':Path(proof['baseline_binary']),'candidate':p/'rbel'};assert sha(binaries['baseline'])==proof['baseline_binary_sha256']
for n,digest in proof['candidate_source_sha256'].items():assert sha(p/'source/coworkers/rbel-bootstrap'/n)==digest
metadata=dict(diagnostic_only=True,not_benchmark=True,pairs=1,order=['baseline','candidate'],bases={'baseline':'2eaf829','candidate':'e08f43b'},instrumentation=proof,binaries={k:dict(path=str(v),sha256=sha(v)) for k,v in binaries.items()},environment={k:os.environ.get(k) for k in ['DIRENV_DIR','IN_NIX_SHELL','RBEL_AOT_DISABLE']})
(out/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
for variant,binary in binaries.items():
 command=[sys.executable,str(p/'trace-dungeon.py'),'--binary',str(binary),'--runtime-revision',metadata['bases'][variant],'--cwd',str(p/'source'),'--reference-json',str(p/'control.json'),'--output',str(out/(variant+'.json'))]
 with (out/(variant+'.log')).open('wb') as log:r=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,timeout=660)
 (out/(variant+'.status.json')).write_text(json.dumps(dict(command=command,returncode=r.returncode))+'\n');r.check_returncode()
 result=json.loads((out/(variant+'.json')).read_text());assert result['completed'] and result['provider_calls']==0 and result['parity']['exact_phase_submission_output_match']
 print(variant,'exact parity and complete closed stage reports',flush=True)
