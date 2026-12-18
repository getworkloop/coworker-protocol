from pathlib import Path
p=Path(__file__).resolve().parent

def unary(n):return '('+' '.join(['t']*n)+')' if n else 'nil'
def sr(n):return f'(+ {unary(n)} (t))'
def ratio(n):return f'({unary(n)} (t))'
def complex_parts(n):return f'({sr(n)} {sr(0)})'
def num(n):return f'(lit num {sr(n)} {sr(0)})'
def quote(s):return "'"+s
cases=[]
def case(name,expression,expected):cases.append((name,expression,expected))
case('private-plus-no-operands','(+)',num(0))
for n in [0,7,31]:
 case(f'private-plus-two-{n}',f'(+ {num(n)} {num(1)})',num(n+1))
 case(f'private-plus-one-{n}',f'(+ {num(n)})',num(n))
 for op,shape in [('c+',complex_parts),('sr+',sr),('r+',ratio)]:
  for k,label in [(1,'one'),(0,'zero')]:
   case(f'private-{op.replace("+","add")}-{n}-{label}',f'({op} {quote(shape(n))} {quote(shape(k))})',shape(n+k))
 case(f'private-buildnum-{n}',f'(buildnum {quote(sr(n))} {quote(sr(0))})',num(n))
 case(f'private-simplify-unit-{n}',f'(simplify {quote(sr(n))})',sr(n))
 for op,k,label in [('i*',1,'right-unit'),('i*',1,'left-unit'),('i+',1,'one'),('i+',0,'zero')]:
  left,right=(unary(k),unary(n)) if label=='left-unit' else (unary(n),unary(k))
  expected=n*k if op=='i*' else n+k
  case(f'private-{op.replace("*","mul").replace("+","add")}-{n}-{label}',f'({op} {quote(left)} {quote(right)})',unary(expected))
 case(f'private-unit-quotient-{n+1}',f'(rbel/unit-quotient {quote(unary(n+1))})',unary(n+1))
case('private-buildnum-one',f'(buildnum {quote(sr(1))} {quote(sr(0))})',num(1))
case('private-simplify-unit-one',f'(simplify {quote(sr(1))})',sr(1))
text='# Prepared unchanged private addition pipeline\n\n'
for name,expression,expected in cases:text+=f'```rbel id={name} example timing=closure calls=100\n{expression}\n=> {expected}\n```\n\n'
(p/'private-arithmetic.rbel.md').write_text(text)
print(len(cases),'prepared cases')
