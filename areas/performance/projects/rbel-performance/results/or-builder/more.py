from pathlib import Path
from statistics import median
import os, subprocess
root=Path(__file__).parent
for name in ('combined','cache-profile'):
    tree=root/name
    subprocess.run(['rustc','--edition=2021','-O',tree/'coworkers/rbel-bootstrap/bootstrap.rs','-o',tree/'rbel'],check=True)
for i in range(3):
    for name in (('cache','combined') if i%2==0 else ('combined','cache')):
        result=subprocess.run([root/name/'rbel','--benchmark',root/'cons.rbel.md'],cwd=root,capture_output=True,text=True)
        if result.returncode:
            print(result.stderr,flush=True)
            result.check_returncode()
        (root/f'followup-{name}-{i+1}.stdout').write_text(result.stdout)
        print(name,i+1,result.stdout.strip(),flush=True)
result=subprocess.run([root/'cache-profile/rbel','--benchmark',root/'cons.rbel.md'],cwd=root,capture_output=True,text=True,env=os.environ|{'RBEL_SAMPLE_SEED':'80337'})
(root/'cache-profile.stderr').write_text(result.stderr)
result.check_returncode()
print('cache profile',result.stdout.strip(),flush=True)
