"""One authorized separately labeled pair; does not erase original screen flags."""
from pathlib import Path
import re,json,hashlib,subprocess,os
p=Path(__file__).resolve().parent;out=p/'control-diagnostic';out.mkdir(exist_ok=False)
original=Path('/tmp/rbel-host-fn-probes/transformers.rbel.md').read_text();changed=original
flagged=['bootstrap-expand-fn-one-direct','bootstrap-expand-fn-one']
for name in flagged:
 pattern=r'(```rbel id='+re.escape(name)+r' example timing=closure calls=)100(\n)'
 changed,n=re.subn(pattern,r'\g<1>10000\2',changed);assert n==1
fixture=out/'full-document-calls10000.rbel.md';fixture.write_text(changed)
# Round-trip proves precisely the two timing header numbers are the only edit.
restored=changed
for name in flagged:
 restored,n=re.subn(r'(```rbel id='+re.escape(name)+r' example timing=closure calls=)10000(\n)',r'\g<1>100\2',restored);assert n==1
assert restored==original
binaries={'baseline':Path('/tmp/rbel-len-source-replay/rbel'),'candidate':p/'rbel'};sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
(out/'metadata.json').write_text(json.dumps(dict(separate_diagnostic=True,pairs=1,order=['baseline','candidate'],original_flags_retained=True,changed_call_counts={n:10000 for n in flagged},original_fixture_sha256=hashlib.sha256(original.encode()).hexdigest(),fixture_sha256=sha(fixture),binary={k:dict(path=str(v),sha256=sha(v)) for k,v in binaries.items()},environment={k:os.environ.get(k) for k in ['DIRENV_DIR','IN_NIX_SHELL','RBEL_AOT_DISABLE']}),indent=2)+'\n');rows={}
for name,binary in binaries.items():
 command=[str(binary),'--benchmark',str(fixture)];r=subprocess.run(command,cwd=p/'source',capture_output=True,text=True,timeout=120)
 (out/f'{name}.stdout.txt').write_text(r.stdout);(out/f'{name}.stderr.txt').write_text(r.stderr);(out/f'{name}.status.json').write_text(json.dumps(dict(command=command,returncode=r.returncode))+'\n');r.check_returncode()
 rows[name]={case:float(seconds)*1e6 for case,seconds in map(str.split,r.stdout.splitlines())};assert len(rows[name])==13
with (out/'summary.tsv').open('w') as f:
 print('case','baseline_us','candidate_us','change_percent',sep='\t',file=f)
 assert rows['baseline'].keys()==rows['candidate'].keys()
 for case,value in rows['baseline'].items():
  candidate=rows['candidate'][case];print(case,f'{value:.6f}',f'{candidate:.6f}',f'{100*(candidate/value-1):.6f}',sep='\t',file=f)
print((out/'summary.tsv').read_text())
