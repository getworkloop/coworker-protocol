import subprocess,json,hashlib,os,sys,re
from pathlib import Path
p=Path('/tmp/rbel-checkpoint-read-probes');out=p/'official-preflights';out.mkdir(exist_ok=True);binary='/tmp/rbel-len-source-replay/rbel';meta=dict(invocation='direnv exec . python3 /tmp/rbel-checkpoint-read-probes/run-official-preflights.py',cwd=os.getcwd(),python=sys.executable,binary=binary,environment={k:os.environ.get(k) for k in ['IN_NIX_SHELL','DIRENV_DIR','DIRENV_FILE','RBEL_AOT_DISABLE','PATH']},documents=[])
def fences(t):return re.findall(r'```rbel id=([^\s]+)([^`]*?)```',t)
for label,path,count,oldcount in [('graph','areas/rbel/benchmark-graph.rbel.md',6,3),('root','areas/rbel/benchmark.rbel.md',56,54)]:
 text=Path(path).read_text();old=(p/'source'/path).read_text();a,b=fences(old),fences(text);assert len(a)==oldcount and len(b)==count;ad,bd=dict(a),dict(b);assert all(bd[k]==v for k,v in a);assert [k for k,v in b if k in ad]==[k for k,v in a]
 (out/f'{label}.rbel.md').write_text(text);meta['documents'].append(dict(label=label,path=path,sha256=hashlib.sha256(Path(path).read_bytes()).hexdigest(),expected_cases=count,original_cases_unchanged=True))
 (out/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
 r=subprocess.run([binary,'--benchmark',path],capture_output=True,text=True,timeout=180)
 (out/f'{label}.stdout.txt').write_text(r.stdout);(out/f'{label}.stderr.txt').write_text(r.stderr);r.check_returncode();assert len(r.stdout.splitlines())==count;print('PASS',label,count,'expectations',flush=True)
