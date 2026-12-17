import os, re, statistics, subprocess, time
from pathlib import Path
script = Path(__file__).with_name('replay.py').read_text()
exec(script[:script.index("run('SAVE')")])
binenv = os.environ | {
    'RBEL_ROUTE_IMAGE': str(root/'router.rbs'),
    'RBEL_EVAL_IMAGE': str(root/'eval.rbs'),
}
os.environ['RBEL_ROUTE_IMAGE'] = binenv['RBEL_ROUTE_IMAGE']
evals = []
repls = []
for i in range(7):
    started = time.monotonic()
    command = [binary,'--eval','(id (quote ready) (quote ready))']
    result = subprocess.run(command, env=binenv, capture_output=True, check=True)
    elapsed = time.monotonic() - started
    assert result.stdout == b't\n',result
    timings = dict((k.decode(), int(v)/1000) for k,v in re.findall(rb'IMAGE (\w+) (\d+)',result.stderr))
    print('eval',i+1,elapsed,timings,flush=True)
    evals.append((elapsed,timings))
    repls.append(run('LOAD')[0])
print('Median eval wall ms:', statistics.median(x[0] for x in evals)*1000)
print('Median eval measured phases ms:', {k:statistics.median(x[1][k] for x in evals) for k in evals[0][1]})
print('Median repl wall ms:', statistics.median(repls)*1000)
