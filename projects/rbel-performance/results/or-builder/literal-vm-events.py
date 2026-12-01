from pathlib import Path
import os
import subprocess
root = Path(__file__).parent
tree = root / 'literal-vm-events'
binary = tree / 'rbel'
subprocess.run(['rustc', '--edition=2021', '-O', tree / 'coworkers/rbel-bootstrap/bootstrap.rs', '-o', binary], check=True)
rows = []
for i in range(3):
    run = subprocess.run([binary, '--benchmark', root/'count-case.rbel.md'], cwd=root,
                         env=os.environ|{'RBEL_SAMPLE_SEED':str(18931+i)}, text=True, capture_output=True, check=True)
    rows.append([line.split('\t')[1:] for line in run.stderr.splitlines() if line.startswith('VM_EVENT\t')])
    print(run.stdout.strip(), flush=True)
assert rows[0] == rows[1] == rows[2], rows
print('count per cons | literal context | all contexts', flush=True)
for label, total, literal in rows[0]:
    print(f'{label:23} {int(literal)/5:>8.1f} {int(total)/5:>8.1f}')
print('total VM transitions', sum(int(total) for _,total,_ in rows[0][:14])/5)
