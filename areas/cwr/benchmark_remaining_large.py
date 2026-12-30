"""One cold subscription and successive real Sam completions, with work probes."""
import os
import subprocess
import sys
import tempfile
import time

from benchmark_remaining import source


if __name__ == '__main__':
    os.environ.setdefault('RBEL_BUILD_MODE', 'planner')
    n, mode, runs = sys.argv[1:]
    if mode not in ("scan", "ivm") or not 1 <= int(runs) <= int(n):
        raise SystemExit("Expected SIZE scan|ivm RUNS with 1 <= RUNS <= SIZE")
    observations = []
    env = dict(os.environ, CWR_DISABLE_INCREMENTAL=str(int(mode == 'scan')))
    with tempfile.NamedTemporaryFile(mode='w', dir='.', suffix='.rbel.md') as doc:
        doc.write(source(int(n), int(runs), counters=True, large=True))
        doc.flush()
        last = start = time.perf_counter()
        with subprocess.Popen([os.getenv('RBEL', 'coworkers/bin/rbel'), os.path.basename(doc.name)],
                              stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True, env=env) as child:
            print('size,mode,phase,touched,checks,ms,elapsed_ms', flush=True)
            print('pid', child.pid, file=sys.stderr, flush=True)
            for line in child.stderr:
                now = time.perf_counter()
                if line.split()[:1] and line.split()[0] in ('seed','owner','batch','start','subscribe','complete'):
                    observations.append(line.split())
                    print(n, mode, *line.split(), round(1000*(now-last),3), round(1000*(now-start),3),
                          sep=',', flush=True)
                    last = now
                else:
                    print(line, file=sys.stderr, end='')
            if child.wait():
                raise RuntimeError('failed')
            work = n if mode == 'scan' else '1'
            expected = [['subscribe', n, n]] + [['complete', work, work]] * int(runs)
            if [row for row in observations if row[0] in ('subscribe', 'complete')] != expected:
                raise RuntimeError('unexpected subscription work')
