from pathlib import Path
p=Path(__file__).resolve().parent
U=lambda n:'('+' '.join(['t']*n)+')'
R=lambda n:f'(+ {U(n)} (t))'
N=lambda n:f'(lit num {R(n)} (+ nil (t)))'
def fence(name,form,expected):return f'```rbel id={name} example timing=closure calls=100\n{form}\n=> {expected}\n```\n\n'
def factory(n,body,prepared_callback=False,rebuilt=False):
    # Preserve n/u captures from original whole-count; constructor operands use that very u.
    inside=f'(fn () {body})'
    if rebuilt:
        inside="(let rebuilt (litnum (list '+ u i1))\n      (if (and (no (id n rebuilt))\n               (id u (cadr (caddr rebuilt)))\n               (id (caddr (caddr rebuilt)) i1)\n               (id (car (cdr (cdr (cdr rebuilt)))) srzero))\n          "+inside+"\n          (err 'unexpected-number-reconstruction-sharing)))"
    if prepared_callback:inside='(let callback [id _ t]\n      '+inside+')'
    return f'((let n {N(n)}\n  (let u (cadr (caddr n))\n    {inside})))'
s='# Prepared original private whole-count legs\n\n'
for n in [5,18]:
    s+=fence(f'whole-count-original-{n}',f'(rbel/whole-count {N(n)})',f'({U(n)})')
    s+=fence(f'extract-unary-{n}',f'((fn (n) (cadr (caddr n))) {N(n)})',U(n))
    s+=fence(f'finite-spine-same-unary-{n}',factory(n,'(rbel/finite-spine u u)'),'t')
    s+=fence(f'proper-unary-{n}',factory(n,'(proper u)'),'t')
    s+=fence(f'all-identity-inline-callback-{n}',factory(n,'(all [id _ t] u)'),'t')
    s+=fence(f'all-identity-prepared-callback-{n}',factory(n,'(all callback u)',prepared_callback=True),'t')
    s+=fence(f'reconstruct-litnum-from-unary-{n}',factory(n,"(litnum (list '+ u i1))"),N(n))
    s+=fence(f'equal-input-to-prepared-reconstruction-{n}',factory(n,'(= n rebuilt)',rebuilt=True),'t')
(p/'legs.rbel.md').write_text(s);(p/'source/areas/rbel/whole-count-legs.rbel.md').write_text(s)
