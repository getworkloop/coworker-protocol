"""Run from the repository root. One fresh process per mode, size and shape."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from threading import Timer


def source(n, case, runs, timed):
    def row(i):
        if case == 'scalar':
            return f'key{i}'
        return f'(group item "01940000-0000-7000-8000-{i*7919%65536:04x}{i:08x}")'

    rows = ' '.join(map(row, range(n)))
    target = '(first data)'
    expected = '(rest data)'
    check = 't'
    if case == 'tail':
        target, expected = f'(first (drop data {n-1}))', f'(take data {n-1})'
    if case == 'missing':
        target, expected = "'" + row(n), 'data'
    if case in ('distinct', 'single-distinct'):
        target = "'" + row(0)
        check = '(and (= needle (first data)) (not (identical? needle (first data))))'
    body = '(filter items (function (x) (not (= x target))))'
    if case == 'narrow':
        body = '(filter items (make-test target))'
    if case == 'true':
        body, expected = '(filter items (function (x) t))', 'data'
    if case == 'false':
        body, expected = '(filter items (function (x) nil))', 'nil'
    if case == 'walk':
        body, expected = '(all? items (function (x) t))', 't'
    if case == 'copy':
        body, expected = '(append items nil)', 'data'
    if case in ('single', 'single-distinct'):
        body, expected = '(= (first items) target)', 't'
    if case == 'identity':
        body = '(filter items (function (x) (not (identical? x target))))'
    mark = '"@@"' if timed else '(list \\lf)'
    return f"""```rbel code
(namespace nil)
(define-function stamp () (rbel/write-text {mark} rbel/stderr))
(define-function make-test (target) (function (x) (not (= x target))))
(define-function trial (items target) {body})
(do
  (set data '({rows}) needle {target} expected {expected} count {runs})
  (unless {check} (error 'bad-input))
  (stamp)
  (stamp)
  (while (> count 0)
    (stamp)
    (set answer (trial data needle))
    (stamp)
    (unless (= answer expected) (error 'bad-result))
    (set count (- count 1)))
  (stamp)
  nil)
```
"""


def run(a, mode, case, n):
    with tempfile.NamedTemporaryFile('w', dir='.', suffix='.rbel.md') as doc:
        doc.write(source(n, case, a.runs, a.timed))
        doc.flush()
        env = dict(os.environ, RBEL_BUILD_MODE=mode)
        for key in ('RBEL_AOT_DISABLE', 'RBEL_PLANNER_STATS'):
            env.pop(key, None)
        if a.stats:
            env['RBEL_PLANNER_STATS'] = '1'
        start = time.perf_counter_ns()
        with subprocess.Popen([a.binary, Path(doc.name).name], env=env,
                              stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, bufsize=0) as p:
            # Bound each process independently, including startup and validation.
            timeout = Timer(a.timeout, p.kill)
            stamps, log = [], []
            timeout.start()
            try:
                for line in p.stderr:
                    now = time.perf_counter_ns()
                    if line == b'\n' or line.startswith(b'@@ '):
                        stamps.append([now, *map(int, line.split()[1:])])
                    else:
                        log.append(line.decode().strip())
            finally:
                timeout.cancel()
                timeout.join()
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
            if (p.returncode or len(stamps) != 3 + 2*a.runs
                    or any(len(t) != (5 if a.timed else 1) for t in stamps)):
                raise RuntimeError((mode, case, n, p.returncode, log, stamps))
        def delta(i):
            d = [x-y for x, y in zip(stamps[i+1], stamps[i])]
            result = dict(receipt_ms=d[0]/1e6)
            if a.timed:
                result.update(ms=d[1]/1e6, cpu_ms=d[2]/1000, capture=d[3], exhausted=d[4])
            return result
        return dict(mode=mode, case=case, n=n, setup_ms=(stamps[0][0]-start)/1e6,
                    overhead=delta(0), cold=delta(2), warm=[delta(i*2) for i in range(2,a.runs+1)],
                    peak_rss=usage.ru_maxrss, process_cpu=usage.ru_utime+usage.ru_stime, log=log)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--timed', action='store_true')
    parser.add_argument('--stats', action='store_true')
    parser.add_argument('--runs', type=int, default=4)
    parser.add_argument('--timeout', type=int, default=240)
    parser.add_argument('--sizes', nargs='+', type=int, default=[10,100,500,800,1000,2000])
    parser.add_argument('--cases', nargs='+', default=['inline'], choices=
                        'inline scalar true false walk copy single single-distinct identity distinct narrow tail missing'.split())
    parser.add_argument('--modes', nargs='+', choices=['baseline', 'planner'], default=['baseline','planner'])
    args = parser.parse_args()
    args.binary = args.binary.resolve(strict=True)
    if args.runs < 2 or min(args.sizes) < 2 or args.timeout < 1:
        parser.error('need at least two rows, two runs and a positive timeout')
    for size in args.sizes:
        for case in args.cases:
            for mode in args.modes:
                print(json.dumps(run(args, mode, case, size)), flush=True)
