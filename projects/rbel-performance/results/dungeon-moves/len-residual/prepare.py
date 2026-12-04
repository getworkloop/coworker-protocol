from pathlib import Path

folder = Path(__file__).resolve().parent

def number_form(value):
    unary = '(' + ' '.join(['t'] * value) + ')' if value else 'nil'
    return f'(lit num (+ {unary} (t)) (+ nil (t)))'

def fence(name, expression, expected, calls=100):
    if isinstance(expected, int):
        expected = number_form(expected)
    return f'```rbel id={name} example timing=closure calls={calls}\n{expression}\n=> {expected}\n```\n\n'

private = '# Prepared private arithmetic and composition probes\n\n'
for number in (0, 7, 31):
    private += fence(f'private-inc-{number}', f'(inc {number_form(number)})', number + 1)
private += fence('private-compose-construction',
                 '((fn () (no (no (compose inc len cdr)))))', 't')
for number in (0, 7, 31):
    private += fence(f'private-precomposed-scalar-{number}',
                     f'((compose inc idfn idfn) {number_form(number)})', number + 1)
    private += fence(f'private-construct-and-invoke-scalar-{number}',
                     f'((fn (n) ((compose inc idfn idfn) n)) {number_form(number)})', number + 1)
for length in (1, 8, 32):
    items = "'(" + ' '.join(['item'] * length) + ')'
    private += fence(f'private-precomposed-len-{length}',
                     f'((compose inc len cdr) {items})', length)
    private += fence(f'private-direct-len-step-{length}',
                     f'((fn (xs) (inc (len (cdr xs)))) {items})', length)
(folder / 'private-inc-compose.rbel.md').write_text(private)

public = '# Prepared public calls with identical dynamic bindings\n\n'
for number in (0, 7, 31):
    for kind in ('inc', 'identity-control'):
        callable_expression = "(cdr (get 'inc globe id))" if kind == 'inc' else "(list 'lit 'clo nil '(value) 'value)"
        expression = f'''((let callable {callable_expression}
   (let arguments (list {number_form(number)})
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))'''
        public += fence(f'public-{kind}-locked-{number}', expression,
                        number + 1 if kind == 'inc' else number)
(folder / 'public-inc-locked.rbel.md').write_text(public)
