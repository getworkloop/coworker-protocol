"""Extract the actual private posting operation for an isolated membership trial."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def trial(n, args):
    runs, probe = args.runs, args.probe
    runtime = args.runtime.read_text()
    def function(name):
        start = runtime.index('(define-function ' + name + ' ')
        return runtime[start:runtime.index('\n\n', start)].split('```')[0]
    move = function('move--posting')
    if '(define-function other-member ' in runtime:
        move = function('other-member') + '\n' + move
    if args.capture_only:
        # Ablate environment size on the original plan. Keep the same
        # full scan, predicate body, comparison count and path updates.
        predicate = '(function (key) (not (= key ref)))'
        if predicate not in move or '(other-member ref)' in move:
            raise ValueError('--capture-only requires the original runtime')
        move = ('(define-function other-member (ref) ' + predicate + ')\n'
                + move.replace(predicate, '(other-member ref)'))
    if probe:
        # Count only comparisons of a posting member with the requested ref.
        for expr in ('(= key ref)', '(= (first remaining) ref)', '(= (first refs) ref)'):
            move = move.replace(expr, '(do (set visits (+ visits 1)) ' + expr + ')')
    keys = ' '.join(f'(release task "01940000-0000-7000-8000-{i*7919%65536:04x}{i:08x}")'
                    for i in range(1,n+1))
    source = f'''
```rbel code
(namespace nil)
{function('find--entry')}
{function('with-entry')}
{move}
(do
  (set refs '({keys}) head (first refs) tail (first (drop refs {n-1}))
       path '(postings task assigned-work (assignee status) (sam assigned))
       tree (with-entry nil path (list (list t) refs))
       mark (function (label)
              (rbel/write-text (append label " " (to-text visits) (list \\lf)) rbel/stderr))
       count {runs} visits 0)
  (while (> count 0)
    (set visits 0)
    (mark "start")
    (set a (move--posting tree head path nil))
    (mark "head")
    (set visits 0)
    (mark "start")
    (set b (move--posting tree tail path nil))
    (mark "tail")
    (unless (and (= (second (find--entry a path)) (rest refs))
                 (= (second (find--entry b path)) (take refs {n-1}))
                 (identical? (second (find--entry tree path)) refs))
      (error 'posting-oracle))
    (set count (- count 1)))
  nil)
```
'''
    with tempfile.NamedTemporaryFile(mode='w',dir='.',suffix='.rbel.md') as doc:
        doc.write(source)
        doc.flush()
        with subprocess.Popen([os.getenv('RBEL','coworkers/bin/rbel'),Path(doc.name).name],
                              env=dict(os.environ,RBEL_BUILD_MODE=args.mode),
                              stderr=subprocess.PIPE,stdout=subprocess.DEVNULL,text=True) as child:
            seen = []
            for line in child.stderr:
                now = time.perf_counter()
                if line.split()[:1] == ['start']:
                    start = now
                elif line.split()[:1] in (['head'],['tail']):
                    phase, visits = line.split()
                    seen.append(phase)
                    print(n,phase,visits if probe else '', '' if probe else round((now-start)*1000,3),
                          sep=',',flush=True)
                else:
                    print(line,end='',file=sys.stderr)
            if child.wait() or seen != ['head','tail']*runs:
                raise RuntimeError('failed trial')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--mode',choices=['baseline','planner'],default='planner')
    parser.add_argument('--capture-only',action='store_true')
    parser.add_argument('--runtime',type=Path,default=Path('areas/cwr/runtime.rbel.md'))
    parser.add_argument('--sizes',type=int,nargs='+',default=[10,100,1000])
    parser.add_argument('--runs',type=int,default=4)
    parser.add_argument('--probe',action='store_true')
    args = parser.parse_args()
    print('members,remove,visits,ms')
    for size in args.sizes:
        trial(size,args)
