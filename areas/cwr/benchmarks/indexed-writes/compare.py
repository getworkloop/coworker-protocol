"""Compare two non-PGO RBel executables embedding the original CWR runtime.

Use a new output directory per run. The default repeats only the inline
filter. Pass --writes N separately to schedule an authorized graph pair.
"""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import time


def run(args):
    out = args.output
    out.mkdir(parents=True)
    runtime = subprocess.check_output(['git', 'show', '07c77ccc:areas/cwr/runtime.rbel.md'])
    path = out / 'runtime.rbel.md'
    path.write_bytes(runtime)
    engines = [('before', args.before), ('after', args.after)]
    for name, binary in engines:
        contents = binary.read_bytes()
        if runtime not in contents:
            raise ValueError(f'{name} does not embed the unmodified CWR runtime')
        (out / (name + '.sha256')).write_text(hashlib.sha256(contents).hexdigest() + '\n')
    for size in args.writes or [100, 1000]:
        if args.writes:
            command = ['areas/cwr/benchmark_writes.py', '--links', '--index',
                       '--size', str(size), '--batch', '100', '--runs', str(args.runs)]
        else:
            command = ['areas/cwr/benchmark_posting.py', '--runtime', str(path),
                       '--sizes', str(size), '--runs', str(args.runs)]
        for name, binary in engines:
            stem = out / f'{size}-{name}'
            env = dict(os.environ, RBEL=str(binary.resolve()), RBEL_PLANNER_STATS='1',
                       RBEL_BUILD_MODE='planner')
            with stem.with_suffix('.csv').open('x') as data, stem.with_suffix('.log').open('x') as log:
                print(time.ctime(), command, file=log, flush=True)
                subprocess.run(['uptime'], stdout=log, check=True)
                subprocess.run([sys.executable, '-B', *command], stdout=data, stderr=log,
                               env=env, check=True)
                print(time.ctime(), 'verified', file=log)
        engines.reverse()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('before', type=Path)
    parser.add_argument('after', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--runs', type=int, default=3)
    parser.add_argument('--writes', type=int, nargs='+')
    options = parser.parse_args()
    if options.runs < 1:
        parser.error('runs must be positive')
    run(options)
