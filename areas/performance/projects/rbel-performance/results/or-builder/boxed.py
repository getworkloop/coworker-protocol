from pathlib import Path
from statistics import median
import subprocess
root=Path(__file__).parent
tree=root/'boxed-pair-metadata'
source=tree/'coworkers/rbel-bootstrap/bootstrap.rs'
subprocess.run(['rustc','--edition=2021','-O',source,'-o',tree/'rbel'],check=True)
names=('template-owned','boxed-pair-metadata')
for fixture,count in [('cons.rbel.md',3),('builder-only.rbel.md',3)]:
    samples={name:[] for name in names}
    for i in range(count):
        for name in names if i%2==0 else names[::-1]:
            result=subprocess.run([root/name/'rbel','--benchmark',root/fixture],cwd=root,capture_output=True,text=True,check=True)
            label,value=result.stdout.split()
            samples[name].append(float(value))
            print(name,i+1,result.stdout.strip(),flush=True)
    for name,values in samples.items():
        print('SUMMARY',fixture,name,f'{median(values):.9f} s ({min(values):.9f} to {max(values):.9f})',flush=True)
