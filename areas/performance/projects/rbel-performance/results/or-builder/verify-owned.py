from pathlib import Path
import re, subprocess
root=Path(__file__).parent
case=root/'count-case.rbel.md'
prepared=root/'template-owned'
source=prepared/'coworkers/rbel-bootstrap/bootstrap.rs'
def build(source,target,flags=()):
    subprocess.run(['rustc','--edition=2021','-O',*flags,source,'-o',target],check=True)
build(source,prepared/'rbel')
build(source,prepared/'tests',('--test',))
subprocess.run([prepared/'tests','eval::base::'],cwd=prepared,check=True)
build(source,prepared/'rbel.wasm',('--target','wasm32-wasip1'))
for name in ('argument-order','registry-mutation','template-checks','escaped-or-source'):
    args=[f'{name}.rbel.md']
    results=[]
    for command in ([root/'immediate-arguments/rbel'],[prepared/'rbel'],['wasmtime','run','--dir','.',prepared/'rbel.wasm']):
        run=subprocess.run([*command,*args],cwd=root,text=True,capture_output=True,check=True)
        results.append((run.stdout,run.stderr))
    assert results[0]==results[1]==results[2],(name,results)
    print('Stock, candidate and Wasm matched',name,flush=True)

code=root/'owned-counts/coworkers/rbel-bootstrap/bootstrap.rs'
binary=root/'owned-counts/rbel'
build(code,binary)
result=subprocess.run([binary,'--benchmark',case],cwd=root,text=True,capture_output=True,check=True)
values=tuple(int(x)//5 for x in re.search(r'CALL_COUNTS (\d+) (\d+) (\d+)',result.stderr).groups())
assert values==(1750,10057,9411),values
print('Candidate counts per cons',values,flush=True)
