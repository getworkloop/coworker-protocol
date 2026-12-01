from pathlib import Path
import json, os, subprocess, time
root = Path(__file__).parent
fixtures = root/'cons.rbel.md'
metadata = {"toolchain": subprocess.check_output(['rustc','-Vv'],text=True)}
commands = {}
for variant in ('stock','owner','native'):
    binary = root/variant/'rbel'
    flags = ['-g','-C','split-debuginfo=packed'] if variant=='native' else []
    command = ['rustc','--edition=2021','-O',*flags,root/variant/'coworkers/rbel-bootstrap/bootstrap.rs','-o',binary]
    commands[variant]=list(map(str,command))
    if not binary.exists():
        subprocess.run(command,check=True)
(root/'build.json').write_text(json.dumps(metadata | {'commands':commands},indent=2)+'\n')
for i in range(1,4):
    for variant in (('stock','owner') if i%2 else ('owner','stock')):
        binary=root/variant/'rbel'
        run=subprocess.run([binary,'--benchmark',fixtures],cwd=root,
            env=os.environ|{'RBEL_SAMPLE_SEED':str(93097+i*8191)},
            text=True,capture_output=True)
        (root/f'{variant}-{i}.out').write_text(run.stdout)
        (root/f'{variant}-{i}.err').write_text(run.stderr)
        if run.returncode:
            print(run.stderr,flush=True)
            run.check_returncode()
        assert run.stdout.startswith('launch-cons-list ')
        print(variant,i,run.stdout.strip(),flush=True)
for i in range(1,4):
    run=subprocess.run([root/'stock/rbel','--benchmark',root/'joins.rbel.md'],cwd=root,
        text=True,capture_output=True,check=True)
    (root/f'joining-{i}.out').write_text(run.stdout)
    print('comparison',i,run.stdout.strip(),flush=True)
