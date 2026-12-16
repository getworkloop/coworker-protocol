# Function parameters and scope

A typed parameter checks both the argument type and call arity.

```rbel example=typed-arity
(let f (fn ((t x symbol) y) (list x y)) (f 'a 'b))
=> (a b)

(eif e ((fn ((t x symbol)) x) '(a)) e nil)
=> mistype

(eif e ((fn ((t x symbol) y) x) 'a) e nil)
=> underargs

(eif e ((fn ((t x symbol)) x) 'a 'b) e nil)
=> overargs
```

Predicates run once, respect dynamic bindings and allow omitted optional arguments.

```rbel example=typed-predicate
(let seen (list nil) (let p (fn (x) (xdr seen (join x (bel/cdr seen)))) (list ((fn ((t v p)) v) 'a) seen)))
=> (a (nil a))

(dyn symbol (fn (arg) nil) (eif e ((fn ((t x symbol)) x) 'a) e nil))
=> mistype

(let seen (list nil) (let p (fn (x) (xdr seen (join x (bel/cdr seen))))
  (list ((fn ((t v p) (o y) (o z)) (list v y z)) 'a 'b) seen)))
=> ((a b nil) (nil a))
```

Binding preserves captures, rest identity, dynamic scope and changes to pending arguments.

```rbel example=typed-binding
(let cap 'outer ((fn ((t x symbol) (y . z)) (list cap x y z)) 'a '(b . c)))
=> (outer a b c)

(let tail (list 'rest) (id tail (apply (fn ((t x symbol) y . r) r) 'a 'b tail)))
=> t

(dyn y 'live ((fn ((t x symbol) y) y) 'first 'second))
=> live

(let args (list 'first 'before)
  (let p (fn (x) (do (xar (bel/cdr args) 'after) t))
    (apply (fn ((t x p) y) y) args)))
=> after
```

After a typed parameter the remaining pattern still checks arity and pair structure.

```rbel example=typed-tail-errors
(eif e ((fn ((t x symbol) y z) x) 'a 'b) e nil)
=> underargs

(eif e ((fn ((t x symbol) y) x) 'a 'b 'c) e nil)
=> overargs

(eif e ((fn ((t x symbol) (y z)) x) 'a 'b) e nil)
=> atom-arg
```

Functions can have empty or ordered bodies and capture lexical names through aliases.

```rbel example=fn-body
((fn ()))
=> nil

(let seen nil (list ((fn () (set seen 'first) 'last)) seen))
=> (last first)

(let maker fn ((maker () 'aliased)))
=> aliased

(let scope 'scoped ((fn () scope)))
=> scoped

(let list 'listed ((fn () list)))
=> listed
```

Lexical, dynamic and global replacements of the function macro take effect immediately.

```rbel example=fn-rebinding
(let fn (macro args '(quote lexical)) (fn unused))
=> lexical

(dyn fn (macro args '(quote dynamic)) (fn unused))
=> dynamic

(do (set fn (macro args '(quote global))) (fn unused))
=> global
```

The generated binding uses the lexical let macro.

```rbel example=withs-lexical-let
(let let (list 'lit 'mac (fn args ''replaced)) (withs (x 'original) x))
=> replaced
```

An initializer can change how the next binding expands.

```rbel example=withs-redefinition
(withs (x (do (mac withs args ''changed) 'first) y 'second) y)
=> changed
```

A failed destructuring operation runs the initializer exactly once.

```rbel example=let-failure-once
(let effects nil (list (eif problem
  (let (x y) (do (set effects (join 'once effects)) 'atom) x)
  problem nil) effects))
=> (atom-arg (once))
```

An escape from the initializer skips the body.

```rbel example=let-escape
(ccc (fn (escape) (let x (escape 'left) (err 'unreachable))))
=> left
```
