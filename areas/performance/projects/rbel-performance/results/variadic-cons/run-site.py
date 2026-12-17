from pathlib import Path
import os, subprocess
root=Path(__file__).parent
binary=root/'site/rbel'
command=['rustc','--edition=2021','-O',root/'site/coworkers/rbel-bootstrap/bootstrap.rs','-o',binary]
subprocess.run(command,check=True)
for i in range(1,4):
    result=subprocess.run([binary,'--benchmark',root/'cons.rbel.md'],cwd=root,text=True,capture_output=True,
        env=os.environ|{'RBEL_SAMPLE_SEED':str(199387+i*8191)})
    (root/f'site-{i}.out').write_text(result.stdout)
    (root/f'site-{i}.err').write_text(result.stderr)
    if result.returncode:
        print(result.stderr,flush=True)
        result.check_returncode()
    print('site',i,result.stdout.strip(),flush=True)
