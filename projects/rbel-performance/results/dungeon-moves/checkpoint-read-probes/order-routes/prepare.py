from pathlib import Path
p=Path(__file__).resolve().parent
U=lambda n:'('+' '.join(['t']*n)+')' if n else 'nil'
R=lambda n:f'(+ {U(n)} (t))'
N=lambda n:f'(lit num {R(n)} {R(0)})'
def fence(name,form,expected):return f'```rbel id={name} example timing=closure calls=100\n{form}\n=> {expected}\n```\n\n'
def public_factory(kind,numbers):
    args=' '.join(N(n) for n in numbers)
    callable="(cdr (get '<= globe id))" if kind!='identity' else ("(list 'lit 'clo nil 'args '(car args))" if len(numbers)==2 else "(list 'lit 'clo nil 'args '(car (cdr args)))")
    action='(applyf callable arguments nil stack nil machine)' if kind!='bridge' else '(rbel/fast-library callable arguments stack globe)'
    # Check bridge admission on the very same objects used by the timed public call.
    body=f'(fn () {action})'
    if kind=='public':body="(if (= (rbel/fast-library callable arguments stack globe) '(t)) "+body+" (err 'unexpected-comparison-bridge-decline))"
    return f'''((let callable {callable}
  (let arguments (list {args})
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          {body}))))))'''
s='# Prepared public and private checkpoint comparison routes\n\n'
for arity,nums in [('binary',[5,18]),('ternary',[0,18,18])]:
    s+=fence(f'prepared-public-le-{arity}',public_factory('public',nums),'t')
    s+=fence(f'prepared-public-rest-identity-{arity}',public_factory('identity',nums),N(5 if arity=='binary' else 18))
    s+=fence(f'prepared-public-bridge-{arity}',public_factory('bridge',nums),'(t)')
    s+=fence(f'private-whole-le-{arity}','(rbel/whole-le '+' '.join(N(n) for n in nums)+')','(t)')
for n in [5,18]:
    s+=fence(f'private-whole-count-{n}',f'(rbel/whole-count {N(n)})',f'({U(n)})')
    # Fuel64 and the value are prepared before timing; admission must return the original field.
    form=f'''((let value {N(n)}
  (let fuel '({' '.join(['nil']*64)})
    (let real (car (cdr (cdr value)))
      (if (id (rbel/checked-real-part value fuel) real)
          (fn () (rbel/checked-real-part value fuel))
          (err 'checked-real-part-lost-input-identity))))))'''
    s+=fence(f'compiled-checked-real-part-{n}-fuel64',form,R(n))
(p/'routes.rbel.md').write_text(s);(p/'source/areas/rbel/checkpoint-order-routes.rbel.md').write_text(s)
print('Prepared12cases; original public<= uses rest args, identity controls match that shape')
