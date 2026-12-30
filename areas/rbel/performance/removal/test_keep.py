"""Check the guarded keep path and public fallback on the same CLI binary."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def check(binary, name, body, planned):
    source = f"""```rbel code
(namespace nil)
(define-function exercise (padding)
  {body})
(unless (exercise '({'a '*600})) (error 'wrong-result))
```
"""
    with tempfile.NamedTemporaryFile('w', suffix='.rbel.md', dir='.') as file:
        file.write(source)
        file.flush()
        for mode in ('baseline', 'planner'):
            p = subprocess.run([binary, Path(file.name).name], capture_output=True, text=True,
                               env=dict(os.environ, RBEL_BUILD_MODE=mode, RBEL_PLANNER_STATS='1'),
                               timeout=30)
            hit = re.search(r'keep_deferred=(\d+)', p.stderr)
            expected = planned if mode == 'planner' else 0
            if p.returncode or not hit or int(hit[1]) != expected:
                raise AssertionError((name, mode, expected, p.stdout, p.stderr))
        print(name, 'passed')


if __name__ == '__main__':
    binary = sys.argv[1]
    check(binary, 'inline', '''
      (let target '(a)
        (= (filter '((a) (b) (a)) (function (x) (not (= x target)))) '((b))))''', 1)
    check(binary, 'shared mutation', '''
      (with (target (list 'a) rows '((a) (b)))
        (let pred (function (x) (not (= x target)))
          (let alias target
            (and (= (filter rows pred) '((b)))
                 (do (bel/xar alias 'b) (= (filter rows pred) '((a))))))))''', 2)
    check(binary, 'nested shadowing', '''
      (let target 'outer
        (let factory (function (target) (function (x) (= x target)))
          (and (= (filter '(outer inner) (factory 'inner)) '(inner))
               (= target 'outer))))''', 1)
    check(binary, 'effects and order', '''
      (let seen nil
        (and (= (filter '(a b c) (function (x) (do (set seen (prepend seen x)) (not (= x 'b)))))
                '(a c))
             (= seen '(c b a))))''', 0)
    check(binary, 'compact fallback', '''
      (do (bel/xar padding '(lit num foreign))
          (= (filter '(a b) (function (x) (= x 'a))) '(a)))''', 0)
