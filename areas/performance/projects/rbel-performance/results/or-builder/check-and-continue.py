from pathlib import Path
import subprocess
root=Path(__file__).parent
cache=root/'cache'
wasm=cache/'rbel.wasm'
subprocess.run(['rustc','--edition=2021','-O','--target','wasm32-wasip1',cache/'coworkers/rbel-bootstrap/bootstrap.rs','-o',wasm],check=True)
for fixture in ('registry-mutation.rbel.md','template-checks.rbel.md','escaped-or-source.rbel.md'):
    commands=([cache/'rbel',fixture],['wasmtime','run','--dir','.',wasm,fixture])
    native,web=(subprocess.run(c,cwd=root,capture_output=True,check=True) for c in commands)
    assert (native.stdout,native.stderr)==(web.stdout,web.stderr), fixture
    print('Native and Wasm matched',fixture,flush=True)
for i in range(1,4):
    for name in (('stock','cache') if i%2 else ('cache','stock')):
        run=subprocess.run([root/name/'rbel','--benchmark',root/'builder-only.rbel.md'],cwd=root,capture_output=True,text=True,check=True)
        print(name,i,run.stdout.strip(),flush=True)
