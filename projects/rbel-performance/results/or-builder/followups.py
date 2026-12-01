from pathlib import Path
from statistics import median
import subprocess
root=Path(__file__).parent
names=('cache','immediate-arguments','fused-primitive')
case=root/'cons.rbel.md'
for name in names[1:]:
    tree=root/name
    subprocess.run(['rustc','--edition=2021','-O',tree/'coworkers/rbel-bootstrap/bootstrap.rs','-o',tree/'rbel'],check=True)
samples={name:[] for name in names}
for i in range(3):
    for name in (*names[i:],*names[:i]):
        result=subprocess.run([root/name/'rbel','--benchmark',case],cwd=root,capture_output=True,text=True,check=True)
        label,value=result.stdout.split()
        assert label=='launch-cons-list'
        samples[name].append(float(value)*1000)
        print(name,i+1,result.stdout.strip(),flush=True)
for name,values in samples.items():
    print(name,f'{median(values):.4f} ms ({min(values):.4f} to {max(values):.4f})')
