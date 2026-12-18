"""Compare observable predicate behavior on ordinary and malformed numbers."""
import json
import os
import subprocess
import sys

expressions = [
    "(list (number '(lit num (+ (t t) (t)) (+ nil (t)))) (int '(lit num (+ (t t) (t)) (+ nil (t)))))",
    "(number '(lit num (+ (t t) (t))))",
    "(number '(lit num (+ (t t) (t)) (+ nil (t)) extra))",
    "(number '(lit num (+ (t t) (t)) (+ nil (t)) . tail))",
    "(number '(lit num (+ (t t) (t) extra) (+ nil (t))))",
    "(number '(lit num (+ (t t) (t) . tail) (+ nil (t))))",
    "(list (number '(lit num (+ (t t) (t t)) (+ nil (t)))) (int '(lit num (+ (t t) (t t)) (+ nil (t)))))",
    "(list (number '(lit num (+ (t t) (t)) (+ (t) (t)))) (int '(lit num (+ (t t) (t)) (+ (t) (t)))))",
    "(let tail '(t t) (let n (list 'lit 'num (list '+ (join t tail) (list t)) (list '+ nil (list t))) (list (number n) (int n))))",
    "(dyn = (fn args nil) (list (number '(lit num (+ (t t) (t)) (+ nil (t)))) (int '(lit num (+ (t t) (t)) (+ nil (t))))))",
    "(dyn litnum (fn args 'other) (list (number '(lit num (+ (t t) (t)) (+ nil (t)))) (int '(lit num (+ (t t) (t)) (+ nil (t))))))",
    "(dyn i1 '(t t) (list (number '(lit num (+ (t t) (t)) (+ nil (t)))) (int '(lit num (+ (t t) (t)) (+ nil (t))))))",
    "(dyn srzero '(+ (t) (t)) (list (number '(lit num (+ (t t) (t)) (+ nil (t)))) (int '(lit num (+ (t t) (t)) (+ nil (t))))))",
]
results = []
for binary in sys.argv[1:]:
    for aot in (True,):
        environment = os.environ.copy()
        if not aot:
            environment['RBEL_AOT_DISABLE'] = '1'
        for expression in expressions:
            try:
                result = subprocess.run([binary, '--eval', expression], text=True,
                                        capture_output=True, timeout=30, env=environment)
                outcome = {'exit': result.returncode, 'stdout': result.stdout,
                           'stderr': result.stderr}
            except subprocess.TimeoutExpired:
                outcome = {'timeout': True}
            results.append({'binary': binary, 'aot': aot, 'expression': expression,
                            'outcome': outcome})
print(json.dumps(results, indent=2))
