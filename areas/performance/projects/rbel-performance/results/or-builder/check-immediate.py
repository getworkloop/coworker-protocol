from pathlib import Path
import subprocess
root=Path(__file__).parent
cache=root/'immediate-arguments'
wasm=cache/'rbel.wasm'
subprocess.run(['rustc','--edition=2021','-O','--target','wasm32-wasip1',cache/'coworkers/rbel-bootstrap/bootstrap.rs','-o',wasm],check=True)
for fixture in ('argument-order.rbel.md','registry-mutation.rbel.md','template-checks.rbel.md','escaped-or-source.rbel.md'):
    commands=([cache/'rbel',fixture],['wasmtime','run','--dir','.',wasm,fixture])
    native,web=(subprocess.run(c,cwd=root,capture_output=True,check=True) for c in commands)
    assert (native.stdout,native.stderr)==(web.stdout,web.stderr), fixture
    print('Native and Wasm matched',fixture,flush=True)
