from pathlib import Path
from statistics import median
import os, subprocess
root=Path(__file__).parent
workload=root/'cons.rbel.md'
workload.write_text(workload.read_text().replace('calls=55','calls=20'))
for variant in ('stock','profile','cache'):
    tree=root/variant
    subprocess.run(['rustc','--edition=2021','-O',tree/'coworkers/rbel-bootstrap/bootstrap.rs','-o',tree/'rbel'],check=True)
results={name:[] for name in ('stock','profile','cache')}
for i in range(3):
    for name in (('stock','profile','cache') if i%2==0 else ('cache','profile','stock')):
        result=subprocess.run([root/name/'rbel','--benchmark',workload],cwd=root,
            env=os.environ|{'RBEL_SAMPLE_SEED':str(71027+i*7211)},text=True,capture_output=True)
        (root/f'{name}-{i+1}.stdout').write_text(result.stdout)
        (root/f'{name}-{i+1}.stderr').write_text(result.stderr)
        if result.returncode:
            print(result.stderr,flush=True)
            result.check_returncode()
        case, seconds=result.stdout.split()
        assert case=='launch-cons-list'
        results[name].append(float(seconds)*1000)
        print(name,i+1,result.stdout.strip(),flush=True)
for name,values in results.items():
    print(name,f'{median(values):.4f} ms ({min(values):.4f} to {max(values):.4f})')
