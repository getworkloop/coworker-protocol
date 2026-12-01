from pathlib import Path
from statistics import median
import subprocess
root=Path(__file__).parent
tree=root/'literal-operator'
subprocess.run(['rustc','--edition=2021','-O',tree/'coworkers/rbel-bootstrap/bootstrap.rs','-o',tree/'rbel'],check=True)
samples={name:[] for name in ('cache','literal-operator')}
for i in range(5):
    for name in (('cache','literal-operator') if i%2==0 else ('literal-operator','cache')):
        result=subprocess.run([root/name/'rbel','--benchmark',root/'cons.rbel.md'],cwd=root,capture_output=True,text=True,check=True)
        _,value=result.stdout.split()
        samples[name].append(float(value)*1000)
        print(name,i+1,result.stdout.strip(),flush=True)
for name,values in samples.items():
    print(name,f'{median(values):.4f} ms ({min(values):.4f} to {max(values):.4f})')
